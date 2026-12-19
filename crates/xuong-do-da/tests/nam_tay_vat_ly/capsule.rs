//! Capsule xương ngón (cùng cách dựng với `nam_tay_cd/xuong.rs`): đoạn = đầu→đuôi xương, bán kính = `ca.bk`.
//! Hở = khoảng cách giữa hai trục − (r1 + r2); ÂM = hai capsule xuyên nhau. Đơn vị mét.
use crate::ctx::{doan_xuong, Ca};
use xuong_kieu::kieu::*;

/// 8 cặp chuỗi đo (a, b): cái–trỏ/giữa/nhẫn/út, cái–lòng bàn (chuỗi 0), trỏ–giữa, giữa–nhẫn, nhẫn–út.
pub const CAP: [(usize, usize); 8] = [(1, 2), (1, 3), (1, 4), (1, 5), (1, 0), (2, 3), (3, 4), (4, 5)];
pub const TEN_CAP: [&str; 8] = ["cai_tro", "cai_giua", "cai_nhan", "cai_ut", "cai_longban", "tro_giua", "giua_nhan", "nhan_ut"];

/// Một đoạn capsule: (chuỗi, thứ tự trong chuỗi, đầu, cuối, bán kính). Chuỗi 0 = đoạn lòng bàn (bàn → đầu gốc ngón).
#[derive(Clone, Copy)]
pub struct Doan {
    pub ch: usize,
    pub i: usize,
    pub a: DVec3,
    pub e: DVec3,
    pub r: f64,
}

pub fn kc_doan(p1: DVec3, q1: DVec3, p2: DVec3, q2: DVec3) -> f64 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let c = d1.dot(r);
    let b = d1.dot(d2);
    let den = a * e - b * b;
    let mut s = if den > 1e-14 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e.max(1e-30);
    if t < 0.0 {
        t = 0.0;
        s = (-c / a.max(1e-30)).clamp(0.0, 1.0)
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) / a.max(1e-30)).clamp(0.0, 1.0)
    }
    (p1 + d1 * s).distance(p2 + d2 * t)
}

/// Mọi đoạn của tay `s` theo ma trận thế giới `tg`.
pub fn doan(ca: &Ca, tg: &[Mat4], s: usize) -> Vec<Doan> {
    doan_bk(ca, tg, s, &ca.bk)
}

/// Như `doan` nhưng bán kính lấy từ `bk` (theo chỉ số xương).
pub fn doan_bk(ca: &Ca, tg: &[Mat4], s: usize, bk: &[f64]) -> Vec<Doan> {
    let k = &ca.nv.khung;
    let mut v = Vec::new();
    for ch in 1..6 {
        for (i, &b) in ca.dai[s][ch].iter().enumerate() {
            let (a, e) = doan_xuong(&tg[b], k.xuong[b].dai);
            v.push(Doan { ch, i, a, e, r: bk[b] });
        }
    }
    let h = tg[ca.dai[s][0][0]].w_axis.truncate().as_dvec3();
    for ch in 2..6 {
        let b = ca.dai[s][ch][0];
        v.push(Doan { ch: 0, i: ch, a: h, e: tg[b].w_axis.truncate().as_dvec3(), r: bk[b] });
    }
    v
}

/// Hở nhỏ nhất giữa mọi đoạn của chuỗi `a` (từ `xs`) và chuỗi `b` (từ `ys`); cái–lòng bàn bỏ xương cái #0 (như cổng chẩn đoán).
pub fn min_ho(xs: &[Doan], ys: &[Doan], a: usize, b: usize) -> f64 {
    let mut m = f64::INFINITY;
    for x in xs.iter().filter(|x| x.ch == a) {
        for y in ys.iter().filter(|y| y.ch == b && !(a == 1 && b == 0 && x.i == 0)) {
            m = m.min(kc_doan(x.a, x.e, y.a, y.e) - x.r - y.r);
        }
    }
    m
}

/// Hở 8 cặp (m) của tay `s` ở dáng `tg`.
pub fn ho_cap(ca: &Ca, tg: &[Mat4], s: usize) -> [f64; 8] {
    ho_cap_bk(ca, tg, s, &ca.bk)
}

/// Như `ho_cap` với bán kính `bk`.
pub fn ho_cap_bk(ca: &Ca, tg: &[Mat4], s: usize, bk: &[f64]) -> [f64; 8] {
    let d = doan_bk(ca, tg, s, bk);
    CAP.map(|(a, b)| min_ho(&d, &d, a, b))
}
