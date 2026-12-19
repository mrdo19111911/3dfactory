//! Trục gập của một khớp (xương vùng so với cha) và phần góc gập mà da của mỗi đỉnh theo.

use crate::kieu::{Mat4, NhanVat, Vec3};
use glam::{Mat3, Quat};

/// Khớp gập: tâm nghỉ `c0`, trục đơn vị `truc`, góc `theta` ∈ (0, π]; hệ (e1 = trục xương con lúc nghỉ ⟂ trục,
/// e2) sao cho con quay +θ từ e1 về e2. `m_cha` = ma trận da của cha (đưa điểm hệ nghỉ của cha ra tư thế).
#[derive(Clone, Debug, PartialEq)]
pub struct KhopNep {
    pub xuong: usize,
    pub c0: Vec3,
    pub truc: Vec3,
    pub theta: f32,
    pub e1: Vec3,
    pub e2: Vec3,
    pub m_cha: Mat4,
}

/// Khớp gập của xương `b` ở tư thế có ma trận da `mt`; `None` nếu gốc, góc ≈ 0 hoặc trục xương song song trục gập.
pub fn khop_nep(nv: &NhanVat, b: usize, mt: &[Mat4]) -> Option<KhopNep> {
    let x = nv.khung.xuong.get(b)?;
    let cha = x.cha?;
    let (mc, mb) = (*mt.get(cha)?, *mt.get(b)?);
    let rel = mc.inverse() * mb;
    let (mut truc, mut theta) = Quat::from_mat4(&rel).normalize().to_axis_angle();
    if theta > std::f32::consts::PI {
        (truc, theta) = (-truc, 2.0 * std::f32::consts::PI - theta);
    }
    if theta.is_nan() || theta <= 1e-3 || !truc.is_finite() {
        return None;
    }
    let u0 = x.nghi.col(1).truncate();
    let e1 = (u0 - truc * u0.dot(truc)).try_normalize()?;
    let mut e2 = truc.cross(e1);
    if rel.transform_vector3(e1).dot(e2) < 0.0 {
        e2 = -e2;
    }
    Some(KhopNep { xuong: b, c0: nv.khung.dau(b), truc, theta, e1, e2, m_cha: mc })
}

impl KhopNep {
    /// Toạ độ trụ lúc nghỉ của `p`: (x dọc trục, r tới trục, ψ ∈ [0, 2π) tính từ e1 về e2).
    pub fn tru(&self, p: Vec3) -> (f32, f32, f32) {
        let q = p - self.c0;
        let xa = q.dot(self.truc);
        let qq = q - self.truc * xa;
        let psi = qq.dot(self.e2).atan2(qq.dot(self.e1));
        (xa, qq.length(), if psi < 0.0 { psi + 2.0 * std::f32::consts::PI } else { psi })
    }
}

/// Phần góc gập (≈ 0 thân … 1 con) mà phép xoay trộn `r` (Σ w·M[:3,:3] của đỉnh) mang theo, đo trên e1 trong hệ cha.
pub fn ti_le_theo(r: &Mat3, kh: &KhopNep) -> f32 {
    let q = Mat3::from_mat4(kh.m_cha).transpose() * (*r * kh.e1);
    q.dot(kh.e2).atan2(q.dot(kh.e1)) / kh.theta
}
