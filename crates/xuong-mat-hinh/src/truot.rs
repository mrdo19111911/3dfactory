//! Trượt mảng da theo tiếp tuyến: chỉ phần của `huong` nằm trong mặt tiếp xúc tại đỉnh.
//! Bản THÔ (rời mặt cong) — giữ cho tương thích. Toán tử MAT-2.3 đã thay nằm ở `truot_mat::truot_tren_mat`
//! (đi từng bước trên `be_mat::BeMat`, đỉnh luôn nằm trên mặt da).

use crate::kieu::{KhungDinh, MatNa, Vec3};

/// `out[i] += w_i · bien_do · (huong chiếu lên mặt tiếp xúc tại i)` cho đỉnh trong mặt nạ.
pub fn truot(mat_na: &MatNa, khung: &[KhungDinh], huong: Vec3, bien_do: f32, out: &mut [Vec3]) {
    for (&i, &w) in mat_na.chi_so.iter().zip(&mat_na.trong_so) {
        let n = khung[i as usize].n;
        out[i as usize] += (huong - n * huong.dot(n)) * (w * bien_do);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::mang_phang;
    use crate::kieu::Ke;
    use crate::khung_dinh::khung_dinh;

    #[test]
    fn truot_tren_mat_phang() {
        let (d, t) = mang_phang(5, 0.01);
        let k = khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len()));
        let m = MatNa { chi_so: vec![12], trong_so: vec![1.0] };
        let mut out = d.clone();
        truot(&m, &k, Vec3::new(1.0, 0.0, 1.0), 0.002, &mut out);
        assert!((out[12] - d[12]).abs_diff_eq(Vec3::new(0.002, 0.0, 0.0), 1e-7));
        assert_eq!(out[0], d[0]);
    }
}
