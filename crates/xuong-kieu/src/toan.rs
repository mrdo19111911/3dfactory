//! Toán xoay dùng chung. Phép nhân/nghịch/xoay véc-tơ/slerp của quaternion dùng thẳng glam:
//! `a * b` (xoay b trước rồi a), `q.inverse()`, `q * v`, `a.slerp(b, t)`.
//! Hệ trục glTF (mét, y lên, mặt +z, +x = trái nhân vật); quaternion (x, y, z, w).

use crate::loi::LoiKieu;
use glam::{DMat3, DQuat, DVec3, Mat3, Mat4, Quat, Vec3, Vec4};

/// Véc-tơ trục–góc (hướng = trục, độ dài = góc rad) → quaternion đơn vị. Véc-tơ 0 → đơn vị.
/// Khớp `dong_hoc.q_tu_truc_goc` của Python.
pub fn q_tu_truc_goc(v: Vec3) -> Quat {
    Quat::from_scaled_axis(v)
}

/// Quaternion → véc-tơ trục–góc (góc trong [0, π], chọn nhánh w ≥ 0). Dùng cho trộn log-quat.
pub fn q_thanh_truc_goc(q: Quat) -> Vec3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.normalize().to_scaled_axis()
}

/// Slerp đường NGẮN: nếu a·b < 0 thì đổi dấu b trước (q ≡ −q), t ∈ [0, 1]. Dùng chung cho mọi nơi lấy mẫu.
pub fn slerp_ngan(a: Quat, b: Quat, t: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    a.slerp(b, t).normalize()
}

/// Ma trận xoay 3×3 → quaternion, w ≥ 0. Trực chuẩn hoá `m` trước (Gram–Schmidt theo cột Y rồi Z),
/// nên chịu được ma trận hơi nhiễu. So với Python (Bar-Itzhack) bằng `goc_lech`, không so từng thành phần.
pub fn ma_tran_thanh_q(m: Mat3) -> Quat {
    // Tính bằng f64 để ca gần 180° và ca nhiễu nhỏ không mất chính xác; ép f32 ở cuối.
    let (c0, c1, c2) = (m.x_axis.as_dvec3(), m.y_axis.as_dvec3(), m.z_axis.as_dvec3());
    let Some(y) = c1.try_normalize() else {
        return Quat::IDENTITY; // ma trận suy biến (cột Y bằng 0): không có hướng nào để lấy
    };
    let z = (c2 - c2.dot(y) * y).try_normalize().or_else(|| c0.cross(y).try_normalize());
    let Some(z) = z else {
        return Quat::IDENTITY;
    };
    let q = DQuat::from_mat3(&DMat3::from_cols(y.cross(z), y, z)).normalize();
    let q = if q.w < 0.0 { -q } else { q };
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Góc (rad, trong [0, π]) giữa hai hướng xoay; coi q và −q là một.
pub fn goc_lech(a: Quat, b: Quat) -> f32 {
    // Công thức ổn định số 4·atan2(|a − s·b|, |a + s·b|), s = dấu(a·b): không mất chính xác gần góc 0
    // như 2·acos(|a·b|) (f32 acos quanh 1 sai tới ~3e-4 rad).
    let (a, b) = (Vec4::from(a.normalize()), Vec4::from(b.normalize()));
    let b = if a.dot(b) < 0.0 { -b } else { b };
    4.0 * (a - b).length().atan2((a + b).length())
}

/// Ma trận nghỉ 4×4 của xương (xương → thế giới): gốc = `dau`, cột Y = hướng đầu→đuôi, cột Z = phần của
/// `truc_phu` vuông góc với Y (chuẩn hoá), cột X = Y × Z. `truc_phu` trùng hướng xương → dùng trục dự phòng
/// (+X nếu |Y.x| < 0,9, ngược lại +Y), như `khung_xuong_tu_dau_duoi` của Python sau đổi trục.
/// Lỗi `DoDaiKhong` khi |đuôi − đầu| < 1e-9.
pub fn khung_tu_dau_duoi(dau: Vec3, duoi: Vec3, truc_phu: Vec3) -> Result<Mat4, LoiKieu> {
    let (d, phu) = (dau.as_dvec3(), truc_phu.as_dvec3());
    let y = duoi.as_dvec3() - d;
    let n = y.length();
    if n < 1e-9 || !n.is_finite() {
        return Err(LoiKieu::DoDaiKhong(format!("xương đầu {dau} → đuôi {duoi}")));
    }
    let y = y / n;
    // Ngưỡng 1e-6 trên phần vuông góc của trục phụ CHƯA chuẩn hoá, như Python.
    let mut z = phu - phu.dot(y) * y;
    if z.length() < 1e-6 {
        // Python (hệ z lên): (1,0,0) nếu |Y.x| < 0,9, không thì (0,0,1). Đổi trục C: (0,0,1) → (0,1,0).
        let khac = if y.x.abs() < 0.9 { DVec3::X } else { DVec3::Y };
        z = khac - khac.dot(y) * y;
    }
    let z = z.normalize();
    let x = y.cross(z);
    let cot = |v: DVec3, w: f32| Vec4::new(v.x as f32, v.y as f32, v.z as f32, w);
    Ok(Mat4::from_cols(cot(x, 0.0), cot(y, 0.0), cot(z, 0.0), dau.extend(1.0)))
}

#[cfg(test)]
#[path = "toan_thu.rs"]
mod thu;
