//! Biến thể tư thế nắm tay: nhân hệ số góc cho 4 ngón dài / ngón cái (chỉ đo, không đổi tư thế của cổng).
use super::ctx::Ca;
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;

pub fn bien_the(ca: &Ca, g: &TuTheChuan, f_ngon: f64, f_cai: f64) -> TuTheChuan {
    let k = &ca.nv.khung;
    let nghi = nghi_cuc_bo(k);
    let mut t = g.clone();
    for gh in &g.ghi {
        let f = if ca.chuoi[gh.xuong] == 1 { f_cai } else { f_ngon };
        let r0 = DQuat::from_mat3(&DMat3::from_mat4(k.xuong[gh.xuong].nghi.as_dmat4())).normalize();
        let q = DQuat::from_axis_angle(r0.inverse() * gh.truc.as_dvec3(), gh.goc as f64 * f).normalize();
        let qf = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
        t.xoay[gh.xuong] = qf;
        let n = nghi[gh.xuong].clone();
        t.tu_the.cuc_bo[gh.xuong] = Trs { r: (n.r * qf).normalize(), ..n };
    }
    t
}

/// Kiểm f = 1 tái tạo đúng tư thế gốc (độ lệch quaternion lớn nhất).
pub fn lech_tai_tao(ca: &Ca, g: &TuTheChuan) -> f32 {
    let t = bien_the(ca, g, 1.0, 1.0);
    t.tu_the.cuc_bo.iter().zip(&g.tu_the.cuc_bo).map(|(a, b)| 1.0 - a.r.dot(b.r).abs()).fold(0.0, f32::max)
}
