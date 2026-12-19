//! Thước độc lập của người kiểm vòng 3: góc theo định nghĩa `gioi_han.rs` (bản chép của người kiểm), bán kính phân vị, hình
//! dạng ngón cái, cặp da xuyên, gương, danh sách 4 cấu hình. Chép từ `kiem_nam_tay.rs` (không sửa file đó).
use crate::ctx::{self, doan_xuong, kc_doan_diem, Ca};
use xuong_kieu::kieu::*;
use xuong_phu::ngon::CauHinhNgon;

pub fn bk_phan_vi(ca: &Ca, p: f64) -> Vec<f64> {
    let (nv, k) = (&ca.nv, &ca.nv.khung);
    let da = nv.da.as_ref().unwrap();
    let mut ds: Vec<Vec<f64>> = vec![Vec::new(); k.so_xuong()];
    for v in 0..nv.dinh.len() {
        let mut m: Vec<(usize, f32)> = Vec::new();
        let (xs, ws) = da.hang(v);
        for (&b, &w) in xs.iter().zip(ws) {
            if let Some(c) = ca.chinh[b as usize].filter(|&c| ca.ben[c] < 2 && (1..6).contains(&ca.chuoi[c])) {
                match m.iter_mut().find(|e| e.0 == c) { Some(e) => e.1 += w, None => m.push((c, w)) }
            }
        }
        if let Some(&(c, _)) = m.iter().find(|e| e.1 >= 0.6) {
            let (a, b) = doan_xuong(&k.xuong[c].nghi, k.xuong[c].dai);
            let (d, t) = kc_doan_diem(nv.dinh[v].as_dvec3(), a, b);
            if t > 0.02 && t < 0.98 { ds[c].push(d) }
        }
    }
    ds.iter_mut().map(|d| { d.sort_by(|a, b| a.total_cmp(b)); if d.is_empty() { f64::NAN } else { d[((d.len() - 1) as f64 * p) as usize] } }).collect()
}

fn k_truc(ca: &Ca, b: usize) -> (DMat3, DVec3, DVec3, DVec3) {
    let n = ca.nv.khung.xuong[b].nghi.as_dmat4();
    let y = n.y_axis.truncate().normalize();
    let z0 = n.z_axis.truncate();
    let z = (z0 - z0.dot(y) * y).normalize();
    let r0 = DMat3::from_cols(y.cross(z), y, z);
    let bs = if ca.ben[b] == 1 { -1.0 } else { 1.0 };
    let lb = y.cross(DVec3::Z).normalize() * bs;
    let f = (lb - 0.6 * DVec3::Z).normalize();
    let mut g = y.cross(f);
    if g.length() < 0.3 { let g2 = y.cross(lb); if g2.length() > g.length() { g = g2 } }
    let g = g.normalize();
    let a = y.cross(g);
    (r0, y, g, if g.dot(DVec3::Y) >= 0.0 { a } else { -a })
}

/// Góc (xoắn, gập, dạng) độ theo bảng của xương `b` với độ lệch cục bộ `q`.
pub fn k_goc(ca: &Ca, b: usize, q: Quat) -> [f64; 3] {
    let (r0, y, g, a) = k_truc(ca, b);
    let v = r0 * DVec3::new(q.x as f64, q.y as f64, q.z as f64);
    let mut w = DQuat::from_xyzw(v.x, v.y, v.z, q.w as f64).normalize();
    if w.w < 0.0 { w = -w }
    let p = DVec3::new(w.x, w.y, w.z).dot(y);
    let nn = w.w.hypot(p);
    let tw = DQuat::from_xyzw(y.x * p / nn, y.y * p / nn, y.z * p / nn, w.w / nn);
    let sw = w * tw.conjugate();
    let sw = if sw.w < 0.0 { -sw } else { sw };
    let vv = DVec3::new(sw.x, sw.y, sw.z);
    let vr = if vv.length() < 1e-300 { DVec3::ZERO } else { vv * (2.0 * vv.length().atan2(sw.w) / vv.length()) };
    [(2.0 * p.atan2(w.w)).to_degrees(), vr.dot(g).to_degrees(), vr.dot(a).to_degrees()]
}

pub const K_GH: [[(f64, f64); 3]; 3] = [
    [(-30.0, 30.0), (-20.0, 50.0), (-40.0, 40.0)], [(-15.0, 15.0), (-10.0, 60.0), (-15.0, 15.0)], [(-10.0, 10.0), (-20.0, 80.0), (-10.0, 10.0)]];

/// (góc cái–mặt lòng bàn °, đầu cái→tâm bàn mm, đầu cái→mặt đốt giữa trỏ/giữa mm, đầu cái→da ngón khác mm, đầu ngón dài→tâm bàn mm, phía lưng).
pub fn hinh_cai(ca: &Ca, d: &ctx::Dang, s: usize) -> [f64; 6] {
    let k = &ca.nv.khung;
    let tg = &d.tg;
    let h = |b: usize| tg[b].w_axis.truncate().as_dvec3();
    let mut tam = h(ca.dai[s][0][0]);
    for ch in 2..6 { tam += h(ca.dai[s][ch][0]) }
    tam /= 5.0;
    let nm = (h(ca.dai[s][2][0]) - h(ca.dai[s][0][0])).cross(h(ca.dai[s][5][0]) - h(ca.dai[s][0][0])).normalize();
    let c = &ca.dai[s][1];
    let (a2, tip) = doan_xuong(&tg[c[2]], k.xuong[c[2]].dai);
    let goc = (tip - a2).normalize().dot(nm).abs().asin().to_degrees();
    let (mut mat, mut lung) = (f64::INFINITY, false);
    for ch in [2usize, 3] {
        let b = ca.dai[s][ch][1];
        let (a, e) = doan_xuong(&tg[b], k.xuong[b].dai);
        let (dd, t) = kc_doan_diem(tip, a, e);
        mat = mat.min((dd - ca.bk[b]) * 1e3);
        lung |= tip.distance(tam) > (a + (e - a) * t).distance(tam);
    }
    let da_ngon = (0..ca.nv.dinh.len()).filter(|&v| ca.cw[s][v][1] < 0.5 && ca.cw[s][v][..6].iter().sum::<f32>() >= 0.5)
        .map(|v| tip.distance(d.dinh[v].as_dvec3())).fold(f64::INFINITY, f64::min) * 1e3;
    let mut dau = 0.0;
    for ch in 2..6 { let b = *ca.dai[s][ch].last().unwrap(); dau += doan_xuong(&tg[b], k.xuong[b].dai).1.distance(tam) / 4.0 }
    [goc, tip.distance(tam) * 1e3, mat, da_ngon, dau * 1e3, lung as u8 as f64]
}

/// Số cặp tam giác (da cái, da ngón khác) tự xuyên.
pub fn xuyen_cai(ca: &Ca, d: &ctx::Dang, s: usize) -> usize {
    let sub: Vec<[u32; 3]> = ca.tam_tay[s].iter().map(|&t| ca.nv.tam[t as usize]).collect();
    let dinh: Vec<DVec3> = d.dinh.iter().map(|p| p.as_dvec3()).collect();
    let cai = |t: &[u32; 3]| t.iter().all(|&v| ca.cw[s][v as usize][1] >= 0.5);
    xuong_do_da::xuyen::cap_tu_xuyen_f64(&dinh, &sub).into_iter().filter(|&(i, j)| cai(&sub[i as usize]) != cai(&sub[j as usize])).count()
}

/// Sai lệch gương lớn nhất (mm) của 3 xương cái trái so với phải.
pub fn lech_guong(ca: &Ca, d: &ctx::Dang) -> f64 {
    let k = &ca.nv.khung;
    (0..3).map(|i| {
        let (l, r) = (ca.dai[0][1][i], ca.dai[1][1][i]);
        let (a1, e1) = doan_xuong(&d.tg[l], k.xuong[l].dai);
        let (a2, e2) = doan_xuong(&d.tg[r], k.xuong[r].dai);
        let mi = |p: DVec3| DVec3::new(-p.x, p.y, p.z);
        a1.distance(mi(a2)).max(e1.distance(mi(e2)))
    }).fold(0.0, f64::max) * 1e3
}

pub fn cac_cau_hinh() -> Vec<(&'static str, NhanVat, CauHinhNgon)> {
    let goc = crate::chung_cong::antonia();
    let p14 = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let p16 = xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap();
    vec![("mac_dinh", p14.clone(), CauHinhNgon::default()), ("goc_gon", p14.clone(), CauHinhNgon::GOC_GON), ("goc_ke", p14, CauHinhNgon::GOC_KE),
         ("p16_goc_gon", p16, CauHinhNgon::GOC_GON)]
}
