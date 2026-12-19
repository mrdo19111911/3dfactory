//! Phồng: đẩy đỉnh theo pháp tuyến (phồng má). Bản THÔ (biên mặt nạ có bậc) — giữ cho tương thích.
//! Toán tử MAT-2.3 đã thay: `phep_mem::phong_mem` (biên mềm qua `mem::mem_bien`, bỏ qua delta NaN).

use crate::kieu::{KhungDinh, MatNa, Vec3};

/// `out[i] += w_i · bien_do · n_i` cho đỉnh trong mặt nạ (bien_do mét, âm = lõm).
pub fn phong(mat_na: &MatNa, khung: &[KhungDinh], bien_do: f32, out: &mut [Vec3]) {
    for (&i, &w) in mat_na.chi_so.iter().zip(&mat_na.trong_so) {
        out[i as usize] += khung[i as usize].n * (w * bien_do);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::cau;
    use crate::kieu::Ke;
    use crate::khung_dinh::khung_dinh;

    #[test]
    fn phong_5mm() {
        let (d, t) = cau(Vec3::ZERO, 0.09, 12, 24);
        let k = khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len()));
        let m = MatNa { chi_so: vec![50], trong_so: vec![1.0] };
        let mut out = d.clone();
        phong(&m, &k, 0.005, &mut out);
        assert!((out[50].length() - 0.095).abs() < 1e-4);
    }
}
