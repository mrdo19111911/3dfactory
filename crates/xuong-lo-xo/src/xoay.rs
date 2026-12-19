//! Hướng mới → quaternion cục bộ (xoay ngắn nhất, không xoắn) — mục TOC-2.3.
//!
//! Công thức three-vrm (`VRMSpringBoneJoint.update`):
//! `to = normalize((parentWorld · initialLocalMatrix)⁻¹ · nextTail)`,
//! `rotation = initialLocalRotation · fromUnitVectors(boneAxis, to)`.
//! Tính nội bộ bằng f64 để ca gần đối đỉnh và ma trận có tỉ lệ vẫn giữ lệch < 1e-5 rad.

use crate::kieu::{Mat4, Quat, Trs, Vec3};
use xuong_kieu::kieu::{DMat3, DQuat, DVec3};

/// Dưới ngưỡng này (bình phương độ dài) coi vector là 0.
const NGUONG_KHONG: f64 = 1e-24;
/// `1 + cos` nhỏ hơn ngưỡng này thì coi là đối đỉnh.
const NGUONG_DOI_DINH: f64 = 1e-12;

/// Xoay ngắn nhất (f64) đưa `tu` về `den`; vector 0 → đơn vị; đối đỉnh → π quanh trục vuông góc cố định.
#[inline]
fn xoay_ngan_nhat_d(tu: DVec3, den: DVec3) -> DQuat {
    if tu.length_squared() < NGUONG_KHONG || den.length_squared() < NGUONG_KHONG {
        return DQuat::IDENTITY;
    }
    let a = tu.normalize();
    let b = den.normalize();
    let w = 1.0 + a.dot(b);
    if w < NGUONG_DOI_DINH {
        // Đối đỉnh: trục vuông góc tất định (chỉ phụ thuộc `a`).
        let truc = a.any_orthonormal_vector();
        return DQuat::from_xyzw(truc.x, truc.y, truc.z, 0.0);
    }
    let c = a.cross(b);
    DQuat::from_xyzw(c.x, c.y, c.z, w).normalize()
}

/// Xoay ngắn nhất đưa hướng đơn vị `tu` về `den` (setFromUnitVectors). Ngược chiều hẳn → xoay π quanh một
/// trục vuông góc bất kỳ (cố định, tất định). Không xoắn quanh `tu`. Vector 0 (hoặc NaN) → đơn vị.
pub fn xoay_ngan_nhat(tu: Vec3, den: Vec3) -> Quat {
    if !tu.is_finite() || !den.is_finite() {
        return Quat::IDENTITY;
    }
    xoay_ngan_nhat_d(tu.as_dvec3(), den.as_dvec3()).as_quat().normalize()
}

/// Xoay cục bộ mới của xương: `cb.r · xoay_ngan_nhat(truc, hướng_cục_bộ)`, với hướng_cục_bộ =
/// normalize((m_cha · cb.ma_tran())⁻¹ · (duoi − đầu)) (đầu = `m_cha · cb.t`). Áp lại vào khung thì
/// hướng đầu→đuôi khớp `duoi` (lệch < 1e-5 rad), xoắn quanh trục xương = 0.
/// `duoi` trùng đầu (hoặc không hữu hạn) → giữ `cb.r`.
pub fn xoay_cuc_bo(m_cha: &Mat4, cb: &Trs, truc: Vec3, duoi: Vec3) -> Quat {
    xoay_cuc_bo_d(m_cha, cb, truc, duoi.as_dvec3())
}

/// Như `xoay_cuc_bo` nhưng nhận đuôi f64 (trạng thái hạt lưu f64): không mất chính xác hướng ở đốt ngắn.
#[inline]
pub fn xoay_cuc_bo_d(m_cha: &Mat4, cb: &Trs, truc: Vec3, duoi: DVec3) -> Quat {
    if !duoi.is_finite() {
        return cb.r;
    }
    let m = m_cha.as_dmat4() * cb.ma_tran().as_dmat4();
    let dau = m.w_axis.truncate();
    // Chỉ cần phần tuyến tính 3×3 (nghịch đảo rẻ hơn ma trận 4×4).
    let huong = DMat3::from_mat4(m).inverse() * (duoi - dau);
    if !huong.is_finite() {
        return cb.r;
    }
    let them = xoay_ngan_nhat_d(truc.as_dvec3(), huong);
    (cb.r.as_dquat() * them).normalize().as_quat().normalize()
}
