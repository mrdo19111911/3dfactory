//! Đo lưới tóc đã căn so với da thân + bước đẩy phần dư (TOC-3.1): % đỉnh ngoài da trước/sau đẩy, kc nhỏ
//! nhất, % đỉnh bị dời > 10 mm, dời lớn nhất. O(n) truy vấn `TruongKc` (+ các lượt của `day_khoi_da`).

use crate::kieu::{TruongKc, Vec3};
pub use crate::kieu_can::DoCan;
use crate::nguon_toc::day_khoi_da;

/// Ngưỡng "dời lớn" của tiêu chí (m).
pub const DOI_LON: f32 = 0.010;

/// (tỉ lệ đỉnh kc ≥ 0 trong số đỉnh có kc hữu hạn, kc nhỏ nhất, số đỉnh kc NaN). Rỗng → (1, +∞, 0).
pub fn ngoai_da(dinh: &[Vec3], da: &dyn TruongKc) -> (f64, f32, usize) {
    let (mut ngoai, mut huu, mut min, mut nan) = (0usize, 0usize, f32::INFINITY, 0usize);
    for &p in dinh {
        let d = da.kc(p).0;
        if d.is_nan() {
            nan += 1;
            continue;
        }
        huu += 1;
        ngoai += (d >= 0.0) as usize;
        min = min.min(d);
    }
    (if huu == 0 { 1.0 } else { ngoai as f64 / huu as f64 }, min, nan)
}

/// Đo trước đẩy → `day_khoi_da(dinh, da, toi_thieu)` → đo sau đẩy + độ dời từng đỉnh.
pub fn day_va_do(dinh: &mut [Vec3], da: &dyn TruongKc, toi_thieu: f32) -> DoCan {
    let goc = dinh.to_vec();
    let (ngoai_truoc, min_truoc, nan0) = ngoai_da(dinh, da);
    let so_day = day_khoi_da(dinh, da, toi_thieu);
    let (ngoai_sau, min_sau, nan1) = ngoai_da(dinh, da);
    let doi: Vec<f32> = dinh.iter().zip(&goc).map(|(a, b)| a.distance(*b)).collect();
    let lon = doi.iter().filter(|&&x| x > DOI_LON).count();
    DoCan {
        so_dinh: dinh.len(),
        ngoai_truoc,
        min_truoc,
        ngoai_sau,
        min_sau,
        so_day,
        doi_tren_10mm: if dinh.is_empty() { 0.0 } else { lon as f64 / dinh.len() as f64 },
        doi_max: doi.iter().copied().fold(0.0f32, f32::max),
        khong_huu_han: nan0.max(nan1),
    }
}
