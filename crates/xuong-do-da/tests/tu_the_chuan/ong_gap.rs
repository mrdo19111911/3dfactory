//! Việc B của DA-3.13: đếm lại lật/xuyên của `gia::ong_gap_90` (Möller–Trumbore tự viết, f64).

use xuong_do_da::gia;
use xuong_kieu::kieu::*;

/// Đoạn p→q cắt phần trong tam giác t (Möller–Trumbore, f64).
fn cat(p: Vec3, q: Vec3, t: [Vec3; 3]) -> bool {
    // như module thật (xuyen::doan_cat_tam_f64): nới f64 TRƯỚC khi trừ, nhân f = 1/det (không chia từng số)
    let (p, q, t) = (p.as_dvec3(), q.as_dvec3(), t.map(|x| x.as_dvec3()));
    let (d, e1, e2) = (q - p, t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-18 {
        return false;
    }
    let (f, s) = (1.0 / det, p - t[0]);
    let (u, qq) = (f * s.dot(h), s.cross(e1));
    let (v, tt, e) = (f * d.dot(qq), f * e2.dot(qq), 1e-9);
    u > e && v > e && u + v < 1.0 - e && tt > e && tt < 1.0 - e
}

fn dem_xuyen(d: &[Vec3], tam: &[[u32; 3]]) -> usize {
    let tg = |k: usize| tam[k].map(|i| d[i as usize]);
    let mut n = 0;
    for i in 0..tam.len() {
        for j in i + 1..tam.len() {
            if tam[i].iter().any(|a| tam[j].contains(a)) {
                continue;
            }
            let (a, b) = (tg(i), tg(j));
            n += ((0..3).any(|k| cat(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| cat(b[k], b[(k + 1) % 3], a))) as usize;
        }
    }
    n
}

#[test]
fn f_gia_ong_gap_90_dem_lai() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let n = |d: &[Vec3], t: &[u32; 3]| (d[t[1] as usize] - d[t[0] as usize]).cross(d[t[2] as usize] - d[t[0] as usize]);
    let lat = o.tam.iter().filter(|t| n(&o.nghi, t).dot(n(&o.gap, t)) < 0.0).count();
    let (x0, x1) = (dem_xuyen(&o.nghi, &o.tam), dem_xuyen(&o.gap, &o.tam));
    println!("ong_gap_90: lật {lat}, xuyên nghỉ {x0}, xuyên gập {x1}");
    assert_eq!((lat, x0, x1), (gia::ONG_GAP_90_LAT, gia::ONG_GAP_90_XUYEN_NGHI, gia::ONG_GAP_90_XUYEN));
}
