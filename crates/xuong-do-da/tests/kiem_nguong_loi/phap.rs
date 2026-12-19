//! Số đo "lệch pháp tuyến da phía thân" TỰ CÀI từ định nghĩa: d_v = (p_test − p_ref)·n_ref·1000/s, n_ref = pháp tuyến đỉnh (diện tích) của lưới ref.
//! Tập = đỉnh cùng bên, cách tâm khớp (nghỉ) < R (0,22 s háng / 0,18 s vai), < 0,5 trọng số trên cây con của gốc chi (háng: đùi; vai: xương cha của cánh tay).
use xuong_do_da::cong::ban_kinh_vung::ban_kinh;
use xuong_kieu::kieu::*;

pub fn trong_cay(k: &BoKhung, mut j: usize, g: usize) -> bool {
    loop {
        if j == g {
            return true;
        }
        match k.xuong[j].cha {
            Some(c) => j = c,
            None => return false,
        }
    }
}

pub fn goc_chi(nvk: &NhanVat, x: usize) -> usize {
    let ten = nvk.khung.vrm_cua(x).map(|t| t.ten()).unwrap_or("");
    if ten.contains("UpperArm") { nvk.khung.xuong[x].cha.unwrap_or(x) } else { x }
}

/// Xương thân đại diện để quay cứng: cha của gốc chi.
pub fn xuong_than(nvk: &NhanVat, x: usize) -> usize {
    let g = goc_chi(nvk, x);
    nvk.khung.xuong[g].cha.unwrap_or(g)
}

pub fn tap_than(nvk: &NhanVat, x: usize, s: f32) -> Vec<u32> {
    let da = nvk.da.as_ref().expect("da");
    let g = goc_chi(nvk, x);
    let trong: Vec<bool> = (0..nvk.khung.so_xuong()).map(|j| trong_cay(&nvk.khung, j, g)).collect();
    let c0 = nvk.khung.dau(x);
    let r = ban_kinh(&nvk.khung, x, s).0;
    let ben = if c0.x.abs() > 1e-3 { c0.x.signum() } else { 0.0 };
    (0..nvk.dinh.len() as u32).filter(|&v| {
        let p = nvk.dinh[v as usize];
        if p.distance(c0) >= r || (ben != 0.0 && p.x * ben <= 0.0) {
            return false;
        }
        let (xs, ws) = da.hang(v as usize);
        let w: f64 = xs.iter().zip(ws).filter(|(b, _)| trong[**b as usize]).map(|(_, w)| *w as f64).sum();
        w < 0.5
    }).collect()
}

pub fn n_dinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![[0f64; 3]; dinh.len()];
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize].as_dvec3());
        let f = (b - a).cross(c - a);
        for &i in t {
            let q = &mut n[i as usize];
            q[0] += f.x;
            q[1] += f.y;
            q[2] += f.z;
        }
    }
    n.iter().map(|q| glam::DVec3::new(q[0], q[1], q[2]).normalize_or_zero().as_vec3()).collect()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Do {
    pub max_abs: f32,
    pub lun: f32,
    pub phong: f32,
    pub dem: u32,
}

pub fn d_mot(test: Vec3, r: Vec3, n: Vec3, s: f32) -> f32 {
    ((test - r).as_dvec3().dot(n.as_dvec3()) * 1000.0 / s as f64) as f32
}

pub fn do_lech(tap: &[u32], test: &[Vec3], refp: &[Vec3], n: &[Vec3], s: f32) -> Do {
    let mut r = Do::default();
    for &v in tap {
        let v = v as usize;
        let d = d_mot(test[v], refp[v], n[v], s);
        r.max_abs = r.max_abs.max(d.abs());
        r.lun = r.lun.min(d);
        r.phong = r.phong.max(d);
        r.dem += (d.abs() > 5.0) as u32;
    }
    r
}

/// Tham chiếu "quay cứng theo xương thân": lưới nghỉ nhân ma trận da của xương thân.
pub fn cung_theo_than(nvk: &NhanVat, m: &[Mat4], b: usize) -> Vec<Vec3> {
    nvk.dinh.iter().map(|p| m[b].transform_point3(*p)).collect()
}

/// Bao [lo, hi] mỗi đỉnh (mm, theo pháp tuyến `n`) của các lưới `cac` so với `refp`; tập `tap`.
pub fn bao(tap: &[u32], cac: &[&[Vec3]], refp: &[Vec3], n: &[Vec3], s: f32) -> (Vec<f32>, Vec<f32>) {
    let (mut lo, mut hi) = (vec![0f32; tap.len()], vec![0f32; tap.len()]);
    for c in cac {
        for (i, &v) in tap.iter().enumerate() {
            let d = d_mot(c[v as usize], refp[v as usize], n[v as usize], s);
            lo[i] = lo[i].min(d);
            hi[i] = hi[i].max(d);
        }
    }
    (lo, hi)
}

/// Ra ngoài bao: (max, số đỉnh > 5 mm).
pub fn ngoai_bao(tap: &[u32], test: &[Vec3], refp: &[Vec3], n: &[Vec3], s: f32, lo: &[f32], hi: &[f32]) -> (f32, u32) {
    let (mut mx, mut dem) = (0f32, 0u32);
    for (i, &v) in tap.iter().enumerate() {
        let d = d_mot(test[v as usize], refp[v as usize], n[v as usize], s);
        let o = (lo[i] - d).max(d - hi[i]).max(0.0);
        mx = mx.max(o);
        dem += (o > 5.0) as u32;
    }
    (mx, dem)
}
