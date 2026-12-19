//! Phồng và xoay có biên mặt nạ mềm (MAT-2.3). Cả hai CỘNG delta vào `out` (ghép được nhiều toán tử nối
//! tiếp trên cùng mảng), trọng số qua `mem::mem_bien` nên biên vùng không có bậc.
//! Bản thô giữ nguyên ở `phong::phong`, `xoay::xoay` (chữ ký cũ, đang có người dùng).

use crate::kieu::{KhungDinh, MatNa, Quat, Vec3};
use crate::mem::mem_bien;

/// `out[i] += w'_i · bien_do · n_i` (bien_do mét, âm = lõm; w' = trọng số đã làm mềm biên ở `cat`).
/// Đỉnh có delta không hữu hạn (NaN/∞ ở biên độ, trọng số, pháp tuyến hay `cat`) bị bỏ qua: `out` giữ nguyên.
pub fn phong_mem(mat_na: &MatNa, khung: &[KhungDinh], bien_do: f32, cat: f32, out: &mut [Vec3]) {
    let m = mem_bien(mat_na, cat);
    for (&i, &w) in m.chi_so.iter().zip(&m.trong_so) {
        let i = i as usize;
        if let (Some(k), true) = (khung.get(i), i < out.len()) {
            let d = k.n * (w * bien_do);
            if d.is_finite() {
                out[i] += d;
            }
        }
    }
}

/// Đỉnh trong mặt nạ quay góc `w'_i · goc` (rad) quanh trục qua `tam` hướng `truc`;
/// `out[i] += (vị trí quay − dinh[i])`. Khoảng cách tới trục giữ nguyên (phép quay cứng từng đỉnh).
/// Trục suy biến/NaN, `tam` hay `goc` không hữu hạn: không làm gì. Đỉnh cho delta không hữu hạn (đỉnh NaN,
/// trọng số NaN): bỏ qua, `out` của đỉnh đó giữ nguyên.
pub fn xoay_mem(dinh: &[Vec3], mat_na: &MatNa, tam: Vec3, truc: Vec3, goc: f32, cat: f32, out: &mut [Vec3]) {
    let Some(truc) = truc.try_normalize() else { return };
    if !tam.is_finite() || !goc.is_finite() {
        return;
    }
    let m = mem_bien(mat_na, cat);
    for (&i, &w) in m.chi_so.iter().zip(&m.trong_so) {
        let i = i as usize;
        if i < dinh.len() && i < out.len() && w > 0.0 {
            let q = Quat::from_axis_angle(truc, goc * w);
            let d = tam + q * (dinh[i] - tam) - dinh[i];
            if d.is_finite() {
                out[i] += d;
            }
        }
    }
}

#[cfg(test)]
#[path = "phep_mem_thu.rs"]
mod thu;
