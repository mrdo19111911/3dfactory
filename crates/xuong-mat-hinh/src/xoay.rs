//! Quay mảng da quanh một trục (cuộn môi). Bản THÔ (ghi đè `out`, biên có bậc) — giữ cho tương thích.
//! Toán tử MAT-2.3 đã thay: `phep_mem::xoay_mem` (cộng delta, biên mềm, bỏ qua NaN).

use crate::kieu::{MatNa, Quat, Vec3};

/// Đỉnh trong mặt nạ quay góc `w_i · goc` (rad) quanh trục qua `tam` hướng `truc`; ghi vào `out` (đè lên `dinh`).
pub fn xoay(dinh: &[Vec3], mat_na: &MatNa, tam: Vec3, truc: Vec3, goc: f32, out: &mut [Vec3]) {
    let truc = truc.try_normalize().unwrap_or(Vec3::X);
    for (&i, &w) in mat_na.chi_so.iter().zip(&mat_na.trong_so) {
        let q = Quat::from_axis_angle(truc, goc * w);
        out[i as usize] = tam + q * (dinh[i as usize] - tam);
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn giu_khoang_cach_toi_truc() {
        let d = vec![Vec3::new(0.0, 0.01, 0.0), Vec3::new(0.02, 0.0, 0.01)];
        let m = MatNa { chi_so: vec![0, 1], trong_so: vec![1.0, 0.5] };
        let mut out = d.clone();
        xoay(&d, &m, Vec3::ZERO, Vec3::X, 1.0, &mut out);
        let r = |p: Vec3| (p.y * p.y + p.z * p.z).sqrt();
        assert!((r(out[0]) - r(d[0])).abs() < 1e-7 && (r(out[1]) - r(d[1])).abs() < 1e-7);
        assert!(out[0].distance(d[0]) > 1e-3);
    }
}
