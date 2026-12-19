//! KHỚP RIÊNG VÙNG TAI (G-11): f = (đẩy đỉnh) ∘ E ∘ R ∘ M'. Mỗi bên tai (±x; +x = tai TRÁI nhân vật) có E riêng:
//! E(p) = p + w((d − r0)/D)·g(p.z)·(S(p) − p), r0 = 5 mm, D = 45 mm; w = 1 − smoothstep trên [0, 1]; d = khoảng cách
//! từ p tới lưới tai A (sau R); g = 1 khi z ≤ mat_z − 60 mm, 0 khi z ≥ mat_z − 30 mm, smoothstep ở giữa.
//! S (mô hình "v"): y, z afin từng trục đưa [p2, p98] của tai A sang của tai B; x tịnh tiến dau·(p98|x|_B − p98|x|_A).
//! Phân vị có trọng số diện tích (16 điểm đều mỗi tam giác, tất định). Tai tìm bằng `tim_tai` (cùng luật cho A, B);
//! diện tích < 300 mm² ở A hoặc B ⇒ bên đó E = đồng nhất. Ngoài tầm r0 + D và phía trán: không đổi một bit.
use crate::kieu::Vec3;
use crate::tim_tai::{tim_tai, TaiMotBen};
use crate::xuyen_tam::BangXuyenTam;
use std::time::Instant;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Bật / tắt khớp tai ở đường đặt tóc đầu mẫu (`can_dau_mau::dat_xuyen_tam`).
pub const KHOP_TAI: bool = true;
const R0: f32 = 0.005;
const D: f32 = 0.045;
pub const DIEN_TICH_MIN: usize = 300;

/// Số đo một lượt `ap` (m, ms). `s[k]` = (sy, sz) bên k (0 = +x, 1 = −x); bên không khớp ⇒ (1, 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoTai {
    pub so_dinh_doi: usize,
    pub doi_max: f32,
    pub doi_tv: f32,
    pub tai_trai_ok: bool,
    pub tai_phai_ok: bool,
    pub s: [(f32, f32); 2],
    pub ms: f32,
}

struct BenE {
    kc: KcLuoi,
    lo: Vec3,
    hi: Vec3,
    sc: Vec3,
    t: Vec3,
}

/// E của một cặp (đầu mẫu đã đặt, nhân vật). `tai[0]` = tai A, `tai[1]` = tai B; mỗi cái [+x, −x].
pub struct KhopTai {
    ben: [Option<BenE>; 2],
    mat_z: f32,
    pub tai: [[TaiMotBen; 2]; 2],
    pub s: [(f32, f32); 2],
    pub ms_dung: f64,
}

fn tron(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mẫu (điểm, trọng số) đều trên tam giác: tâm 16 tam giác con (chia mỗi cạnh 4).
fn mau(p: [Vec3; 3], out: &mut Vec<(Vec3, f32)>) {
    let w = (p[1] - p[0]).cross(p[2] - p[0]).length() / 32.0;
    let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
    for i in 0..4 {
        for j in 0..4 - i {
            let f = |a: f32, b: f32| p[0] + e1 * (a / 4.0) + e2 * (b / 4.0);
            out.push((f(i as f32 + 1.0 / 3.0, j as f32 + 1.0 / 3.0), w));
            if i + j < 3 { out.push((f(i as f32 + 2.0 / 3.0, j as f32 + 2.0 / 3.0), w)) }
        }
    }
}

/// Phân vị có trọng số (q ∈ [0, 1]) của `v` = (giá trị, trọng số).
fn phan_vi(v: &mut [(f32, f32)], q: f32) -> f32 {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tong: f32 = v.iter().map(|a| a.1).sum();
    let mut cong = 0.0;
    for a in v.iter() {
        cong += a.1;
        if cong >= q * tong { return a.0 }
    }
    v.last().map_or(0.0, |a| a.0)
}

/// [p2, p98] theo hàm chọn trục `f`.
fn khoang(m: &[(Vec3, f32)], f: impl Fn(Vec3) -> f32) -> (f32, f32) {
    let mut v: Vec<(f32, f32)> = m.iter().map(|(p, w)| (f(*p), *w)).collect();
    (phan_vi(&mut v, 0.02), phan_vi(&mut v, 0.98))
}

/// Dựng E một bên từ tai A (đỉnh đã qua R) và tai B. None nếu tai thiếu.
fn dung_ben(a: (&[Vec3], &[[u32; 3]], &TaiMotBen), b: (&[Vec3], &[[u32; 3]], &TaiMotBen), r: Option<&BangXuyenTam>) -> Option<(BenE, (f32, f32))> {
    if a.2.dien_tich < DIEN_TICH_MIN || b.2.dien_tich < DIEN_TICH_MIN || a.2.tg.is_empty() || b.2.tg.is_empty() { return None }
    let dau = a.2.dau;
    // đỉnh tai A (gọn) qua R
    let mut chi: Vec<u32> = a.2.tg.iter().flat_map(|&t| a.1[t as usize]).collect();
    chi.sort_unstable();
    chi.dedup();
    let mut dinh: Vec<Vec3> = chi.iter().map(|&i| a.0[i as usize]).collect();
    if let Some(r) = r {
        r.ap(&mut dinh);
    }
    let tam: Vec<[u32; 3]> = a.2.tg.iter().map(|&t| a.1[t as usize].map(|i| chi.binary_search(&i).unwrap() as u32)).collect();
    let (mut ma, mut mb) = (Vec::new(), Vec::new());
    tam.iter().for_each(|t| mau(t.map(|i| dinh[i as usize]), &mut ma));
    b.2.tg.iter().for_each(|&t| mau(b.1[t as usize].map(|i| b.0[i as usize]), &mut mb));
    let (ya, yb) = (khoang(&ma, |p| p.y), khoang(&mb, |p| p.y));
    let (za, zb) = (khoang(&ma, |p| p.z), khoang(&mb, |p| p.z));
    let (xa, xb) = (khoang(&ma, |p| p.x.abs()).1, khoang(&mb, |p| p.x.abs()).1);
    let (sy, sz) = ((yb.1 - yb.0) / (ya.1 - ya.0), (zb.1 - zb.0) / (za.1 - za.0));
    if !(sy.is_finite() && sz.is_finite() && sy > 0.0 && sz > 0.0) { return None }
    let t = Vec3::new(dau * (xb - xa), yb.0 - sy * ya.0, zb.0 - sz * za.0);
    let le = Vec3::splat(R0 + D);
    let lo = dinh.iter().fold(Vec3::INFINITY, |m, p| m.min(*p)) - le;
    let hi = dinh.iter().fold(Vec3::NEG_INFINITY, |m, p| m.max(*p)) + le;
    Some((BenE { kc: KcLuoi::moi(&dinh, &tam), lo, hi, sc: Vec3::new(1.0, sy, sz), t }, (sy, sz)))
}

/// Dựng E: `da_a` = đầu mẫu sau M' (ma trận + Δy), `da_b` = da nhân vật, `o` = tâm xuyên tâm, `mat_z` = z mắt nhân vật,
/// `r` = bảng xuyên tâm của cùng cặp (đỉnh tai A đi qua R trước khi fit S và đo d, vì E đứng sau R; None = R đồng nhất).
pub fn dung_khop_tai(da_a: (&[Vec3], &[[u32; 3]]), da_b: (&[Vec3], &[[u32; 3]]), o: Vec3, mat_z: f32, r: Option<&BangXuyenTam>) -> KhopTai {
    let t0 = Instant::now();
    let tai: [[TaiMotBen; 2]; 2] = std::thread::scope(|s| {
        let h = [da_a, da_b].map(|d| [1.0f32, -1.0].map(|dau| s.spawn(move || tim_tai(d.0, d.1, o, dau))));
        h.map(|x| x.map(|j| j.join().expect("luồng tìm tai")))
    });
    let mut ss = [(1.0, 1.0); 2];
    let ben = [0, 1].map(|k| {
        let e = dung_ben((da_a.0, da_a.1, &tai[0][k]), (da_b.0, da_b.1, &tai[1][k]), r);
        e.map(|(e, s)| { ss[k] = s; e })
    });
    KhopTai { ben, mat_z, tai, s: ss, ms_dung: t0.elapsed().as_secs_f64() * 1e3 }
}

impl KhopTai {
    /// Bên k có E (tai tìm được ở cả A lẫn B).
    pub fn co(&self, k: usize) -> bool {
        self.ben[k].is_some()
    }

    /// Độ dời E(p) − p (0 nếu ngoài vùng).
    pub fn doi(&self, p: Vec3) -> Vec3 {
        let k = if p.x > 0.0 { 0 } else if p.x < 0.0 { 1 } else { return Vec3::ZERO };
        let Some(e) = &self.ben[k] else { return Vec3::ZERO };
        let g = 1.0 - tron((p.z - (self.mat_z - 0.060)) / 0.030);
        if !(g > 0.0) || p.cmplt(e.lo).any() || p.cmpgt(e.hi).any() { return Vec3::ZERO }
        let d = p.distance(e.kc.diem_gan(p).0);
        let w = 1.0 - tron((d - R0) / D);
        if !(w * g > 0.0) { return Vec3::ZERO }
        (e.sc * p + e.t - p) * (w * g)
    }

    /// Áp E lên mọi đỉnh (tất định, theo thứ tự). Độ dời 0 hoặc không hữu hạn ⇒ không cộng.
    pub fn ap(&self, dinh: &mut [Vec3]) -> DoTai {
        let t0 = Instant::now();
        let mut doi = Vec::new();
        for p in dinh.iter_mut() {
            let u = self.doi(*p);
            if u == Vec3::ZERO || !u.is_finite() { continue }
            *p += u;
            doi.push(u.length());
        }
        doi.sort_by(f32::total_cmp);
        DoTai {
            so_dinh_doi: doi.len(),
            doi_max: doi.last().copied().unwrap_or(0.0),
            doi_tv: doi.get(doi.len() / 2).copied().unwrap_or(0.0),
            tai_trai_ok: self.co(0),
            tai_phai_ok: self.co(1),
            s: self.s,
            ms: (t0.elapsed().as_secs_f64() * 1e3) as f32,
        }
    }
}
