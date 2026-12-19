//! Câu 3: lưới nghỉ của các tam giác lật (diện tích, góc nhỏ nhất, nhị diện với lân cận, độ dày da theo tia ±pháp tuyến).
use super::ctx::{trung_vi_v, Ca};
use std::collections::HashMap;
use xuong_kieu::kieu::*;

pub type Canh = HashMap<(u32, u32), Vec<u32>>;

pub fn lap_canh(tam: &[[u32; 3]]) -> Canh {
    let mut m: Canh = HashMap::new();
    for (i, t) in tam.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            m.entry((a.min(b), a.max(b))).or_default().push(i as u32);
        }
    }
    m
}

pub struct Tk { pub dt_mm2: f64, pub goc_min: f64, pub nhi_max: f64, pub n_gt90: usize, pub day_trong: f64, pub day_ngoai: f64 }

fn p(ca: &Ca, v: u32) -> DVec3 { ca.nv.dinh[v as usize].as_dvec3() }

fn phap(ca: &Ca, t: u32) -> DVec3 {
    let [a, b, c] = ca.nv.tam[t as usize].map(|v| p(ca, v));
    (b - a).cross(c - a)
}

fn tia(ca: &Ca, o: DVec3, d: DVec3, ten: &[u32], bo: u32) -> f64 {
    let kk = ca.nv.tam[bo as usize];
    let mut best = f64::INFINITY;
    for &t in ten.iter().filter(|&&t| t != bo) {
        let tr = ca.nv.tam[t as usize];
        if tr.iter().any(|v| kk.contains(v)) { continue }
        let [a, b, c] = tr.map(|v| p(ca, v));
        let (e1, e2) = (b - a, c - a);
        let h = d.cross(e2);
        let det = e1.dot(h);
        if det.abs() < 1e-18 { continue }
        let s = o - a;
        let u = s.dot(h) / det;
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        let tt = e2.dot(q) / det;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && tt > 1e-6 && tt < best { best = tt }
    }
    best
}

pub fn do_tam(ca: &Ca, canh: &Canh, i: u32, ten: &[u32]) -> Tk {
    let t = ca.nv.tam[i as usize];
    let [a, b, c] = t.map(|v| p(ca, v));
    let n = phap(ca, i);
    let goc = |x: DVec3, y: DVec3, z: DVec3| (y - x).normalize().dot((z - x).normalize()).clamp(-1.0, 1.0).acos().to_degrees();
    let gm = goc(a, b, c).min(goc(b, c, a)).min(goc(c, a, b));
    let (mut nm, mut n90) = (0f64, 0);
    for k in 0..3 {
        let (u, w) = (t[k], t[(k + 1) % 3]);
        for &o in canh[&(u.min(w), u.max(w))].iter().filter(|&&o| o != i) {
            let g = n.normalize().dot(phap(ca, o).normalize()).clamp(-1.0, 1.0).acos().to_degrees();
            nm = nm.max(g);
            n90 += (g > 90.0) as usize;
        }
    }
    let (cc, nn) = ((a + b + c) / 3.0, n.normalize());
    Tk { dt_mm2: n.length() * 0.5 * 1e6, goc_min: gm, nhi_max: nm, n_gt90: n90,
         day_trong: tia(ca, cc, -nn, ten, i) * 1000.0, day_ngoai: tia(ca, cc, nn, ten, i) * 1000.0 }
}

pub fn tom_tat(ten: &str, v: &[Tk]) {
    let m = |f: &dyn Fn(&Tk) -> f64| trung_vi_v(v.iter().map(f).filter(|x| x.is_finite()).collect());
    println!("    {ten:<8} n={:<4} dt trung vị {:>7.2} mm² (nhỏ nhất {:>6.3}) · góc nhỏ nhất trung vị {:>5.1}° (min {:>4.1}) · nhị diện max trung vị {:>5.1}° · \
              #nhị diện>90°: {} · dày trong (−n) trung vị {:>5.2} mm · dày ngoài (+n) {:>5.2} mm",
             v.len(), m(&|k| k.dt_mm2), v.iter().map(|k| k.dt_mm2).fold(f64::INFINITY, f64::min), m(&|k| k.goc_min),
             v.iter().map(|k| k.goc_min).fold(f64::INFINITY, f64::min), m(&|k| k.nhi_max),
             v.iter().filter(|k| k.n_gt90 > 0).count(), m(&|k| k.day_trong), m(&|k| k.day_ngoai));
}
