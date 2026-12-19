//! XUAT-3.7 (phần lưới/khung) — KHÔNG nướng lại lưới (lý do: chú thích đầu `tu_the_t`). Giữ nguyên đỉnh, delta
//! nút gạt, pháp tuyến, `Da`; khung mới: `nghi'_b = D_b·nghi_b` (f64 rồi ép f32), `nghich_gan` = IBM cũ.
//!
//! IBM cũ = `nghich_gan` có sẵn, không thì `nghi⁻¹` tính ở f64 rồi ép f32 — đúng như `dong_hoc::ma_tran_da` dùng
//! khi `nghich_gan` = None, nên ma trận da `W·IBM` của khung mới trùng từng bit khung cũ khi W trùng. O(xương).

use glam::{DMat4, Mat4};
use xuong_kieu::kieu::BoKhung;

/// Phép dời cứng (thế giới) của từng xương; None = đứng yên.
pub(super) type Doi = Vec<Option<DMat4>>;

/// Khung mới (lưới của nhân vật giữ y nguyên): khung dời theo `doi` (dài = số xương), IBM giữ như cũ.
pub(super) fn dung_khung(k: &BoKhung, doi: &Doi) -> BoKhung {
    let ibm: Vec<Mat4> = match &k.nghich_gan {
        Some(v) => v.clone(),
        None => k.xuong.iter().map(|x| x.nghi.as_dmat4().inverse().as_mat4()).collect(),
    };
    let mut ra = k.clone();
    for (x, d) in ra.xuong.iter_mut().zip(doi) {
        if let Some(d) = d {
            x.nghi = (*d * x.nghi.as_dmat4()).as_mat4();
        }
    }
    ra.nghich_gan = Some(ibm);
    ra
}
