//! Tìm độc lập của người kiểm: chiến lược tiến hoá (1+16) nhiều lần khởi động, có phạt ràng buộc tăng dần; hạt giống riêng.
//! Chỉ dùng `Tay::cham`/`the_gioi` để đánh giá hình học (đã kiểm chéo bằng đường ống thật ở `do_diem`); phép tìm, ràng buộc,
//! mục tiêu và các phép "bỏ ràng buộc" là của người kiểm.
use crate::ctx::doan_xuong;
use crate::tim::{Tay, P};
use crate::tim_kiem::guong;
use crate::thuoc::K_GH;
use xuong_kieu::kieu::*;

#[derive(Clone)]
pub struct Rb {
    pub gh: [(f64, f64); 9],
    pub cap: [bool; 5],
    /// Hở tối thiểu (mm) cho các cặp bật.
    pub le: f64,
    pub lung: bool,
}

impl Rb {
    pub fn goc() -> Rb {
        Rb { gh: std::array::from_fn(|i| K_GH[i / 3][i % 3]), cap: [true; 5], le: 0.0, lung: true }
    }
}

#[derive(Clone, Copy)]
pub enum Muc {
    /// Khoảng cách đầu cái → mặt lưng (mm).
    Xa,
    /// Góc cái–lòng bàn (độ).
    Goc,
    /// xa + 0,3·góc.
    Mix,
    /// Khe từ tâm đầu cái tới mặt đốt giữa trỏ/giữa (mm), không cần phía lưng ("tì cạnh").
    Ben,
}

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn n(&mut self) -> f64 {
        (-2.0 * self.u().max(1e-300).ln()).sqrt() * (std::f64::consts::TAU * self.u()).cos()
    }
}

/// (mục tiêu, vi phạm mm ≥ 0) của một tay.
fn mot_tay(t: &Tay, p: &P, rb: &Rb, muc: Muc) -> (f64, f64) {
    let w = t.the_gioi(p);
    let c = t.do_tu_the_gioi(&w);
    let mut v = 0f64;
    for j in 0..5 { if rb.cap[j] { v = v.max(rb.le - c.ho[j] * 1e3) } }
    if rb.lung && !c.lung { v = v.max(0.0) + 5.0 }
    let o = match muc {
        Muc::Xa => c.xa * 1e3,
        Muc::Goc => c.goc,
        Muc::Mix => c.xa * 1e3 + 0.3 * c.goc,
        Muc::Ben => {
            let tip = doan_xuong(&w[2], t.ca.nv.khung.xuong[t.cai[2]].dai).1;
            t.lung.iter().map(|l| (crate::ctx::kc_doan_diem(tip, l.a, l.e).0 - l.r - t.sets[0].1[t.cai[2]]) * 1e3).fold(f64::INFINITY, f64::min)
        }
    };
    (o, v.max(0.0))
}

/// Đánh giá đối xứng: p cho tay trái, gương(p) cho tay phải.
pub fn dg(ts: &[[Tay; 2]], p: &P, rb: &Rb, muc: Muc) -> (f64, f64) {
    let (mut o, mut v) = (0.0, 0f64);
    for (i, t) in ts.iter().enumerate() {
        let (a, b) = (mot_tay(&t[0], p, rb, muc), mot_tay(&t[1], &guong(p), rb, muc));
        if i == 0 { o = (a.0 + b.0) / 2.0 }
        v = v.max(a.1).max(b.1);
    }
    (o, v)
}

fn kep(p: &mut P, gh: &[(f64, f64); 9]) {
    for i in 0..9 { p[i] = p[i].clamp(gh[i].0, gh[i].1) }
}

/// Tốt nhất khả thi (mục tiêu, p) sau `ls` lần khởi động ngẫu nhiên × ES.
/// `ts` = các cặp (trái, phải) theo từng cấu hình; mục tiêu lấy ở cấu hình đầu, ràng buộc phải đạt ở MỌI cấu hình.
pub fn tim(ts: &[[Tay; 2]], rb: &Rb, muc: Muc, seed: u64, ls: usize) -> Option<(f64, P)> {
    let mut rng = Rng(seed | 1);
    let mut tot: Option<(f64, P)> = None;
    let rong: [f64; 9] = std::array::from_fn(|i| rb.gh[i].1 - rb.gh[i].0);
    for _ in 0..ls {
        let mut p: P = std::array::from_fn(|i| rb.gh[i].0 + rong[i] * rng.u());
        let mut sg = 0.25;
        for w in [10.0, 100.0, 2000.0, 1e5] {
            let f = |p: &P| { let (o, v) = dg(ts, p, rb, muc); (o + w * v, o, v) };
            let mut c = f(&p).0;
            for _ in 0..250 {
                let mut tot_it = (c, p);
                for _ in 0..16 {
                    let mut q = p;
                    for i in 0..9 { q[i] += sg * rong[i] * rng.n() * if rng.u() < 0.4 { 0.0 } else { 1.0 } }
                    kep(&mut q, &rb.gh);
                    let (cq, o, v) = f(&q);
                    if v <= 0.0 && tot.is_none_or(|t| o < t.0) { tot = Some((o, q)) }
                    if cq < tot_it.0 { tot_it = (cq, q) }
                }
                if tot_it.0 < c - 1e-9 { (c, p) = tot_it; sg = (sg * 1.15).min(0.4) } else { sg *= 0.9 }
                if sg < 1e-4 { break }
            }
            sg = (sg * 4.0).clamp(0.02, 0.15);
        }
    }
    // dò cục bộ tinh trên nghiệm khả thi (chỉ nhận bước khả thi)
    if let Some((mut c, mut p)) = tot {
        for b in [2.0, 1.0, 0.5, 0.25, 0.1, 0.05, 0.02] {
            loop {
                let mut moi = false;
                for i in 0..9 { for sgn in [-1.0, 1.0] {
                    let mut q = p;
                    q[i] += sgn * b;
                    kep(&mut q, &rb.gh);
                    let (o, v) = dg(ts, &q, rb, muc);
                    if v <= 0.0 && o < c - 1e-12 { (c, p, moi) = (o, q, true) }
                } }
                if !moi { break }
            }
        }
        tot = Some((c, p));
    }
    tot
}
