//! Dữ liệu tam giác thân tính MỘT lần mỗi khung cho đẩy áo nhanh (VAI-2.7, `day_ao::DayAoNhanh`): gốc `a`, hai
//! véc-tơ đối ngẫu `g1`, `g2` (toạ độ trọng tâm của hình chiếu p lên mặt phẳng: v = (p − a)·g1, w = (p − a)·g2,
//! u = 1 − v − w), pháp tuyến đơn vị `n` (suy biến → 0). Mỗi bước đi bộ chỉ còn 3 tích vô hướng trên 48 byte liền
//! (không gián tiếp qua chỉ số đỉnh, không chia, không căn).

use crate::kieu::Vec3;

/// Một tam giác thân ở tư thế hiện tại.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MatTam {
    pub a: Vec3,
    pub g1: Vec3,
    pub g2: Vec3,
    /// Pháp tuyến đơn vị (ngược chiều kim đồng hồ nhìn từ ngoài); `Vec3::ZERO` = tam giác suy biến.
    pub n: Vec3,
}

impl MatTam {
    /// Từ ba đỉnh. Suy biến (diện tích 0 hoặc không hữu hạn) → g1 = g2 = n = 0.
    #[inline]
    pub fn moi(a: Vec3, b: Vec3, c: Vec3) -> MatTam {
        let (e0, e1) = (b - a, c - a);
        let (d00, d01, d11) = (e0.dot(e0), e0.dot(e1), e1.dot(e1));
        let mau = d00 * d11 - d01 * d01;
        let n = e0.cross(e1);
        let l = n.length();
        if !(mau > 0.0) || !mau.is_finite() || !(l > 0.0) || !l.is_finite() {
            return MatTam { a, ..Default::default() };
        }
        let k = 1.0 / mau;
        MatTam { a, g1: (e0 * d11 - e1 * d01) * k, g2: (e1 * d00 - e0 * d01) * k, n: n / l }
    }
}

/// Dựng `mat` cho mọi tam giác (dùng lại bộ nhớ).
pub fn dung_mat(dinh: &[Vec3], tam: &[[u32; 3]], mat: &mut Vec<MatTam>) {
    mat.clear();
    mat.extend(tam.iter().map(|t| { let [a, b, c] = t.map(|i| dinh[i as usize]); MatTam::moi(a, b, c) }));
}
