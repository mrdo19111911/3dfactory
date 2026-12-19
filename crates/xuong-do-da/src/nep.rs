//! Nếp gắt mới: cạnh trong có góc nhị diện > 60° ở tư thế mới mà lúc nghỉ < 30° (so NGẶT).
//! Chuyển từ Python: `_thu/soi_py/soi/khuyu.py::nhi_dien` và `nep_gat` (bản đáp án `_sinh_da_do_chi_so.py`).
//! Mọi phép tính bên trong ở f64.
//!
//! Cạnh trong: khoá (min, max) xuất hiện ở ≥ 2 tam giác của `tam`; như Python, sắp mọi cạnh theo khoá rồi lấy
//! từng cặp KỀ NHAU cùng khoá (cạnh có đúng 2 tam giác → 1 mục; cạnh bội k > 2 → k − 1 mục, thứ tự tam giác
//! ổn định theo vị trí cạnh 01 → 12 → 20). Góc = arccos(clip(n̂_a·n̂_b, −1, 1)), n̂ = n / max(|n|, 1e-20).

use xuong_kieu::kieu::*;

use crate::lat::{phap_mat_f64, sang_f64};

/// Nhị diện tối thiểu (độ) ở tư thế mới để tính là nếp gắt.
pub const NEP_GAT_DO: f32 = 60.0;
/// Nhị diện tối đa (độ) lúc nghỉ để nếp tính là "mới".
pub const NEP_NGHI_DO: f32 = 30.0;

/// Kết quả nếp gắt mới.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaNep {
    /// Số nếp gắt mới (`nep_moi`).
    pub so: u32,
    /// Các cạnh nếp (a < b), thứ tự khoá cạnh tăng dần (`nep_canh`).
    pub canh: Vec<(u32, u32)>,
    /// Nhị diện lớn nhất ở tư thế mới trên mọi cạnh trong (độ; không có cạnh trong → NaN).
    pub nhi_dien_max: f64,
}

/// Các cặp (cạnh, tam giác a, tam giác b) của cạnh trong, theo khoá cạnh tăng dần. Chỉ phụ thuộc `tam`.
pub fn cap_canh_trong(tam: &[[u32; 3]]) -> Vec<((u32, u32), usize, usize)> {
    let mut e: Vec<((u32, u32), usize)> = Vec::with_capacity(3 * tam.len());
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 0)] {
        for (f, t) in tam.iter().enumerate() {
            e.push(((t[a].min(t[b]), t[a].max(t[b])), f));
        }
    }
    e.sort_by_key(|x| x.0); // ổn định: hoà giữ thứ tự 01 → 12 → 20, rồi theo tam giác
    e.windows(2).filter(|w| w[0].0 == w[1].0).map(|w| (w[0].0, w[0].1, w[1].1)).collect()
}

/// Góc (độ) giữa pháp tuyến hai mặt cho từng cặp của `cap_canh_trong`, f64.
pub fn goc_cap_f64(dinh: &[DVec3], tam: &[[u32; 3]], cap: &[((u32, u32), usize, usize)]) -> Vec<f64> {
    let n: Vec<DVec3> = phap_mat_f64(dinh, tam).iter().map(|n| *n / n.length().max(1e-20)).collect();
    cap.iter().map(|&(_, a, b)| n[a].dot(n[b]).clamp(-1.0, 1.0).acos().to_degrees()).collect()
}

/// Mọi cạnh trong: (cạnh (a < b), nhị diện độ), f64.
pub fn nhi_dien_f64(dinh: &[DVec3], tam: &[[u32; 3]]) -> Vec<((u32, u32), f64)> {
    let cap = cap_canh_trong(tam);
    let goc = goc_cap_f64(dinh, tam, &cap);
    cap.iter().zip(goc).map(|(c, g)| (c.0, g)).collect()
}

/// Mọi cạnh trong (chung đúng 2 tam giác): (cạnh (a < b), góc giữa hai pháp tuyến, độ). Thứ tự theo khoá cạnh tăng dần.
pub fn nhi_dien(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<((u32, u32), f32)> {
    nhi_dien_f64(&sang_f64(dinh), tam).into_iter().map(|(c, g)| (c, g as f32)).collect()
}

/// Nếp gắt mới đủ (số, cạnh, nhị diện lớn nhất), f64.
pub fn nep_gat_f64(dinh_nghi: &[DVec3], dinh_moi: &[DVec3], tam: &[[u32; 3]]) -> KetQuaNep {
    let cap = cap_canh_trong(tam);
    let (g0, g1) = (goc_cap_f64(dinh_nghi, tam, &cap), goc_cap_f64(dinh_moi, tam, &cap));
    let canh: Vec<(u32, u32)> = cap
        .iter()
        .zip(g0.iter().zip(&g1))
        .filter(|(_, (&a, &b))| b > NEP_GAT_DO as f64 && a < NEP_NGHI_DO as f64)
        .map(|(c, _)| c.0)
        .collect();
    let nhi_dien_max = g1.iter().copied().reduce(f64::max).unwrap_or(f64::NAN);
    KetQuaNep { so: canh.len() as u32, canh, nhi_dien_max }
}

/// Nếp gắt mới (đầu vào f32, tính f64).
pub fn nep_gat(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> KetQuaNep {
    nep_gat_f64(&sang_f64(dinh_nghi), &sang_f64(dinh_moi), tam)
}

/// Số nếp gắt mới.
pub fn nep_moi(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> u32 {
    nep_gat(dinh_nghi, dinh_moi, tam).so
}
