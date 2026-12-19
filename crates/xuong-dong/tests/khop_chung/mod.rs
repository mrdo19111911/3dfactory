//! Hàm đo dùng chung cho `khop.rs` và `kiem_1_2.rs`.
use xuong_dong::kieu::*;

pub fn r(d: f64) -> f64 {
    d.to_radians()
}
/// Khoảng cách góc (rad) giữa hai phép quay, q ≡ −q, dạng atan2 (không nhạy √eps quanh 0 như acos).
pub fn goc_q(p: Q, q: Q) -> f64 {
    let d = p.conjugate() * q;
    2.0 * V3::new(d.x, d.y, d.z).length().atan2(d.w.abs())
}
/// Ba điểm: đoạn dưới gập sẵn `g` (độ, âm = phía đối diện) theo phía `phia` (độ) đo từ `toi`⊥ về f = u × toi⊥.
pub fn ba_diem(u: V3, toi: V3, g: f64, phia: f64) -> (V3, V3, V3) {
    let tv = (toi - toi.dot(u) * u).normalize();
    let d = r(phia).cos() * tv + r(phia).sin() * u.cross(tv);
    let a = V3::new(0.1, 1.2, -0.05);
    let b = a + 0.3 * u;
    (a, b, b + 0.27 * (r(g).cos() * u + r(g).sin() * d))
}
/// Góc tuyệt đối (độ) đo TRỰC TIẾP trên hai đoạn sau khi quay đoạn dưới bằng q (quanh đầu giữa).
pub fn goc_thuc(q: Q, (a, b, c): (V3, V3, V3)) -> f64 {
    let (u, w) = ((b - a).normalize(), q * (c - b).normalize());
    u.cross(w).length().atan2(u.dot(w)).to_degrees()
}
