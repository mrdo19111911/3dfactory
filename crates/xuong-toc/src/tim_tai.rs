//! Tìm vành tai trên da đầu (G-11, CÙNG một luật cho đầu mẫu A và nhân vật B; bản Rust của `goc_tai/tai.py`).
//! Bản đồ |x| của mặt NGOÀI CÙNG nhìn ngang từ phía `dau` (lưới 1 mm, tâm điểm ảnh ở (k + 0,5) mm theo y và z);
//! hộp tai quanh tâm O: y ∈ [O.y − 85; O.y + 45] mm, z ∈ [O.z − 75; O.z + 10] mm; mặt sọ = nội suy thin-plate
//! (cực tiểu Σ(Laplace u)²) từ khung 2 điểm ảnh quanh hộp, giải CG f64 đúng 3000 vòng như bản Python (số đo tham chiếu
//! `tai_hinh.json` lấy từ đó); tai = điểm ảnh nhô > 3 mm, giữ thành phần liên thông 8 láng giềng lớn nhất;
//! tam giác tai = tâm trong hộp, đúng bên (dau·cx > 0), cao hơn mặt sọ > 3 mm. Tất định, không ngẫu nhiên.
use crate::kieu::Vec3;

const NGUONG: f64 = 0.003;
const LAN_CG: usize = 3000;

/// Tai tìm được ở một bên. `hop` = (y nhỏ, y lớn, z nhỏ, z lớn) của tâm điểm ảnh tai (m).
#[derive(Clone, Debug, Default)]
pub struct TaiMotBen {
    pub dau: f32,
    pub dien_tich: usize,
    pub hop: [f64; 4],
    /// Chỉ số tam giác tai trong `tam` đầu vào.
    pub tg: Vec<u32>,
}

/// Lưới cửa sổ: hàng r ↔ ky = ky0 − r (y giảm dần như ảnh Python), cột c ↔ kz = kz0 + c.
struct Cua {
    ky0: i64,
    kz0: i64,
    nr: usize,
    nc: usize,
    hop: [f64; 4],
}

impl Cua {
    fn y(&self, r: usize) -> f64 { (self.ky0 - r as i64) as f64 * 1e-3 + 5e-4 }
    fn z(&self, c: usize) -> f64 { (self.kz0 + c as i64) as f64 * 1e-3 + 5e-4 }
    fn trong(&self, y: f64, z: f64) -> bool { y >= self.hop[0] && y <= self.hop[1] && z >= self.hop[2] && z <= self.hop[3] }
}

fn cua(o: Vec3) -> Cua {
    let (oy, oz) = (o.y as f64, o.z as f64);
    let hop = [oy - 0.085, oy + 0.045, oz - 0.075, oz + 0.010];
    let (ky_lo, ky_hi) = ((hop[0] * 1e3 - 0.5).ceil() as i64, (hop[1] * 1e3 - 0.5).floor() as i64);
    let (kz_lo, kz_hi) = ((hop[2] * 1e3 - 0.5).ceil() as i64, (hop[3] * 1e3 - 0.5).floor() as i64);
    Cua { ky0: ky_hi + 2, kz0: kz_lo - 2, nr: (ky_hi - ky_lo + 5) as usize, nc: (kz_hi - kz_lo + 5) as usize, hop }
}

/// Ảnh dau·x của mặt ngoài cùng (NaN = không trúng). Chỉ tam giác của đầu: mọi đỉnh y > O.y − 0,345 và |x| < 0,16
/// (như `ben.cat_dau` với O.y của Antonia: 1,30 m).
fn ban_do(dinh: &[Vec3], tam: &[[u32; 3]], o: Vec3, dau: f64, w: &Cua) -> Vec<f64> {
    let mut x = vec![f64::NAN; w.nr * w.nc];
    let y_duoi = o.y as f64 - 0.345;
    for t in tam {
        let p = t.map(|i| dinh[i as usize].as_dvec3());
        if !p.iter().all(|q| q.y > y_duoi && q.x.abs() < 0.16) { continue }
        let (ylo, yhi) = (p[0].y.min(p[1].y).min(p[2].y), p[0].y.max(p[1].y).max(p[2].y));
        let (zlo, zhi) = (p[0].z.min(p[1].z).min(p[2].z), p[0].z.max(p[1].z).max(p[2].z));
        let r0 = ((w.ky0 as f64 + 0.5) - yhi * 1e3).ceil().max(0.0) as usize;
        let r1 = ((w.ky0 as f64 + 0.5) - ylo * 1e3).floor().min(w.nr as f64 - 1.0);
        let c0 = (zlo * 1e3 - 0.5 - w.kz0 as f64).ceil().max(0.0) as usize;
        let c1 = (zhi * 1e3 - 0.5 - w.kz0 as f64).floor().min(w.nc as f64 - 1.0);
        if r1 < r0 as f64 || c1 < c0 as f64 { continue }
        let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
        let det = e1.y * e2.z - e2.y * e1.z;
        if det.abs() < 1e-14 { continue }
        for r in r0..=r1 as usize {
            for c in c0..=c1 as usize {
                let (dy, dz) = (w.y(r) - p[0].y, w.z(c) - p[0].z);
                let u = (dy * e2.z - e2.y * dz) / det;
                let v = (e1.y * dz - dy * e1.z) / det;
                if u < 0.0 || v < 0.0 || u + v > 1.0 { continue }
                let xv = dau * (p[0].x + u * e1.x + v * e2.x);
                let o_ = &mut x[r * w.nc + c];
                if !(*o_ >= xv) { *o_ = xv }
            }
        }
    }
    x
}

/// Laplace 5 điểm trên phần trong cửa sổ (hàng / cột viền của `o` không ghi).
fn lap(v: &[f64], o: &mut [f64], nr: usize, nc: usize) {
    for r in 1..nr - 1 {
        let (up, mid, dn) = (&v[(r - 1) * nc..r * nc], &v[r * nc..(r + 1) * nc], &v[(r + 1) * nc..(r + 2) * nc]);
        let o = &mut o[r * nc + 1..(r + 1) * nc - 1];
        for (((o, w), u), d) in o.iter_mut().zip(mid.windows(3)).zip(&up[1..]).zip(&dn[1..]) {
            *o = u + d + w[0] + w[2] - 4.0 * w[1];
        }
    }
}

/// A(v) = Lᵀ L v · m (L = Laplace trên phần trong; Lᵀ = cùng khuôn với L đệm 0 ngoài phần trong, nên viết dạng gom).
/// `l` là bộ đệm cỡ nr·nc có viền 0 (không bao giờ ghi viền); `mf` = mặt nạ 0 / 1.
fn toan_tu(v: &[f64], mf: &[f64], nr: usize, nc: usize, l: &mut [f64], o: &mut [f64]) {
    lap(v, l, nr, nc);
    lap(l, o, nr, nc);
    o.iter_mut().zip(mf).for_each(|(x, m)| *x *= m);
}

/// Tích vô hướng, 8 tổng riêng (cho phép véc-tơ hoá; thứ tự cộng cố định ⇒ tất định).
fn cham(a: &[f64], b: &[f64]) -> f64 {
    let mut s = [0.0f64; 8];
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let du: f64 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ca.zip(cb) {
        for i in 0..8 {
            s[i] += x[i] * y[i];
        }
    }
    s.iter().sum::<f64>() + du
}

/// Mặt sọ trong cửa sổ (như `tai.mat_so`): ngoài hộp = x; khung khuyết lấy nút khung hợp lệ gần nhất.
fn mat_so(x: &[f64], m: &[bool], nr: usize, nc: usize) -> Vec<f64> {
    let mut u = x.to_vec();
    let khung: Vec<usize> = (0..u.len()).filter(|&k| !m[k]).collect();
    let tot: Vec<usize> = khung.iter().copied().filter(|&k| x[k].is_finite()).collect();
    for &k in khung.iter().filter(|&&k| !x[k].is_finite()) {
        let d2 = |j: usize| { let (a, b) = ((j / nc) as i64 - (k / nc) as i64, (j % nc) as i64 - (k % nc) as i64); a * a + b * b };
        if let Some(&j) = tot.iter().min_by_key(|&&j| d2(j)) { u[k] = x[j] }
    }
    let tb = khung.iter().map(|&k| u[k]).sum::<f64>() / khung.len().max(1) as f64;
    (0..u.len()).filter(|&k| m[k]).for_each(|k| u[k] = tb);
    let n = u.len();
    let mf: Vec<f64> = m.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect();
    let (mut l, mut ap) = (vec![0.0; n], vec![0.0; n]);
    toan_tu(&u, &mf, nr, nc, &mut l, &mut ap);
    let mut r: Vec<f64> = ap.iter().map(|a| -a).collect();
    let mut p = r.clone();
    let mut v = vec![0.0; n];
    let mut rr = cham(&r, &r);
    for _ in 0..LAN_CG {
        toan_tu(&p, &mf, nr, nc, &mut l, &mut ap);
        let pap = cham(&p, &ap);
        if !(pap != 0.0) { break }
        let al = rr / pap;
        v.iter_mut().zip(&p).for_each(|(vk, pk)| *vk += al * pk);
        r.iter_mut().zip(&ap).for_each(|(rk, ak)| *rk -= al * ak);
        let rn = cham(&r, &r);
        if rn < 1e-24 { break }
        let be = rn / rr;
        p.iter_mut().zip(&r).for_each(|(pk, rk)| *pk = rk + be * *pk);
        rr = rn;
    }
    (0..n).map(|k| if m[k] { u[k] + v[k] } else { x[k] }).collect()
}

/// Thành phần liên thông 8 láng giềng lớn nhất (hoà → thành phần gặp trước theo thứ tự hàng).
fn lon_nhat(mk: &[bool], nr: usize, nc: usize) -> Vec<bool> {
    let (mut nhan, mut tot, mut so) = (vec![0u32; mk.len()], (0u32, 0usize), 0u32);
    for s in 0..mk.len() {
        if !mk[s] || nhan[s] != 0 { continue }
        so += 1;
        nhan[s] = so;
        let (mut ngan, mut dem) = (vec![s], 0usize);
        while let Some(k) = ngan.pop() {
            dem += 1;
            let (r, c) = ((k / nc) as i64, (k % nc) as i64);
            for (dr, dc) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                let (r2, c2) = (r + dr, c + dc);
                if r2 < 0 || c2 < 0 || r2 >= nr as i64 || c2 >= nc as i64 { continue }
                let j = r2 as usize * nc + c2 as usize;
                if mk[j] && nhan[j] == 0 { nhan[j] = so; ngan.push(j) }
            }
        }
        if dem > tot.1 { tot = (so, dem) }
    }
    nhan.iter().map(|&n| n != 0 && n == tot.0).collect()
}

/// Tìm tai bên `dau` (+1 = +x) trên lưới da (`dinh`, `tam`) quanh tâm O.
pub fn tim_tai(dinh: &[Vec3], tam: &[[u32; 3]], o: Vec3, dau: f32) -> TaiMotBen {
    let w = cua(o);
    let (nr, nc) = (w.nr, w.nc);
    let x = ban_do(dinh, tam, o, dau as f64, &w);
    let m: Vec<bool> = (0..nr * nc).map(|k| w.trong(w.y(k / nc), w.z(k % nc))).collect();
    let rf = mat_so(&x, &m, nr, nc);
    let nho: Vec<bool> = (0..nr * nc).map(|k| m[k] && x[k].is_finite() && x[k] - rf[k] > NGUONG).collect();
    let mk = lon_nhat(&nho, nr, nc);
    let mut hop = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    let mut dien_tich = 0;
    for k in (0..nr * nc).filter(|&k| mk[k]) {
        let (y, z) = (w.y(k / nc), w.z(k % nc));
        hop = [hop[0].min(y), hop[1].max(y), hop[2].min(z), hop[3].max(z)];
        dien_tich += 1;
    }
    let tg = tam.iter().enumerate().filter_map(|(i, t)| {
        let [a, b, d] = t.map(|j| dinh[j as usize].as_dvec3());
        let c = (a + b + d) / 3.0;
        if !(dau as f64 * c.x > 0.0) || !w.trong(c.y, c.z) { return None }
        let (r, cc) = ((w.ky0 - (c.y * 1e3).floor() as i64) as usize, ((c.z * 1e3).floor() as i64 - w.kz0) as usize);
        let k = r.min(nr - 1) * nc + cc.min(nc - 1);
        (dau as f64 * c.x - rf[k] > NGUONG).then_some(i as u32)
    }).collect();
    TaiMotBen { dau, dien_tich, hop, tg }
}
