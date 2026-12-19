//! Đếm "mảnh tóc đặc cắt tai" đúng định nghĩa `goc_tai.txt` (bản Rust của `ngoai/_cong_cu_toc/goc_tai/{cat_tai, giao_tt,
//! toc_tai}.py`): vùng = hộp (y, z) của mặt nạ tai ± 4 mm; tam giác tóc ứng viên: dau·max x > 0,03 và chồng hộp;
//! giao tam giác–tam giác CHÍNH XÁC (6 phép cạnh–tam giác Möller–Trumbore f64, EPS 1e-12 tương đối, đồng phẳng bỏ qua);
//! "đặc" = trung bình alpha (sau làm sắc G-6) tại 6 điểm trong tam giác ≥ 0,5; không ảnh ⇒ đặc hết.
use xuong_kieu::kieu::{AnhRgba8, DVec3, Vec2, Vec3};
use xuong_toc::tim_tai::TaiMotBen;

type V = DVec3;

const LE: f64 = 0.004;
const EPS: f64 = 1e-12;

/// Tam giác đặc (như `toc_tai.opaque_tam_giac`).
pub fn dac(tam: &[[u32; 3]], uv: &[Vec2], a: Option<&AnhRgba8>) -> Vec<bool> {
    let Some(a) = a.filter(|_| !uv.is_empty()) else { return vec![true; tam.len()] };
    let bar = [[0.2, 0.2], [0.6, 0.2], [0.2, 0.6], [0.45, 0.1], [0.1, 0.45], [0.45, 0.45]];
    let (w, h) = (a.rong as i64, a.cao as i64);
    tam.iter().map(|t| {
        let [p0, p1, p2] = t.map(|i| uv[i as usize].as_dvec2());
        let s: f64 = bar.iter().map(|[u, v]| {
            let q = (1.0 - u - v) * p0 + *u * p1 + *v * p2;
            let px = ((q.x * w as f64).floor() as i64).rem_euclid(w);
            let py = ((q.y * h as f64).floor() as i64).rem_euclid(h);
            let al = a.dl[((py * w + px) * 4 + 3) as usize] as f32 / 255.0;
            ((al - 0.35) * 8.0 + 0.5).clamp(0.0, 1.0) as f64
        }).sum();
        s / bar.len() as f64 >= 0.5
    }).collect()
}

fn canh_xuyen(p: V, q: V, t: &[V; 3]) -> bool {
    let (e1, e2, d) = (t[1] - t[0], t[2] - t[0], q - p);
    let pv = d.cross(e2);
    let det = e1.dot(pv);
    if !(det.abs() > EPS * (e1.length() * d.length() * e2.length() + 1e-30)) { return false }
    let inv = 1.0 / det;
    let s = p - t[0];
    let u = s.dot(pv) * inv;
    let qv = s.cross(e1);
    let v = d.dot(qv) * inv;
    let tt = e2.dot(qv) * inv;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&tt)
}

fn cat_cap(a: &[V; 3], b: &[V; 3]) -> bool {
    [(a, b), (b, a)].iter().any(|(x, y)| (0..3).any(|k| canh_xuyen(x[k], x[(k + 1) % 3], y)))
}

fn hop(t: &[V; 3]) -> (V, V) {
    (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]))
}

/// Tai B một bên đã chuẩn bị: tam giác (f64) + hộp bao từng cái + vùng (y, z) ± 4 mm.
pub struct TaiDem {
    dau: f64,
    tg: Vec<([V; 3], (V, V))>,
    vung: [f64; 4],
}

pub fn tai_dem(da: &[Vec3], tam: &[[u32; 3]], t: &TaiMotBen) -> TaiDem {
    let tg = t.tg.iter().map(|&i| { let p = tam[i as usize].map(|j| da[j as usize].as_dvec3()); (p, hop(&p)) }).collect();
    TaiDem { dau: t.dau as f64, tg, vung: [t.hop[0] - LE, t.hop[1] + LE, t.hop[2] - LE, t.hop[3] + LE] }
}

/// Số tam giác tóc ĐẶC (duy nhất) cắt tam giác da tai `t`.
pub fn cat_dac(p: &[Vec3], tam: &[[u32; 3]], dac: &[bool], t: &TaiDem) -> usize {
    let mut n = 0;
    for (h, tr) in tam.iter().enumerate() {
        if !dac[h] { continue }
        let q = tr.map(|i| p[i as usize].as_dvec3());
        let (lo, hi) = hop(&q);
        let mx = (t.dau * q[0].x).max(t.dau * q[1].x).max(t.dau * q[2].x);
        if !(mx > 0.03 && hi.y >= t.vung[0] && lo.y <= t.vung[1] && hi.z >= t.vung[2] && lo.z <= t.vung[3]) { continue }
        let cat = t.tg.iter().any(|(s, (slo, shi))| slo.cmple(hi).all() && shi.cmpge(lo).all() && cat_cap(s, &q));
        n += usize::from(cat);
    }
    n
}
