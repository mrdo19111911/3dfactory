//! Trọng tâm cơ thể theo bảng tỉ lệ khối đoạn nhân trắc học NỮ.
//!
//! Nguồn: de Leva P. (1996), "Adjustments to Zatsiorsky–Seluyanov's segment inertia parameters",
//! J. Biomechanics 29(9):1223–1230, Bảng 4 (nữ): khối đoạn (% khối cơ thể) và vị trí khối tâm dọc đoạn
//! (% chiều dài đoạn, tính từ mốc GẦN ĐẦU/đầu trên của de Leva).
//! **Số liệu chép tay từ trí nhớ, cần người đối chiếu với bảng gốc.** Tổng thô = 99,99 % → chuẩn hoá về 1.
//!
//! Mỗi đoạn được định nghĩa bằng HAI MỐC (gần, xa) trên xương VRM, như de Leva định nghĩa đoạn bằng mốc
//! giải phẫu; khối tâm = gần + vt·(xa − gần), `vt` đo từ mốc GẦN theo chiều cây VRM (thân: từ dưới lên, nên
//! vt = 1 − số de Leva). Mỗi mốc có danh sách dự phòng: xương tuỳ chọn thiếu (UpperChest, Neck, Toes,
//! Shoulder, ngón) thì lấy mốc kế tiếp, khối đoạn GIỮ NGUYÊN ⇒ tổng vẫn = 1. Ngón tay, vai (Shoulder) không
//! mang khối riêng: ngón thuộc đoạn bàn tay, vai thuộc thân trên.
//! Xấp xỉ đã biết: bàn chân de Leva đo gót → mũi chân; ở đây dùng mắt cá (đầu Foot) → mũi chân (đuôi Toes,
//! thiếu thì đuôi Foot) với cùng tỉ lệ 40,14 %. Bàn tay: cổ tay → khớp gốc ngón giữa (MET3).

use crate::kieu::{m4_sang_d, BoKhung, ChuyenDong, TenVrm, M4, V3};
use xuong_dong::xoay_tg::the_gioi_d;

// (khối đoạn / khối cơ thể, vị trí khối tâm từ mốc gần theo cây VRM) — de Leva 1996, nữ.
const DAU: (f64, f64) = (0.0668, 1.0 - 0.5894); // đầu + cổ: đỉnh đầu → C7, 58,94 % từ đỉnh đầu
const THAN_TREN: (f64, f64) = (0.1545, 1.0 - 0.2077); // UPT: C7 → mũi ức, 20,77 % từ C7
const THAN_GIUA: (f64, f64) = (0.1465, 1.0 - 0.4512); // MPT: mũi ức → rốn, 45,12 % từ mũi ức
const THAN_DUOI: (f64, f64) = (0.1247, 1.0 - 0.4920); // LPT: rốn → giữa hai tâm khớp háng, 49,20 % từ rốn
const CANH_TAY: (f64, f64) = (0.0255, 0.5754); // vai → khuỷu
const CANG_TAY: (f64, f64) = (0.0138, 0.4559); // khuỷu → cổ tay
const BAN_TAY: (f64, f64) = (0.0056, 0.7474); // cổ tay → MET3
const DUI: (f64, f64) = (0.1478, 0.3612); // tâm khớp háng → tâm khớp gối
const CANG_CHAN: (f64, f64) = (0.0481, 0.4416); // gối → mắt cá
const BAN_CHAN: (f64, f64) = (0.0129, 0.4014); // gót → mũi chân (xem xấp xỉ ở đầu file)

/// (xương VRM đại diện đoạn, tỉ lệ khối đoạn THÔ theo de Leva, vị trí khối tâm 0..1 từ mốc gần theo cây VRM).
/// Đại diện: Head = đầu+cổ, Chest = thân trên, Spine = thân giữa, Hips = thân dưới, còn lại là chính đoạn
/// chi. Mốc thật của từng đoạn: xem `moc_doan`. Tổng thô 0,9999 — dùng `ti_le_chuan` để có tổng = 1.
/// Trái/phải dùng CHUNG một hằng ⇒ bằng nhau tuyệt đối.
pub const TI_LE_KHOI: &[(TenVrm, f64, f64)] = {
    use TenVrm::*;
    &[
        (Head, DAU.0, DAU.1),
        (Chest, THAN_TREN.0, THAN_TREN.1),
        (Spine, THAN_GIUA.0, THAN_GIUA.1),
        (Hips, THAN_DUOI.0, THAN_DUOI.1),
        (LeftUpperArm, CANH_TAY.0, CANH_TAY.1),
        (LeftLowerArm, CANG_TAY.0, CANG_TAY.1),
        (LeftHand, BAN_TAY.0, BAN_TAY.1),
        (LeftUpperLeg, DUI.0, DUI.1),
        (LeftLowerLeg, CANG_CHAN.0, CANG_CHAN.1),
        (LeftFoot, BAN_CHAN.0, BAN_CHAN.1),
        (RightUpperArm, CANH_TAY.0, CANH_TAY.1),
        (RightLowerArm, CANG_TAY.0, CANG_TAY.1),
        (RightHand, BAN_TAY.0, BAN_TAY.1),
        (RightUpperLeg, DUI.0, DUI.1),
        (RightLowerLeg, CANG_CHAN.0, CANG_CHAN.1),
        (RightFoot, BAN_CHAN.0, BAN_CHAN.1),
    ]
};

/// Vị trí (đầu, đuôi) THẾ GIỚI f64 của từng xương VRM, chỉ số = `TenVrm::chi_so()`; None = khung không có.
pub type BangDauDuoi = [Option<(V3, V3)>; 55];

/// Một mốc giải phẫu trên xương VRM.
#[derive(Clone, Copy, Debug)]
enum Moc {
    Dau(TenVrm),
    Duoi(TenVrm),
    /// Trung điểm hai đầu UpperLeg (≈ giữa hai tâm khớp háng).
    GiuaHong,
}

/// Mốc (gần, xa) của đoạn mang đại diện `goc` — bản bên TRÁI / giữa; mỗi danh sách lấy mốc ĐẦU TIÊN có mặt.
fn moc_doan(goc: TenVrm) -> (&'static [Moc], &'static [Moc]) {
    use Moc::*;
    use TenVrm::*;
    // C7 (gốc cổ): đầu Neck | đuôi UpperChest | đầu Head.
    match goc {
        Head => (&[Dau(Neck), Duoi(UpperChest), Dau(Head)], &[Duoi(Head)]),
        Chest => (&[Dau(Chest), Dau(UpperChest), Duoi(Spine)], &[Dau(Neck), Duoi(UpperChest), Dau(Head)]),
        Spine => (&[Dau(Spine)], &[Dau(Chest), Dau(UpperChest), Duoi(Spine)]),
        Hips => (&[GiuaHong], &[Dau(Spine)]),
        LeftUpperArm => (&[Dau(LeftUpperArm)], &[Dau(LeftLowerArm)]),
        LeftLowerArm => (&[Dau(LeftLowerArm)], &[Dau(LeftHand)]),
        LeftHand => (&[Dau(LeftHand)], &[Dau(LeftMiddleProximal), Duoi(LeftHand)]),
        LeftUpperLeg => (&[Dau(LeftUpperLeg)], &[Dau(LeftLowerLeg)]),
        LeftLowerLeg => (&[Dau(LeftLowerLeg)], &[Dau(LeftFoot)]),
        LeftFoot => (&[Dau(LeftFoot)], &[Duoi(LeftToes), Duoi(LeftFoot)]),
        _ => (&[], &[]),
    }
}

/// Toạ độ của mốc `m` (lật sang bên phải khi `phai`); thiếu xương → None.
fn toa_do(b: &BangDauDuoi, m: Moc, phai: bool) -> Option<V3> {
    let lat = |t: TenVrm| if phai { t.doi_ben() } else { t };
    match m {
        Moc::Dau(t) => b[lat(t).chi_so()].map(|x| x.0),
        Moc::Duoi(t) => b[lat(t).chi_so()].map(|x| x.1),
        Moc::GiuaHong => {
            let (l, r) = (b[TenVrm::LeftUpperLeg.chi_so()]?, b[TenVrm::RightUpperLeg.chi_so()]?);
            Some((l.0 + r.0) * 0.5)
        }
    }
}

/// Mốc đầu tiên có mặt trong danh sách.
fn tim(b: &BangDauDuoi, ds: &[Moc], phai: bool) -> Option<V3> {
    ds.iter().find_map(|m| toa_do(b, *m, phai))
}

/// Bảng tỉ lệ đã chuẩn hoá: tổng khối = 1 (± 1e-12), cùng thứ tự `TI_LE_KHOI`.
pub fn ti_le_chuan() -> Vec<(TenVrm, f64, f64)> {
    let tong: f64 = TI_LE_KHOI.iter().map(|x| x.1).sum();
    TI_LE_KHOI.iter().map(|&(t, m, v)| (t, m / tong, v)).collect()
}

/// Khối tâm một đoạn: gần + vt·(xa − gần).
pub fn tam_doan(gan: V3, xa: V3, vt: f64) -> V3 {
    gan + (xa - gan) * vt
}

/// Trọng tâm của các khối điểm (khối, vị trí): Σ m·c / Σ m. Rỗng hoặc tổng khối 0 → `V3::ZERO`.
pub fn trong_tam_khoi(ds: &[(f64, V3)]) -> V3 {
    let tong: f64 = ds.iter().map(|x| x.0).sum();
    if tong <= 0.0 {
        return V3::ZERO;
    }
    ds.iter().fold(V3::ZERO, |s, &(m, c)| s + c * m) / tong
}

/// Các đoạn tìm được đủ hai mốc: (đại diện, khối ĐÃ CHUẨN HOÁ trên các đoạn có mặt — tổng = 1, khối tâm).
pub fn khoi_doan(b: &BangDauDuoi) -> Vec<(TenVrm, f64, V3)> {
    let mut ra = Vec::with_capacity(TI_LE_KHOI.len());
    for &(goc, m, vt) in TI_LE_KHOI {
        let phai = goc.ben() == Some(xuong_dong::kieu::Ben::Phai);
        let (gan, xa) = moc_doan(if phai { goc.doi_ben() } else { goc });
        if let (Some(g), Some(x)) = (tim(b, gan, phai), tim(b, xa, phai)) {
            ra.push((goc, m, tam_doan(g, x, vt)));
        }
    }
    let tong: f64 = ra.iter().map(|x| x.1).sum();
    for x in &mut ra {
        x.1 /= tong;
    }
    ra
}

/// LÕI thuần toán: trọng tâm từ vị trí đầu/đuôi thế giới của xương VRM.
pub fn trong_tam_dau_duoi(b: &BangDauDuoi) -> V3 {
    let ds: Vec<(f64, V3)> = khoi_doan(b).into_iter().map(|(_, m, c)| (m, c)).collect();
    trong_tam_khoi(&ds)
}

/// Bảng đầu/đuôi từ ma trận xương → thế giới `tg` (dài = số xương): đầu = cột W, đuôi = đầu + cột Y · dai.
pub fn bang_the_gioi(k: &BoKhung, tg: &[M4]) -> BangDauDuoi {
    let mut b: BangDauDuoi = [None; 55];
    for &(t, i) in &k.ten_vrm {
        let dau = tg[i].w_axis.truncate();
        b[t.chi_so()] = Some((dau, dau + tg[i].y_axis.truncate() * k.xuong[i].dai as f64));
    }
    b
}

/// Bảng đầu/đuôi ở tư thế nghỉ (từ `BoKhung`, f32 → f64 không làm tròn thêm).
pub fn bang_nghi(k: &BoKhung) -> BangDauDuoi {
    let tg: Vec<M4> = k.xuong.iter().map(|x| m4_sang_d(x.nghi)).collect();
    bang_the_gioi(k, &tg)
}

/// Trọng tâm của MỘT khung từ ma trận thế giới đã có (dùng lúc đang sinh động tác, DONG-4.1/4.3).
pub fn trong_tam_the_gioi(k: &BoKhung, tg: &[M4]) -> V3 {
    trong_tam_dau_duoi(&bang_the_gioi(k, tg))
}

/// Trọng tâm ở tư thế nghỉ.
pub fn trong_tam_nghi(k: &BoKhung) -> V3 {
    trong_tam_dau_duoi(&bang_nghi(k))
}

/// Trọng tâm thế giới (f64, mét) ở khung `f`: FK f64 `the_gioi_d` rồi gọi lõi.
pub fn trong_tam(k: &BoKhung, cd: &ChuyenDong, f: usize) -> V3 {
    trong_tam_the_gioi(k, &the_gioi_d(k, cd, f))
}
