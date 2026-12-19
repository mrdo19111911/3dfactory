//! Nguồn đích "nep" — UỐN GÓC GIỮ BÁN KÍNH quanh trục gập (cho nếp gấp ở khớp gập sâu: háng, gối, khuỷu).
//!
//! Chẩn đoán (đợt 13, `tests/nep_chan.rs`): ở háng 90°/ngồi xổm mọi tam giác lật và gần hết bẹp/xuyên của ô đùi nằm ở
//! dải chuyển tiếp PHÍA TRONG khúc gập (nếp bẹn); LBS/CoR/DQS cho cùng số ⇒ không do sụp thể tích mà do hình học:
//! phần đùi cứng quay θ đè lên phần thân cứng ở bán kính nhỏ (chồng bắt buộc). Luật "không làm xấu" lại cấm đẩy đỉnh
//! xa tâm khớp hơn lúc nghỉ (lồi) ⇒ chỉ còn cách TRƯỢT THEO GÓC quanh trục gập (giữ bán kính).
//!
//! Luật (chung, từ cấu trúc): trục gập a và góc θ = phần xoay của xương vùng so với cha. Toạ độ trụ lúc nghỉ
//! (x dọc a, r, ψ), ψ = 0 theo trục xương con, con quay +θ. Mỗi điểm quay quanh a một góc θ·g(ψ):
//! - chỉ mặt TRONG (ψ ∈ (0, π)): g giảm tuyến tính 1 → 0 trên dải rộng W = min(π, `be_rong`·θ) quanh π/2;
//!   ψ ↦ ψ + θ·g(ψ) đơn điệu (W ≥ θ) ⇒ phép uốn là song ánh trên mặt trong ⇒ KHÔNG tạo tự xuyên ở chỗ nó áp đủ;
//!   quay quanh trục qua tâm khớp ⇒ bán kính tới tâm khớp giữ nguyên (không lồi, hết lõm LBS). Mặt ngoài giữ LBS;
//!   trọng số áp nhân sin ψ (về 0 ở hai hướng xương) để nối liền với mặt ngoài.
//! - Chỉ áp trong bán kính chồng r_c (r lớn nhất mà hai phần cứng — đỉnh theo ≥ 1/2 góc gập và đỉnh theo < 1/2 —
//!   chồng nhau ở cùng ô (x, r) cỡ max(1 cm·cỡ người, cạnh trung bình)), tắt dần tuyến tính tới r_c·(1 + `mo_r`); không có ô chồng ⇒ không uốn.
//! - Phía: chỉ nửa người cùng bên tâm khớp (luật bên của thước ô; tâm ở mặt giữa → cả người), và chỉ phần da liên
//!   thông qua cạnh với họ xương của khớp (`lien.rs`: cẳng tay buông cạnh hông không bị uốn theo háng).
//! - Trộn với LBS theo λ = tắt dần (bán kính × phía × sin ψ): hướng nội suy giữa LBS và uốn, bán kính = LBS +
//!   k_r·λ·(đích − LBS): k_r > 0 trả phần LBS kéo vào (không vượt nghỉ ⇒ không lồi), k_r < 0 kéo vào tới đúng mức lõm
//!   sẵn có của LBS (không lõm thêm). HAI hệ số (vòng 2): k_con cho đỉnh theo ≥ 1/2 góc gập, chọn để V vùng của ô = V
//!   LBS; k_than cho đỉnh phía thân, chọn để thể tích kín TOÀN THÂN = của LBS (`the_tich.rs`).
//!
//! Đích cuối = LBS + Σ_khớp (trộn − LBS). Mặc định TẮT (`CauHinhDich::nep = None`).

pub(crate) mod chon;
mod khop;
mod lien;
mod the_tich;
mod uon;

pub use khop::{khop_nep, ti_le_theo, KhopNep};
pub use uon::{ban_kinh_chong, uon};

use crate::kieu::{Mat4, NhanVat, Vec3};
use xuong_do_da::kieu::VungKhop;

/// Tham số uốn góc.
#[derive(Clone, Debug, PartialEq)]
pub struct CauHinhNep {
    /// Bề rộng dải góc nén mặt trong (bội θ), kẹp ≤ π. 2 ⇒ mặt trong nén góc còn 1/2 (đúng ngưỡng bẹp 0,5 của thước).
    pub be_rong: f32,
    /// Dốc tắt dần ngoài bán kính chồng (bội r_c).
    pub mo_r: f32,
    /// Các mức độ mạnh (λ nhân thêm: 1 = uốn đủ, 0,5 = nửa đường LBS → uốn); mỗi mức là MỘT nguồn đích riêng
    /// ("nep100", "nep75", …) — chọn mức nào là việc của luật chọn đích + cổng "không làm xấu", không đặt theo ô.
    pub cac_muc: Vec<f32>,
    /// Bội lõm LBS được kéo vào thêm ở đỉnh NGOÀI bán kính mỏm của thước (nơi luật lõm không xét); 1 = như trong.
    pub keo_xa: f32,
    /// CHỈ ĐỂ THỬ (m): phồng ra thêm `phong`·λ sau uốn. 0 (mặc định) = luật "không lồi"; > 0 vi phạm luật lồi của
    /// "không làm xấu" ⇒ ứng viên sẽ bị cổng bác — dùng để in số cho người dùng quyết.
    pub phong: f32,
    /// Cấp ngưỡng chung |V thân − 1| dùng chặn ứng viên nep (P = 0,02; N = nền × 1,05 — chặt hơn).
    pub cap_v_than: xuong_do_da::kieu::CapCong,
    /// GIỮ V THÂN (vòng 4): `Some(p)` ⇒ nếu uốn đủ làm |V thân − 1| vượt max(p × ngưỡng chung ở cấp `cap_v_than`,
    /// |V thân − 1| của lưới vào) thì thu hẹp vùng uốn (bội h ∈ (0, 1) của r_c, chia đôi) tới vùng lớn nhất còn trong
    /// ngưỡng. `None` = như vòng 3 (chỉ chặn sau ở `chon`).
    pub giu_v_than: Option<f32>,
    /// Cách dời đỉnh PHÍA THÂN (theo < 1/2 góc gập) trong vùng uốn (vòng 5).
    pub phia_than: PhiaThan,
}

/// Cách dời đỉnh phía thân (vòng 5, đo ở háng 90 — mục 8e): `Cau` (mặc định) = trượt trên mặt cầu quanh tâm khớp
/// (ô đạt, nhưng bụng lún tới ~35 mm vì mặt thân không phải mặt cầu); `TiepTuyen` = lên mặt phẳng tiếp xúc nghỉ, cùng
/// bán kính (lật ~150, giãn ~420, lồi 12 mm — cổng bác); `Bo` = không dời (lật 58, xuyên 144 — tệ hơn LBS);
/// `KepLun` = như `Cau` rồi đẩy ra theo pháp tuyến LBS (lồi 18 mm, lật ~105 — cổng bác). Ba cách sau chỉ để đo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PhiaThan {
    Cau,
    TiepTuyen,
    Bo,
    /// Như `Cau` nhưng đẩy ra theo pháp tuyến LBS để lún ≤ m (mét).
    KepLun(f32),
}

impl Default for CauHinhNep {
    fn default() -> Self {
        CauHinhNep { be_rong: 2.0, mo_r: 0.5, cac_muc: vec![1.0, 0.75, 0.5], keo_xa: 1.0, phong: 0.0, cap_v_than: xuong_do_da::kieu::CapCong::N, giu_v_than: Some(0.9), phia_than: PhiaThan::Cau }
    }
}

/// Một khớp đã uốn: xương vùng, θ (độ), bán kính chồng r_c (m), hệ số bán kính k ∈ [−1, 1] (0 = giữ bán kính LBS,
/// 1 = về bán kính nghỉ, −1 = kéo vào tới lõm LBS) của phía con (khớp V vùng) và phía thân (khớp V toàn thân),
/// mặt nạ (đỉnh, λ) các đỉnh đã dời.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhopDaUon {
    pub xuong: usize,
    pub theta_do: f32,
    pub r_chong: f32,
    pub k_con: f32,
    pub k_than: f32,
    pub mat_na: Vec<(u32, f32)>,
}

/// Kết quả uốn một tư thế: lưới đích (LBS + Σ_khớp độ dời) và các khớp đã uốn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaNep {
    pub y: Vec<Vec3>,
    pub khop: Vec<KhopDaUon>,
}

/// Uốn mọi khớp của các vùng `vung` trên lưới tắt `x` (LBS + phụ) của tư thế có ma trận da `ma_tran_da`, độ mạnh
/// `manh`. Khớp không có ô chồng → bỏ. Không khớp nào uốn → `None`.
pub fn nguon_nep(nv: &NhanVat, vung: &[VungKhop], ma_tran_da: &[Mat4], x: &[Vec3], ch: &CauHinhNep, manh: f32) -> Option<KetQuaNep> {
    let kq = dung(nv, vung, ma_tran_da, x, ch, (manh, 1.0))?;
    let Some(p) = ch.giu_v_than else { return Some(kq) };
    let tran = xuong_do_da::nen_o::nguong_chung_o(ch.cap_v_than).the_tich_than.map_or(f64::INFINITY, |t| (t * p) as f64);
    let tt = xuong_do_da::the_tich_than::tam_than_chinh(nv, xuong_do_da::the_tich_than::TI_LE_BO_MAC_DINH);
    let v0 = xuong_do_da::the_tich::the_tich_kin(&nv.dinh, &tt).max(1e-30);
    let lech = |y: &[Vec3]| (xuong_do_da::the_tich::the_tich_kin(y, &tt) / v0 - 1.0).abs();
    let cho = tran.max(lech(x));
    if lech(&kq.y) <= cho {
        return Some(kq);
    }
    // vùng uốn lớn nhất (bội h của r_c) còn giữ V thân: uốn mất thể tích vì da phía thân trượt theo góc trên mặt cầu
    // quanh tâm khớp (giữ bán kính) mà mặt thân không phải mặt cầu ⇒ lún vào; mất ~ tỉ lệ với vùng uốn (đo đợt 14).
    let (mut a, mut b, mut tot) = (0.0f32, 1.0f32, None);
    for _ in 0..6 {
        let h = 0.5 * (a + b);
        match dung(nv, vung, ma_tran_da, x, ch, (manh, h)) {
            Some(k) if lech(&k.y) <= cho => (a, tot) = (h, Some(k)),
            _ => b = h,
        }
    }
    tot
}

/// `nguon_nep` với vùng uốn = h × r_c.
fn dung(nv: &NhanVat, vung: &[VungKhop], ma_tran_da: &[Mat4], x: &[Vec3], ch: &CauHinhNep, (manh, he): (f32, f32)) -> Option<KetQuaNep> {
    let xoay = xuong_do_da::lat::xoay_tron(nv, ma_tran_da);
    let tt = xuong_do_da::the_tich_than::tam_than_chinh(nv, xuong_do_da::the_tich_than::TI_LE_BO_MAC_DINH);
    let ke = crate::phong::Ke::moi(nv);
    // khớp có ô chồng (khớp, r_c, phía, vùng V)
    let mut ds = Vec::new();
    for vg in vung {
        let Some(kh) = khop_nep(nv, vg.xuong, ma_tran_da) else { continue };
        let rc = ban_kinh_chong(nv, &kh, &xoay) * he;
        if rc > 0.0 {
            let phia: Vec<bool> = xoay.iter().map(|r| ti_le_theo(r, &kh) >= 0.5).collect();
            // ứng viên hình học → chỉ giữ phần liên thông với họ xương của khớp (`lien`)
            let mut ung = vec![false; x.len()];
            uon(nv, &kh, (rc, manh), ch, x, ((0.0, 0.0), 0.0), &phia, None).iter().for_each(|&(v, _, _)| ung[v as usize] = true);
            let lt = lien::lien_thong(nv, &ke, vg.xuong, &ung);
            ds.push((kh, rc, phia, crate::phong::tam_vung(nv, vg), lt));
        }
    }
    // 2 vòng: mỗi khớp chọn k trên nền = x + độ dời hiện có của các khớp khác (vùng V của khớp kia có thể chung đỉnh)
    let mut doi: Vec<Vec<(u32, Vec3, f32)>> = vec![Vec::new(); ds.len()];
    let mut kk = vec![(0.0f32, 0.0f32); ds.len()];
    for _ in 0..2 {
        for j in 0..ds.len() {
            let mut nen = x.to_vec();
            doi.iter().enumerate().filter(|(i, _)| *i != j).flat_map(|(_, d)| d).for_each(|&(v, p, _)| nen[v as usize] += p - x[v as usize]);
            let (kh, rc, phia, tv, lt) = &ds[j];
            (kk[j], doi[j]) = the_tich::chon_k(nv, kh, (*rc, manh), ch, (x, &nen), &the_tich::Vung { tv, than: &tt, phia, lien: lt });
        }
    }
    let mut y = x.to_vec();
    doi.iter().flatten().for_each(|&(v, p, _)| y[v as usize] += p - x[v as usize]);
    let khop = ds.iter().zip(&doi).zip(&kk).map(|(((kh, rc, ..), d), k)| KhopDaUon {
        xuong: kh.xuong, theta_do: kh.theta.to_degrees(), r_chong: *rc, k_con: k.0, k_than: k.1,
        mat_na: d.iter().map(|&(v, _, l)| (v, l.min(1.0))).collect(),
    }).collect::<Vec<_>>();
    (!khop.is_empty()).then_some(KetQuaNep { y, khop })
}

#[cfg(test)]
#[path = "nep/kiem.rs"]
mod kiem;
