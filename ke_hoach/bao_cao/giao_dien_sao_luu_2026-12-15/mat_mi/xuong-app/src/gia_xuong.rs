//! Bộ xương GIẢ cho tầng giả `Xuong`/`Dong` (GD-7.2: chọn xương bằng chuột, gizmo, hoàn tác).
//! 20 xương hình người (tên + cha lấy từ `xuong_bang::gia::cay_xuong()` để khớp cây xương trên bảng), đơn vị m,
//! y lên, nhìn về +z. Mỗi xương là MỘT đoạn (đầu → đuôi).
//!
//! Quy ước xoay tay của bộ giả: `DuAn::xoay_tay[tên]` là quaternion trong HỆ THẾ GIỚI, xoay đuôi quanh đầu của
//! chính xương đó (không lan sang con) — đủ để thấy gizmo có tác dụng; tầng xương thật (GD-7.1/7.6) tự định nghĩa.
use crate::kieu::{Doan, DuAn, Quat};
use xuong_kieu::kieu::Vec3;

/// Màu đoạn xương giả.
pub const MAU_XUONG: [f32; 3] = [0.95, 0.85, 0.3];

/// (đầu, đuôi) của 20 xương, cùng thứ tự với `xuong_bang::gia::cay_xuong()`.
const VI_TRI: [([f32; 3], [f32; 3]); 20] = [
    ([0.0, 0.95, 0.0], [0.0, 1.05, 0.0]),       // hips
    ([0.0, 1.05, 0.0], [0.0, 1.18, 0.01]),      // spine
    ([0.0, 1.18, 0.01], [0.0, 1.30, 0.01]),     // chest
    ([0.0, 1.30, 0.01], [0.0, 1.42, 0.0]),      // upperChest
    ([0.0, 1.42, 0.0], [0.0, 1.52, 0.01]),      // neck
    ([0.0, 1.52, 0.01], [0.0, 1.72, 0.02]),     // head
    ([0.03, 1.40, 0.0], [0.17, 1.42, -0.02]),   // leftShoulder
    ([0.17, 1.42, -0.02], [0.42, 1.40, -0.03]), // leftUpperArm
    ([0.42, 1.40, -0.03], [0.65, 1.39, 0.05]),  // leftLowerArm
    ([0.65, 1.39, 0.05], [0.76, 1.38, 0.08]),   // leftHand
    ([-0.03, 1.40, 0.0], [-0.17, 1.42, -0.02]), // rightShoulder
    ([-0.17, 1.42, -0.02], [-0.42, 1.40, -0.03]),
    ([-0.42, 1.40, -0.03], [-0.65, 1.39, 0.05]),
    ([-0.65, 1.39, 0.05], [-0.76, 1.38, 0.08]),
    ([0.09, 0.93, 0.0], [0.10, 0.52, 0.01]),    // leftUpperLeg
    ([0.10, 0.52, 0.01], [0.10, 0.10, -0.02]),  // leftLowerLeg
    ([0.10, 0.10, -0.02], [0.11, 0.02, 0.13]),  // leftFoot
    ([-0.09, 0.93, 0.0], [-0.10, 0.52, 0.01]),  // rightUpperLeg
    ([-0.10, 0.52, 0.01], [-0.10, 0.10, -0.02]),
    ([-0.10, 0.10, -0.02], [-0.11, 0.02, 0.13]),
];

/// Tên 20 xương giả (theo thứ tự đoạn).
pub fn ten_xuong_gia() -> Vec<String> {
    xuong_bang::gia::cay_xuong().xuong.into_iter().map(|x| x.ten).take(VI_TRI.len()).collect()
}

/// Đoạn xương ở tư thế nghỉ.
pub fn doan_nghi() -> Vec<Doan> {
    VI_TRI.iter().map(|(a, b)| (Vec3::from(*a), Vec3::from(*b), MAU_XUONG)).collect()
}

/// Đoạn xương sau khi áp `du_an.xoay_tay` (quaternion thế giới quanh đầu xương; chuẩn hoá khi dùng, hỏng → bỏ qua).
pub fn doan_tu_the(du_an: &DuAn) -> (Vec<Doan>, Vec<String>) {
    let ten = ten_xuong_gia();
    let mut doan = doan_nghi();
    for (d, n) in doan.iter_mut().zip(&ten) {
        let Some(q) = du_an.xoay_tay.get(n) else { continue };
        let q: Quat = q.normalize();
        if q.is_finite() {
            d.1 = d.0 + q * (d.1 - d.0);
        }
    }
    (doan, ten)
}
