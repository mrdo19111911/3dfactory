//! Phần chung: số ngẫu nhiên, lưới giả, đáp số f64, bản chép thuật toán xem cũ, nạp đáp án Antonia.
use glam::{DMat4, DQuat, DVec3, Mat4, Vec3, Vec3A};
use xuong_da::dqs::dqs_csr;
use xuong_da::kieu::*;

pub struct R(pub u64);
impl R {
    pub fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn s(&mut self) -> f64 { self.f() * 2.0 - 1.0 }
    pub fn u(&mut self, n: usize) -> usize { ((self.f() * n as f64) as usize).min(n - 1) }
    pub fn v(&mut self) -> Vec3 { Vec3::new(self.s() as f32, self.s() as f32, self.s() as f32) }
    pub fn cung(&mut self) -> DMat4 {
        let t = DVec3::new(self.s(), self.s(), self.s() + 1e-3).normalize();
        DMat4::from_rotation_translation(DQuat::from_axis_angle(t, self.s() * std::f64::consts::PI), DVec3::new(self.s(), self.s(), self.s()) * 0.5)
    }
}
pub fn bits(v: &[Vec3]) -> Vec<[u32; 3]> { v.iter().map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect() }
pub fn lech(a: &[Vec3], b: &[Vec3]) -> f64 { a.iter().zip(b).map(|(p, q)| (p.as_dvec3() - q.as_dvec3()).length()).fold(0.0, f64::max) }

/// Lưới ngẫu nhiên: n đỉnh, 1..=max_k xương/đỉnh (khác nhau), w giảm dần Σ=1, 2n tam giác (3 đỉnh khác nhau).
pub fn luoi(n: usize, nb: usize, max_k: usize, r: &mut R) -> (Vec<Vec3>, Vec<[u32; 3]>, Da) {
    let dinh: Vec<Vec3> = (0..n).map(|_| r.v()).collect();
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..n {
        let k = (1 + r.u(max_k)).min(nb);
        let mut xs: Vec<u32> = Vec::new();
        while xs.len() < k { let b = r.u(nb) as u32; if !xs.contains(&b) { xs.push(b) } }
        let mut w: Vec<f64> = (0..k).map(|_| r.f() + 0.05).collect();
        w.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let t: f64 = w.iter().sum();
        da.xuong.extend(&xs);
        da.trong_so.extend(w.iter().map(|x| (x / t) as f32));
        da.con_tro.push(da.xuong.len() as u32);
    }
    let tam = (0..2 * n).map(|_| { let a = r.u(n); [a as u32, ((a + 1 + r.u(n - 1)) % n) as u32, ((a + 1 + r.u(n - 2).min(n - 3)) % n) as u32] }).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
    (dinh, tam, da)
}
pub fn mats(nb: usize, r: &mut R) -> Vec<Mat4> { (0..nb).map(|_| r.cung().as_mat4()).collect() }
pub fn gan_lbs(da: &Da, ma: &[Mat4], d: &[Vec3]) -> Vec<Vec3> { let mut o = vec![Vec3::NAN; d.len()]; lbs_csr(da, ma, d, &mut o); o }
pub fn gan_dqs(da: &Da, ma: &[Mat4], d: &[Vec3]) -> Vec<Vec3> { let mut o = vec![Vec3::NAN; d.len()]; dqs_csr(da, ma, d, &mut o); o }
pub fn lbs64(da: &Da, ma: &[Mat4], d: &[Vec3]) -> Vec<DVec3> {
    (0..d.len()).map(|i| { let (xs, ws) = da.hang(i); if xs.is_empty() { return d[i].as_dvec3() }
        xs.iter().zip(ws).map(|(&b, &w)| ma[b as usize].as_dmat4().transform_point3(d[i].as_dvec3()) * w as f64).sum() }).collect()
}
pub fn lech64(a: &[Vec3], b: &[DVec3]) -> f64 { a.iter().zip(b).map(|(p, q)| (p.as_dvec3() - *q).length()).fold(0.0, f64::max) }

/// Chép nguyên phép tính `gan_xuong` + `phap_tuyen` (scatter) của xuong-xem/src/da.rs (Vec3A).
pub fn xem_gan(da: &Da, ma: &[Mat4], dinh: &[Vec3]) -> Vec<Vec3> {
    let k: Vec<[Vec3A; 4]> = ma.iter().map(|m| [m.x_axis, m.y_axis, m.z_axis, m.w_axis].map(Vec3A::from_vec4)).collect();
    let mut o = dinh.to_vec();
    let n = o.len().min(da.con_tro.len().saturating_sub(1));
    for (p, c) in o[..n].iter_mut().zip(da.con_tro.windows(2)) {
        let (a, b) = (c[0] as usize, c[1] as usize);
        if a >= b { continue }
        let mut m = [Vec3A::ZERO; 4];
        for (&x, &w) in da.xuong[a..b].iter().zip(&da.trong_so[a..b]) {
            let Some(q) = k.get(x as usize) else { continue };
            for j in 0..4 { m[j] += q[j] * w; }
        }
        *p = Vec3::from(m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3]);
    }
    o
}
pub fn xem_phap(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ph = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
        if a >= dinh.len() || b >= dinh.len() || c >= dinh.len() { continue }
        let pa = Vec3A::from(dinh[a]);
        let m = Vec3::from((Vec3A::from(dinh[b]) - pa).cross(Vec3A::from(dinh[c]) - pa));
        ph[a] += m; ph[b] += m; ph[c] += m;
    }
    ph.iter().map(|p| p.try_normalize().unwrap_or(Vec3::Y)).collect()
}

pub type Antonia = (Vec<Vec3>, Vec<[u32; 3]>, Da, Vec<String>, Vec<Vec<Mat4>>);
pub fn antonia() -> Antonia {
    let v = xuong_vang::nap::nap("da", "lbs_antonia").unwrap().expect("THIẾU đáp án lbs_antonia.npz");
    let u = |k: &str| v.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<_>>();
    let tam = u("vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let ten = v.chuoi("vao.tu_the.ten").unwrap();
    let ma = ten.iter().map(|t| v.mat4(&format!("ra.ma_tran_da.{t}")).unwrap()).collect();
    (v.vec3("vao.dinh").unwrap(), tam, da, ten, ma)
}
