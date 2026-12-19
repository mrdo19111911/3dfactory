//! Vectơ kích = góc LẮC (swing) của mỗi khớp, bỏ phần VẶN (twist) quanh trục xương.
//! Xoay tương đối của xương c so với cha p, viết trong hệ thế giới lúc nghỉ: Q = R(S_p)ᵀ·R(S_c), S = ma trận da.
//! (Q = B_c·X·B_c⁻¹ với X = độ lệch cục bộ ⇒ vặn thêm quanh trục xương = nhân phải Q với xoay quanh `truc`.)
//! Tách Q = lắc·vặn (vặn quanh `truc`, nhân phải) ⇒ lắc không đổi khi chỉ vặn. Kích = log(lắc) = trục·góc (rad).

use crate::kieu::{KhopLai, Mat4};
use xuong_kieu::kieu::{BoKhung, DMat3, DQuat, DVec3, LopXuong};

/// Các khớp lái của khung: mọi xương CHÍNH có cha và dài > 0 (gốc không lái).
pub fn khop_lai(k: &BoKhung) -> Vec<KhopLai> {
    k.xuong
        .iter()
        .enumerate()
        .filter(|(_, x)| x.lop == LopXuong::Chinh && x.dai > 0.0)
        .filter_map(|(i, x)| {
            let truc = x.nghi.y_axis.truncate().normalize_or_zero();
            x.cha.filter(|_| truc != glam::Vec3::ZERO).map(|c| KhopLai { xuong: i, cha: c, truc })
        })
        .collect()
}

/// Tách lắc–vặn: Q = lắc·vặn, vặn quanh `truc` (đơn vị). Trả (lắc, vặn), cả hai w ≥ 0.
pub fn tach_lac_van(q: DQuat, truc: DVec3) -> (DQuat, DQuat) {
    let q = if q.w < 0.0 { -q } else { q };
    let v = DVec3::new(q.x, q.y, q.z);
    let p = truc * v.dot(truc);
    let t = DQuat::from_xyzw(p.x, p.y, p.z, q.w);
    let l = t.length();
    let van = if l > 1e-12 { t / l } else { DQuat::IDENTITY };
    let lac = q * van.conjugate();
    (if lac.w < 0.0 { -lac } else { lac }, van)
}

/// log của quaternion đơn vị (w ≥ 0) = trục·góc.
pub fn log_q(q: DQuat) -> [f64; 3] {
    let v = DVec3::new(q.x, q.y, q.z);
    let s = v.length();
    if s < 1e-15 {
        return [2.0 * v.x, 2.0 * v.y, 2.0 * v.z];
    }
    let g = 2.0 * s.atan2(q.w);
    let r = v * (g / s);
    [r.x, r.y, r.z]
}

fn xoay_cua(m: &Mat4) -> DMat3 {
    DMat3::from_mat4(m.as_dmat4())
}

/// Kích (lắc, rad) của khớp `kh` từ ma trận da `m` của một tư thế.
pub fn kich_mot(m: &[Mat4], kh: &KhopLai) -> [f64; 3] {
    let (rp, rc) = (xoay_cua(&m[kh.cha]), xoay_cua(&m[kh.xuong]));
    let q = DQuat::from_mat3(&(rp.transpose() * rc)).normalize();
    log_q(tach_lac_van(q, kh.truc.as_dvec3()).0)
}

/// Độ lớn của kích.
pub fn do_lon(x: &[f64; 3]) -> f64 {
    (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt()
}
