//! Hướng thân người (glTF), chuẩn hoá véc-tơ, trục gập, và đổi f32 ↔ f64 ở biên với lõi.
//! Port phần đầu `bo_xuong/_dong_xoay.py` (TRUOC, TRAI, LEN, don_vi, huong, truc_gap, q_truc, dau_nghi).

use crate::kieu::{BoKhung, LoiDong, M3, M4, Q, V3};
use glam::{Mat4, Quat, Vec3};

/// Hướng mặt nhân vật (+z glTF).
pub const TRUOC: V3 = V3::new(0.0, 0.0, 1.0);
/// Bên trái nhân vật (+x glTF).
pub const TRAI: V3 = V3::new(1.0, 0.0, 0.0);
/// Hướng lên (+y glTF).
pub const LEN: V3 = V3::new(0.0, 1.0, 0.0);
/// Cao độ mặt sàn (y, mét).
pub const SAN: f64 = 0.0;

/// Chuẩn hoá `v`; |v| ≤ 1e-9 thì trả `du_phong` (None → trả nguyên `v`/max(|v|, 1e-300) như Python).
pub fn don_vi(v: V3, du_phong: Option<V3>) -> V3 {
    let n = v.length();
    match du_phong {
        Some(d) if n <= 1e-9 => d,
        _ => v / n.max(1e-300),
    }
}

/// Véc-tơ đơn vị từ `a` tới `b`.
pub fn huong(a: V3, b: V3) -> V3 {
    don_vi(b - a, None)
}

/// Trục đơn vị ⟂ `d` và `toi`: xoay DƯƠNG quanh trục này đưa `d` quay về phía `toi`.
/// `d` ∥ `toi` (|d × toi| < 1e-6) → `LoiDong::NgoaiTam`.
pub fn truc_gap(d: V3, toi: V3) -> Result<V3, LoiDong> {
    let t = d.cross(toi);
    let n = t.length();
    if !(n >= 1e-6) {
        return Err(LoiDong::NgoaiTam(format!(
            "truc_gap: hướng xương {d} trùng với hướng gập {toi}, không xác định được trục"
        )));
    }
    Ok(t / n)
}

/// Quaternion từ véc-tơ trục–góc (hướng = trục, độ dài = góc rad), đúng công thức `dong_hoc.q_tu_truc_goc`
/// của Python (góc ≤ 1e-12 → hệ số 0,5, không chia cho 0).
pub fn q_tu_truc_goc_d(v: V3) -> Q {
    let goc = v.length();
    let he_so = if goc > 1e-12 { (goc / 2.0).sin() / goc } else { 0.5 };
    let xyz = v * he_so;
    Q::from_xyzw(xyz.x, xyz.y, xyz.z, (goc / 2.0).cos())
}

/// Quaternion xoay quanh `truc` (được chuẩn hoá) một góc `goc` (rad).
pub fn q_truc(truc: V3, goc: f64) -> Q {
    q_tu_truc_goc_d(don_vi(truc, None) * goc)
}

/// Đầu xương `i` lúc nghỉ (thế giới, f64).
pub fn dau_nghi(k: &BoKhung, i: usize) -> V3 {
    sang_d(k.dau(i))
}

/// Phần xoay R0 (3×3, f64) của ma trận nghỉ xương `i`; cột Y = hướng đầu→đuôi. Trực chuẩn hoá ở f64
/// (`truc_chuan`) để R0ᵀ đúng là R0⁻¹ dù nghỉ f32 lệch trực giao ~1e-7.
pub fn xoay_nghi(k: &BoKhung, i: usize) -> M3 {
    truc_chuan(M3::from_mat4(m4_sang_d(k.xuong[i].nghi)))
}

/// Trực chuẩn hoá ma trận xoay giữ HƯỚNG cột Y (hướng xương): y = Y/|Y|, z = phần ⟂ y của Z, x = y × z
/// (như `khung_tu_dau_duoi`). Cột suy biến → trả nguyên `m`.
pub fn truc_chuan(m: M3) -> M3 {
    let Some(y) = m.y_axis.try_normalize() else { return m };
    let Some(z) = (m.z_axis - m.z_axis.dot(y) * y).try_normalize() else { return m };
    M3::from_cols(y.cross(z), y, z)
}

/// f32 → f64.
pub fn sang_d(v: Vec3) -> V3 {
    v.as_dvec3()
}

/// f64 → f32.
pub fn sang_f(v: V3) -> Vec3 {
    v.as_vec3()
}

/// Quaternion f32 → f64.
pub fn q_sang_d(q: Quat) -> Q {
    q.as_dquat()
}

/// Quaternion f64 → f32.
pub fn q_sang_f(q: Q) -> Quat {
    q.as_quat()
}

/// Ma trận 4×4 f32 → f64.
pub fn m4_sang_d(m: Mat4) -> M4 {
    m.as_dmat4()
}
