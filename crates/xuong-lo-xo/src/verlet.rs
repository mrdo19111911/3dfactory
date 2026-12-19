//! Một bước tích phân Verlet của một khớp theo VRMC_springBone 1.0 (three-vrm) — mục TOC-2.1.
//! Hàm thuần trên Vec3/Trs/Mat4: test không cần khung.

use crate::kieu::{DVec3, KhopLoXo, Mat4, Trs, Vec3};

/// Hướng nghỉ của xương ở hệ thế giới theo tư thế HIỆN TẠI của cha:
/// `normalize(tuyến_tính(m_cha) · cb.r · truc)`. Giống three-vrm (boneAxis → initialLocalMatrix →
/// parentMatrixWorld, trừ vị trí xương rồi chuẩn hoá) nhưng bỏ co giãn cục bộ `cb.s`; co giãn của cha
/// được giữ đúng như three-vrm (khi cha co giãn đều thì kết quả = xoay(m_cha)·cb.r·truc).
/// Gốc: `m_cha = IDENTITY`. Vectơ suy biến (độ dài 0 / NaN) → trả `truc` (đã chuẩn hoá nếu được).
#[inline]
pub fn huong_nghi(m_cha: &Mat4, cb: &Trs, truc: Vec3) -> Vec3 {
    let v = m_cha.transform_vector3(cb.r * truc);
    v.try_normalize().unwrap_or_else(|| truc.normalize_or_zero())
}

/// Đuôi dự đoán (chưa giữ độ dài, chưa va chạm):
/// `hien + (hien − truoc)·(1 − can) + huong·cung·dt + huong_trong·luc_trong·dt`
/// (`huong` = `huong_nghi(..)`, `can` = dragForce, `cung` = stiffness, `luc_trong` = gravityPower).
/// Thứ tự cộng giữ cố định (từ trái sang phải) để kết quả lặp lại từng bit.
pub fn verlet(hien: Vec3, truoc: Vec3, huong: Vec3, k: &KhopLoXo, dt: f32) -> Vec3 {
    let quan_tinh = (hien - truoc) * (1.0 - k.can);
    let cung = huong * (k.cung * dt);
    let trong = k.huong_trong * (k.luc_trong * dt);
    hien + quan_tinh + cung + trong
}

/// Bản f64 của `verlet` (trạng thái hạt lưu f64 — TOC-2.2/2.6). Cùng công thức, cùng thứ tự cộng;
/// tham số khớp và `huong` (f32) được nâng lên f64 trước khi nhân.
#[inline]
pub fn verlet_d(hien: DVec3, truoc: DVec3, huong: DVec3, k: &KhopLoXo, dt: f64) -> DVec3 {
    let quan_tinh = (hien - truoc) * (1.0 - k.can as f64);
    let cung = huong * (k.cung as f64 * dt);
    let trong = k.huong_trong.as_dvec3() * (k.luc_trong as f64 * dt);
    hien + quan_tinh + cung + trong
}
