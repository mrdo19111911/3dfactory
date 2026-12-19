//! Quay người tại chỗ một góc tham số bằng bước chân; đầu dẫn trước hông `DAU_DAN` khung; trọng tâm luôn trên đế.
//!
//! Tiến độ u(f) = (f − L)/(F − 1 − 2L) kẹp [0, 1] (L = `DAU_DAN`), dạng trơn S(u) = 6u⁵ − 15u⁴ + 10u³.
//! - Hông xoay quanh trục đứng qua chính nó: θ_hông(f) = góc·S(u(f)); đầu nhìn theo hướng góc·S(u(f + L)) qua
//!   `nhin_theo` (chia cổ/đầu theo biên xoắn 50/30) ⇒ đầu dẫn trước đúng L khung. Đoạn quay tự dài ra để gia tốc góc
//!   ≤ `GIA_TOC_QUAY` và góc dẫn đầu–hông ≤ 80 % biên xoắn cổ + đầu (không kẹp ⇒ nhin không giãn thời gian).
//! - Lịch pha (`lich`): n bước luân phiên (chân phía quay bước trước), mỗi bước = pha DỒN (hai chân chạm, trọng tâm
//!   dời sang chân trụ, dài `TI_DOI` × pha vung) rồi pha VUNG (chân kia nhấc `NHAC`·sin²(πs), quay quanh tâm đế C sang
//!   hướng mới), thêm pha DỒN cuối về giữa. Số bước thực n do `ke_hoach_buoc` quyết: n = max(min(max(xin, 2), số bước
//!   vừa khi pha vung ≥ max(`KHUNG_VUNG` khung, `GIAY_VUNG` s)), số bước tối thiểu để xoắn đùi ≤ 80 % biên) — có thể
//!   bớt bước xin.
//! - THỜI LƯỢNG (luật kéo dài, DONG-8.1): số khung quay = max(giay·fps − 2L, 7, khung để gia tốc góc ≤ `GIA_TOC_QUAY`,
//!   khung để góc dẫn đầu trong ngân sách cổ + đầu, max(`KHUNG_VUNG`, `GIAY_VUNG`·fps)·(n(1 + `TI_DOI`) + `TI_DOI`)).
//!   Vế cuối là đủ chỗ cho n pha vung ≥ 0,25 s và n + 1 pha dồn ≥ 0,31 s (trọng tâm đi hết bề ngang hai chân, gia tốc
//!   đỉnh ≈ 30–45 m/s²) ⇒ clip có thể dài hơn `giay` xin (meta `giay_xin`/`giay_thuc`): 90°/3 bước ≥ 2,27 s; 180° cần
//!   7 bước (xoắn đùi) ≥ 4,5 s. Vì thế MẶC ĐỊNH `giay` đổi 1,5 → 2,3 s (2026-12-12) để clip mặc định đúng bằng số xin.
//! - Cân bằng (`can_bang`): đích trọng tâm chiếu sàn = mốc trên đoạn gót–mũi chân trụ ở pha vung, nội suy S5 giữa hai
//!   mốc ở pha dồn, hai đầu = trọng tâm nghỉ (nếu đã trong đế); hông (kéo theo thân) dời ngang lặp tới khi trọng tâm de
//!   Leva trùng đích.
//! - Hạ hông THEO KHUNG (`ha`): chỉ phần chân thật sự cần so với lúc nghỉ, bao trên trơn ⇒ khung đầu/cuối hạ 0. Gối
//!   (`goi`): hai đầu clip IK ra đúng xoay nghỉ (phía gối nghỉ + sửa cuộn quanh trục xương), giữa clip gối chìa theo
//!   hướng bàn chân. Khung đầu/cuối = đúng tư thế đứng nghỉ (lệch khớp chân ≤ 0,01°) ⇒ nối được với đứng yên.
//!   Khuỵu giữa clip do hình học: hông phải sang hẳn trên chân trụ (khung thật đứng rộng, cổ chân cách nhau 0,40 m) mà
//!   chân kia vẫn với tới chỗ cũ/mới ⇒ cần hạ ≈ 85 mm (thật) / 25 mm (giả).
//! - Meta: `so_buoc` = số bước thực, `so_buoc_xin`, `giay_xin` = `giay` tham số, `giay_thuc` = độ dài clip thực (s),
//!   cùng `dong_tac`, `goc` (độ), `ha_hong` (hạ lớn nhất, m), `dau_dan_khung`, `sai_trong_tam_mm` (sai số còn lại của vòng cân bằng).

mod can_bang;
mod goi;
mod ha;
pub mod lich;

use xuong_dong::gioi_han_bang::tra_gioi_han;
use crate::kieu::{
    bat, dat_tinh_tien_tg, dau_nghi, nhin_theo, q_truc, the_gioi_d, theo_ben, xoay_the_gioi, BanChan,
    Ben, BoKhung, BoSinhDongTac, ChuyenDong, DichChan, DongTacRa, KhoangCham, LoiDong, MoTaThamSo, QuayNguoi, TenVrm,
    ThamSo, M3, PHAN_NHIN_MAC_DINH, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, LEN, TRUOC, V3,
};
use can_bang::{lap_can_bang, De};
use lich::{ke_hoach_buoc, s5, Lich};

/// Số khung đầu dẫn trước hông.
pub const DAU_DAN: usize = 4;
/// Độ nhấc cổ chân khi bước (m).
pub const NHAC: f64 = 0.04;
/// Thời lượng (s, ≥ `DAU_DAN` khung) chuyển phía gối từ phía nghỉ sang hướng TRƯỚC ở đầu clip (và ngược lại ở cuối).
pub const GIAY_GOI: f64 = 0.25;
/// Gia tốc góc đỉnh tối đa của hông/đầu khi quay (°/s²), dưới ngưỡng làm mượt 2900 của `nhin_theo`.
pub const GIA_TOC_QUAY: f64 = 2400.0;

const THAM_SO: &[MoTaThamSo] = &[
    MoTaThamSo { ten: "goc", nho: -180.0, lon: 180.0, mac_dinh: 90.0, don_vi: "độ (dương = sang trái)" },
    MoTaThamSo { ten: "so_buoc", nho: 1.0, lon: 6.0, mac_dinh: 3.0, don_vi: "bước" },
    MoTaThamSo { ten: "giay", nho: 0.6, lon: 4.0, mac_dinh: 2.3, don_vi: "s" },
];

impl BoSinhDongTac for QuayNguoi {
    fn ten(&self) -> &'static str {
        "quay_nguoi"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        crate::di_bo::CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        quay_nguoi(khung, ts)
    }
}

/// Phần góc dẫn đầu được dùng tối đa so với tổng biên xoắn (độ) cổ + đầu — chừa dư cho kẹp và phần ngẩng.
const TI_NGAN_SACH: f64 = 0.8;

/// Xương nhìn có mặt, tỉ lệ chia = biên xoắn (độ) của từng xương (cổ 50, đầu 30 ⇒ cùng chạm biên một lúc),
/// và tổng biên xoắn (độ). Thiếu cổ ⇒ chỉ đầu.
fn phan_nhin(k: &BoKhung) -> (Vec<(TenVrm, f64)>, f64) {
    let phan: Vec<(TenVrm, f64)> = PHAN_NHIN_MAC_DINH
        .iter()
        .filter(|(t, _)| k.vrm_xuong(*t).is_some())
        .map(|&(t, w)| (t, tra_gioi_han(t).map_or(w, |g| (-g.xoan.0).min(g.xoan.1).max(1.0))))
        .collect();
    let tong = phan.iter().map(|x| x.1).sum::<f64>().max(1.0);
    (phan, tong)
}

/// Khoảng chạm (các đoạn khung liền không vung) của mọi điểm tì hai chân.
fn khoang_cham(k: &BoKhung, vung: &[(Ben, Vec<bool>)]) -> Vec<KhoangCham> {
    let mut ra = Vec::new();
    for (ben, v) in vung {
        let diem: &[&'static str] = if k.vrm_xuong(theo_ben(*ben, TenVrm::LeftToes)).is_some() { &[DIEM_GOT, DIEM_DE, DIEM_DAU_NGON] } else { &[DIEM_GOT, DIEM_DE] };
        let mut f = 0;
        while f < v.len() {
            if v[f] {
                f += 1;
                continue;
            }
            let tu = f;
            while f < v.len() && !v[f] {
                f += 1;
            }
            ra.extend(diem.iter().map(|&d| KhoangCham { ben: *ben, diem: d, tu, den: f - 1 }));
        }
    }
    ra
}


/// (số bước thực, số khung quay): đủ dài để gia tốc góc đỉnh của dạng S (≈ 5,77·góc/T²) ≤ `GIA_TOC_QUAY` — không thì
/// bộ làm mượt của `nhin_theo` (2.5) làm đầu trễ, mất phần dẫn trước — và để góc dẫn đầu–hông δ = góc·(S(u + λ) − S(u))
/// ≤ 1,875·|góc|·λ (λ = L/số khung quay) nằm trong `TI_NGAN_SACH` × tổng biên xoắn cổ + đầu; rồi đủ cho lịch bước.
fn so_khung_quay(goc: f64, so_buoc: usize, giay: f64, fps: f64, ngan_sach: f64) -> (usize, usize) {
    let t_min = (5.7735 * goc.abs().to_degrees() / GIA_TOC_QUAY).sqrt();
    let k_dan = (1.875 * goc.abs().to_degrees() * DAU_DAN as f64 / (TI_NGAN_SACH * ngan_sach)).ceil() as usize;
    let n_quay = ((giay * fps).round() as usize).saturating_sub(2 * DAU_DAN).max(7).max((t_min * fps).ceil() as usize).max(k_dan);
    ke_hoach_buoc(goc, so_buoc, n_quay, fps)
}

/// Quỹ đạo hai bàn chân (cổ chân quay quanh tâm đế C), hướng, cờ vung, và đích trọng tâm từng khung.
struct QuyDao {
    can_nghi: f64,
    /// Phía gối chìa lúc nghỉ [trái, phải] (⟂ đường háng–cổ chân; gối thẳng ⇒ TRUOC) — IK ở tư thế nghỉ ra đúng gối nghỉ.
    goi0: [V3; 2],
    chan: Vec<(Ben, BanChan)>,
    huong: Vec<Vec<f64>>,
    vung: Vec<(Ben, Vec<bool>)>,
    dich: Vec<V3>,
}

fn quy_dao(k: &BoKhung, lich: &Lich, de: &De, goc: f64, u: &[f64]) -> Result<QuyDao, LoiDong> {
    let mut q = QuyDao { can_nghi: ha::can_nghi(k)?, goi0: [TRUOC; 2], chan: Vec::new(), huong: Vec::new(), vung: Vec::new(), dich: Vec::new() };
    for ben in [Ben::Trai, Ben::Phai] {
        let a0 = dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftFoot))?);
        let (h0, g0) = (dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftUpperLeg))?), dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftLowerLeg))?));
        let v = (a0 - h0).normalize_or_zero();
        let p = (g0 - h0) - v * (g0 - h0).dot(v);
        q.goi0[(ben == Ben::Phai) as usize] = if p.length() > 1e-4 { p.normalize() } else { TRUOC };
        let mut bc = BanChan::default();
        let (mut hg, mut vg) = (Vec::new(), Vec::new());
        for &u in u {
            let (phi, nhac, dang_vung) = lich.chan_tai(ben, u);
            let r = M3::from_rotation_y(phi);
            bc.co_chan.push(de.c + r * (a0 - de.c) + LEN * nhac);
            bc.d_ban.push(r);
            bc.d_ngon.push(r);
            hg.push(phi);
            vg.push(dang_vung);
        }
        q.chan.push((ben, bc));
        q.huong.push(hg);
        q.vung.push((ben, vg));
    }
    q.dich = u.iter().enumerate().map(|(f, &u)| de.dich(lich, u, goc * s5(u), [q.huong[0][f], q.huong[1][f]])).collect();
    Ok(q)
}

/// Dựng tư thế: hông xoay θ(f) quanh trục đứng qua nó, dời ngang `lech[f]`, hạ theo khung vừa đủ (`ha`), đặt hai
/// chân theo quỹ đạo, đầu nhìn theo hướng `huong_nhin[f]` (rad; None = chưa nhìn, cho các vòng cân bằng đầu). Trả
/// (clip, lượng hạ lớn nhất m).
fn dung(k: &BoKhung, q: &QuyDao, theta: &[f64], huong_nhin: Option<&[f64]>, lech: &[V3], fps: f64) -> Result<(ChuyenDong, f64), LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let n = theta.len();
    let mut cd = ChuyenDong::nghi(k, n, fps as f32, "quay_nguoi");
    for f in 0..n {
        xoay_the_gioi(k, &mut cd, f, h, q_truc(LEN, theta[f]));
        dat_tinh_tien_tg(k, &mut cd, f, h, lech[f]);
    }
    let ha = ha::ha_theo_khung(k, &cd, &q.chan, q.can_nghi, fps)?;
    let l_goi = (DAU_DAN as f64).max((GIAY_GOI * fps).round());
    for (f, &x) in ha.iter().enumerate() {
        dat_tinh_tien_tg(k, &mut cd, f, h, -x * LEN);
    }
    for (j, (ben, bc)) in q.chan.iter().enumerate() {
        for f in 0..n {
            // Phía gối: lúc nghỉ ở hai đầu clip (IK ra đúng tư thế nghỉ), chuyển trơn sang TRUOC trong `l_goi` khung
            // (gối nghỉ chụm/choãi theo khung mà giữ khi khuỵu sâu thì vượt biên xoay đùi).
            let w = s5(f.min(n - 1 - f) as f64 / l_goi);
            let r = M3::from_rotation_y(q.huong[j][f]);
            let hg = r * (q.goi0[j] * (1.0 - w) + TRUOC * w).normalize();
            let d = DichChan { co_chan: bc.co_chan[f], d_ban: bc.d_ban[f], d_ngon: Some(bc.d_ngon[f]), huong_goi: hg };
            goi::dat_chan(k, &mut cd, *ben, f, &d, r * TRUOC)?;
        }
    }
    if let Some(hn) = huong_nhin {
        let i_dau = bat(k, TenVrm::Head)?;
        let nhin: Vec<V3> =
            (0..n).map(|f| the_gioi_d(k, &cd, f)[i_dau].w_axis.truncate() + M3::from_rotation_y(hn[f]) * TRUOC * 2.0).collect();
        nhin_theo(k, &mut cd, &nhin, &phan_nhin(k).0)?;
    }
    Ok((cd, ha.iter().copied().fold(0.0, f64::max)))
}

/// Clip quay người (không lặp); hướng hông cuối = góc. Tham số ngoài [nho, lon] → `ThamSoSai`.
/// Độ dài clip và số bước thực có thể khác `giay`/`so_buoc` xin (xem doc đầu file); giá trị thực ghi trong meta.
pub fn quay_nguoi(k: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
    ts.kiem(THAM_SO)?;
    crate::kieu::can(k, crate::di_bo::CAN, "quay_nguoi")?;
    let (goc, so_buoc, giay) = (ts.lay(&THAM_SO[0]).to_radians(), ts.lay(&THAM_SO[1]).round() as usize, ts.lay(&THAM_SO[2]));
    let ngan_sach = phan_nhin(k).1;
    let (so_buoc_thuc, n_quay) = so_khung_quay(goc, so_buoc, giay, ts.fps, ngan_sach);
    let n = n_quay + 1 + 2 * DAU_DAN;
    if n > 100_000 {
        return Err(LoiDong::ThamSoSai("quay_nguoi: quá nhiều khung".into()));
    }
    let u = |f: usize| (f as f64 - DAU_DAN as f64) / (n - 1 - 2 * DAU_DAN) as f64;
    let uf: Vec<f64> = (0..n).map(u).collect();
    let theta: Vec<f64> = uf.iter().map(|&u| goc * s5(u)).collect();
    let lich = Lich::moi(goc, so_buoc_thuc);
    let de = De::moi(k)?;
    let q = quy_dao(k, &lich, &de, goc, &uf)?;
    let h0 = dau_nghi(k, bat(k, TenVrm::Hips)?) * V3::new(1.0, 0.0, 1.0);
    let lech0: Vec<V3> = theta.iter().map(|&t| de.quay(t, h0) - h0).collect();
    let huong_nhin: Vec<f64> = (0..n).map(|f| goc * s5(u(f + DAU_DAN))).collect();
    let (mut cd, ha, sai) = lap_can_bang(k, &q.dich, lech0, |l, nhin| dung(k, &q, &theta, nhin.then_some(&huong_nhin[..]), l, ts.fps))?;
    cd.lap = false;
    for (kh, v) in [("dong_tac", "\"quay_nguoi\"".to_string()), ("goc", format!("{:?}", goc.to_degrees())),
                    ("so_buoc", lich.n().to_string()), ("so_buoc_xin", so_buoc.to_string()), ("ha_hong", format!("{ha:?}")),
                    ("dau_dan_khung", DAU_DAN.to_string()), ("giay_xin", format!("{giay:?}")),
                    ("giay_thuc", format!("{:?}", (n - 1) as f64 / ts.fps)), ("sai_trong_tam_mm", format!("{:?}", sai * 1000.0))] {
        cd.meta.insert(kh.into(), v);
    }
    let cham = khoang_cham(k, &q.vung);
    let moc = vec![("bat_dau_quay".into(), DAU_DAN as f64 / ts.fps), ("het_quay".into(), (n - 1 - DAU_DAN) as f64 / ts.fps)];
    Ok(DongTacRa { cd, cham, moc })
}
