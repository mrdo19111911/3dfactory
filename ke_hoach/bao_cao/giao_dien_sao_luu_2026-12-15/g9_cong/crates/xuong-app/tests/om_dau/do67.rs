//! Bước 3: đo TRƯỚC (như app: ma trận → `day_va_do` 1 mm) và SAU (ma trận → `nan_theo_dau` → `day_va_do` 1 mm) trên mọi kiểu
//! danh mục có đầu mẫu, cùng phép đo da hở của `thung_toc.rs`. Một dòng TSV / kiểu.
use std::time::Instant;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::do_can::{day_va_do, DoCan};
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_va_cham::kieu::TruongKc;

use super::chung::{bien, lech, Chung};
use super::nan::{nan_theo_dau, ThamSoNan};
use crate::thung::{do_da_ho, Toc};

fn pct(a: usize, b: usize) -> f32 {
    100.0 * a as f32 / b.max(1) as f32
}

/// (số tam giác lật, số xoay > 45°, |l'/l − 1| % p50, p99, số lật mà đường cao nhỏ nhất ở `g` ≥ 0,5 mm) so với lưới `g` (ngay sau ma trận).
pub fn bien_dang(g: &[Vec3], p: &[Vec3], tam: &[[u32; 3]]) -> (usize, usize, f32, f32, usize) {
    let (mut lat, mut xoay, mut e, mut that) = (0, 0, Vec::with_capacity(tam.len() * 3), 0);
    for t in tam {
        let [a, b, c] = t.map(|i| g[i as usize]);
        let [a2, b2, c2] = t.map(|i| p[i as usize]);
        let (n0, n1) = ((b - a).cross(c - a).normalize_or_zero(), (b2 - a2).cross(c2 - a2).normalize_or_zero());
        if n0 != Vec3::ZERO && n1 != Vec3::ZERO {
            lat += usize::from(n0.dot(n1) < 0.0);
            let dien_tich2 = (b - a).cross(c - a).length();
            let canh = (b - a).length().max((c - b).length()).max((a - c).length());
            that += usize::from(n0.dot(n1) < 0.0 && dien_tich2 / canh >= 0.0005);
            xoay += usize::from(n0.dot(n1) < std::f32::consts::FRAC_1_SQRT_2);
        }
        for k in 0..3 {
            let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = g[i].distance(g[j]);
            if l0 > 1e-6 { e.push((p[i].distance(p[j]) / l0 - 1.0).abs() * 100.0) }
        }
    }
    e.sort_by(f32::total_cmp);
    let q = |f: f32| e.get(((e.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(0.0);
    (lat, xoay, q(0.5), q(0.99), that)
}

fn trung_vi(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f32::NAN)
}

fn ho(c: &Chung, dt: &[[u32; 3]], p: Vec<Vec3>, uv: Vec<xuong_kieu::kieu::Vec2>, tam: Vec<[u32; 3]>, a: Option<&xuong_kieu::kieu::AnhRgba8>) -> [f32; 5] {
    let k = do_da_ho(&c.nv.dinh, dt, c.y_dinh, &Toc::moi(p, uv, tam, c.y_dinh - 0.1), a, 1);
    let v = [pct(k.ho[0], k.n[0]), pct(k.ho[1], k.n[1]), pct(k.cam[0], k.n[0]), pct(k.cam[1], k.n[1])];
    [v[0].max(v[1]).max(v[2]).max(v[3]), v[0], v[1], v[2], v[3]]
}

fn f(v: &[f32]) -> String {
    v.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join("\t")
}

pub const COT: &str = "id\tn_dinh\tms_nan\tnan_so\tnan_tv_mm\tnan_max_mm\tnan_kep\tT_xau%\tT_dinh%\tT_tren%\tT_camd%\tT_camt%\tS_xau%\tS_dinh%\tS_tren%\tS_camd%\tS_camt%\tT_day\tT_daymax_mm\tS_day\tS_daymax_mm\tT_lat\tS_lat\tT_xoay45\tS_xoay45\tT_e50%\tT_e99%\tS_e50%\tS_e99%\tph_n\tph_dm_mm\tph_T_mm\tph_S_mm\tchim_da%\tchim_dm2mm%\tapp_trung\tms_day_T\tms_day_S\tT_day_lech\tS_day_lech\tT_lat_that\tS_lat_that\tN_lat\tN_lat_that";

pub fn chay(c: &Chung, ts: &ThamSoNan) -> String {
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    let dt: Vec<[u32; 3]> = c.nv.tam.iter().copied().filter(|t| t.iter().all(|&i| c.nv.dinh[i as usize].y > c.y_dinh - 0.08)).collect();
    let loc = bien("OM_KIEU");
    let (tl, ms_tl) = lech(c, ts);
    println!("trường lệch {ms_tl:.1} ms");
    let mut ra = format!("{COT}\n");
    for t in c.b.toc.iter().filter(|t| t.dau_mau.is_some() && loc.as_ref().is_none_or(|b| b.split(',').any(|x| t.id.contains(x)))) {
        let app = k.dung(&t.id, &c.nv).expect("dựng").remove(0).vi_tri;
        let anh = k.anh(&t.id);
        let a = anh.as_ref().map(|a| &a.anh);
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = ap_ma_tran(&raw.luoi, c.m);
        let mut p0 = g.dinh.clone();
        let t0 = Instant::now();
        let d0: DoCan = day_va_do(&mut p0, &c.kc, 1e-3);
        let ms_d0 = t0.elapsed().as_secs_f64() * 1e3;
        let mut p1 = g.dinh.clone();
        let t1 = Instant::now();
        let dn = nan_theo_dau(&mut p1, &tl, &c.kc, ts);
        let ms_nan = t1.elapsed().as_secs_f64() * 1e3;
        let p1n = p1.clone();
        let t2 = Instant::now();
        let d1 = day_va_do(&mut p1, &c.kc, 1e-3);
        let ms_d1 = t2.elapsed().as_secs_f64() * 1e3;
        let h0 = ho(c, &dt, p0.clone(), raw.uv.clone(), g.tam.clone(), a);
        let h1 = ho(c, &dt, p1.clone(), raw.uv.clone(), g.tam.clone(), a);
        let b0 = bien_dang(&g.dinh, &p0, &g.tam);
        let b1 = bien_dang(&g.dinh, &p1, &g.tam);
        // độ phồng: đỉnh vùng đỉnh đầu (≤ 80 mm dưới đỉnh) mà tác giả vẽ cách da đầu mẫu −5…gan mm
        let (mut pm, mut pt, mut ps, mut chim2, mut lech) = (Vec::new(), Vec::new(), Vec::new(), 0, [0usize; 2]);
        for (i, q) in g.dinh.iter().enumerate() {
            let dm = c.kc_m.kc(*q).0;
            chim2 += usize::from(dm < -0.002);
            if dm >= 0.001 {
                lech[0] += usize::from(p0[i] != *q);
                lech[1] += usize::from(p1[i] != p1n[i]);
            }
            if q.y >= c.y_dinh - 0.08 && (-0.005..=ts.gan).contains(&dm) {
                pm.push(dm);
                pt.push(c.kc.kc(p0[i]).0);
                ps.push(c.kc.kc(p1[i]).0);
            }
        }
        let mut dong = format!("{}\t{}\t{ms_nan:.1}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t", t.id, g.dinh.len(), dn.so_dinh, dn.trung_vi * 1e3, dn.lon_nhat * 1e3, dn.so_kep, f(&h0), f(&h1));
        dong += &format!("{}\t{:.1}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\t{}\t", d0.so_day, d0.doi_max * 1e3, d1.so_day, d1.doi_max * 1e3, b0.0, b1.0, b0.1, b1.1, f(&[b0.2, b0.3, b1.2, b1.3]), pm.len());
        dong += &f(&[trung_vi(pm) * 1e3, trung_vi(pt) * 1e3, trung_vi(ps) * 1e3, (1.0 - d0.ngoai_truoc as f32) * 100.0, pct(chim2, g.dinh.len())]);
        let bn = bien_dang(&g.dinh, &p1n, &g.tam);
        if bien("OM_CHAN").is_some_and(|b| t.id.contains(&b)) { chan(c, &tl, &g.dinh, &p1n, &g.tam) }
        dong += &format!("\t{}\t{ms_d0:.1}\t{ms_d1:.1}\t{}\t{}\t{}\t{}\t{}\t{}", u8::from(app == p0), lech[0], lech[1], b0.4, b1.4, bn.0, bn.4);
        println!("{dong}");
        ra += &(dong + "\n");
    }
    ra
}

/// Chẩn đoán (`OM_CHAN=id`): 12 tam giác lật thật đầu tiên sau bước nắn: mỗi đỉnh (y mm, d_d mm, s mm, dời mm, chỗ da q mm).
fn chan(c: &Chung, tl: &super::nan::TruongLech, g: &[Vec3], p: &[Vec3], tam: &[[u32; 3]]) {
    let mut n = 0;
    for t in tam {
        let [a, b, d] = t.map(|i| g[i as usize]);
        let [a2, b2, d2] = t.map(|i| p[i as usize]);
        let canh = (b - a).length().max((d - b).length()).max((a - d).length());
        if (b - a).cross(d - a).dot((b2 - a2).cross(d2 - a2)) >= 0.0 || (b - a).cross(d - a).length() / canh < 0.0005 { continue }
        let s: Vec<String> = t.iter().map(|&i| {
            let q = g[i as usize];
            let (dd, nd) = c.kc.kc(q);
            let qd = q - nd * dd;
            let (sb, cc) = tl.tai(qd);
            format!("y{:.0} dd{:.1} s{:.1} s̄{:.1} c{:.2} dời{:.1} q({:.0},{:.0},{:.0})", (q.y - c.y_dinh) * 1e3, dd * 1e3, c.kc_m.kc(qd).0 * 1e3, sb * 1e3, cc, (p[i as usize] - q).length() * 1e3, qd.x * 1e3, (qd.y - c.y_dinh) * 1e3, qd.z * 1e3)
        }).collect();
        println!("  LẬT cạnh {:.1} mm cao {:.2} mm | {}", canh * 1e3, (b - a).cross(d - a).length() / canh * 1e3, s.join(" | "));
        n += 1;
        if n >= 12 { break }
    }
}
