//! D2–D4: mọi kiểu danh mục có đầu mẫu, mỗi biến thể (T hiện nay | S G-8 | chồng theo mắt | chồng + chiếu xuyên tâm) một TSV.
//! Cột lộ da / lật / phồng tính bằng đúng hàm của `do67.rs` (`bien_dang`, `do_da_ho`); thêm: đẩy loại a / b / c, Lip(u), chân tóc.
use std::collections::HashMap;
use std::time::Instant;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu_ghep::KhoToc;
use xuong_kieu::kieu::Vec3;
use xuong_toc::do_can::day_va_do;
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_va_cham::kieu::TruongKc;

use super::chung::{bien, lech, Chung};
use super::do67::bien_dang;
use super::do_f::Moc;
use super::nan::{nan_theo_dau, ThamSoNan};
use super::xuyen_tam::BangXuyenTam;
use crate::scc::giai;
use crate::thung::{do_da_ho, Toc};

pub enum Bien<'a> {
    T,
    S,
    Mat,
    Xt(&'a BangXuyenTam),
}

pub const COT: &str = "id\tn_dinh\tms_ap\tdoi_so\tdoi_tv_mm\tdoi_max_mm\txau%\tdinh%\ttren%\tcamd%\tcamt%\tday\tdaymax_mm\tlat\txoay45\te50%\te99%\tlat_that\tph_n\tph_dm_mm\tph_mm\tday_lech\tday_a\tday_b\tday_c\tlip_max\tlip_p99\tluat\tsat0_mm\tsat_mm\tm_can_mm\tmai0_mm\tmai_mm";

fn pct(a: usize, b: usize) -> f32 {
    100.0 * a as f32 / b.max(1) as f32
}

fn trung_vi(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f32::NAN)
}

/// Như `do67::ho` (chép: hàm đó riêng tư).
fn ho(c: &Chung, dt: &[[u32; 3]], p: Vec<Vec3>, uv: Vec<xuong_kieu::kieu::Vec2>, tam: Vec<[u32; 3]>, a: Option<&xuong_kieu::kieu::AnhRgba8>) -> [f32; 5] {
    let k = do_da_ho(&c.nv.dinh, dt, c.y_dinh, &Toc::moi(p, uv, tam, c.y_dinh - 0.1), a, 1);
    let v = [pct(k.ho[0], k.n[0]), pct(k.ho[1], k.n[1]), pct(k.cam[0], k.n[0]), pct(k.cam[1], k.n[1])];
    [v[0].max(v[1]).max(v[2]).max(v[3]), v[0], v[1], v[2], v[3]]
}

/// (max, p99) của |u_i − u_j| / |g_i − g_j| trên cạnh tam giác (cạnh ≥ 0,01 mm).
fn lip(g: &[Vec3], u: &[Vec3], tam: &[[u32; 3]]) -> (f32, f32, (usize, usize)) {
    let mut r = Vec::with_capacity(tam.len() * 3);
    let mut te = (0.0f32, (0, 0));
    for t in tam {
        for k in 0..3 {
            let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l = g[i].distance(g[j]);
            if l >= 1e-5 {
                let x = u[i].distance(u[j]) / l;
                if x > te.0 { te = (x, (i, j)) }
                r.push(x);
            }
        }
    }
    r.sort_by(f32::total_cmp);
    (r.last().copied().unwrap_or(0.0), r.get(((r.len() as f32 - 1.0) * 0.99) as usize).copied().unwrap_or(0.0), te.1)
}

/// Luật chân tóc theo `_log/dot_1812h/chan_toc/bang.tsv` (chỉ để CHỌN nhóm đo D4).
pub fn luat(c: &Chung) -> HashMap<String, String> {
    let s = std::fs::read_to_string(c.goc.join("xuong/_log/dot_1812h/chan_toc/bang.tsv")).unwrap_or_default();
    s.lines().skip(1).filter_map(|l| { let v: Vec<&str> = l.split('\t').collect(); (v.len() > 2).then(|| (v[0].to_string(), v[2].to_string())) }).collect()
}

/// Trả một chuỗi TSV cho mỗi biến thể (cùng thứ tự `bts`).
pub fn chay(c: &Chung, mc: &Moc, ts: &ThamSoNan, bts: &[(String, Bien)]) -> Vec<String> {
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    let dt: Vec<[u32; 3]> = c.nv.tam.iter().copied().filter(|t| t.iter().all(|&i| c.nv.dinh[i as usize].y > c.y_dinh - 0.08)).collect();
    let loc = bien("OM_KIEU");
    let lu = luat(c);
    let tl = lech(c, ts).0;
    let dy = Vec3::Y * mc.dy;
    let mut ra: Vec<String> = bts.iter().map(|_| format!("{COT}\n")).collect();
    for t in c.b.toc.iter().filter(|t| t.dau_mau.is_some() && loc.as_ref().is_none_or(|b| b.split(',').any(|x| t.id.contains(x)))) {
        k.dung(&t.id, &c.nv).expect("dựng");
        let anh = k.anh(&t.id);
        let a = anh.as_ref().map(|a| &a.anh);
        let raw = the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = ap_ma_tran(&raw.luoi, c.m);
        let dm: Vec<f32> = g.dinh.iter().map(|q| c.kc_m.kc(*q).0).collect();
        let mut p0 = g.dinh.clone();
        day_va_do(&mut p0, &c.kc, 1e-3);
        let lt = lu.get(&t.id).cloned().unwrap_or("-".into());
        let (ids_sat, ids_dai) = (mc.boi.ids_sat(&p0), mc.boi.ids_dai(&p0));
        for (vi, (_, b)) in bts.iter().enumerate() {
            let mut pre = g.dinh.clone();
            let t0 = Instant::now();
            let (so, tv, mx, goc_u) = match b {
                Bien::T => (0, 0.0, 0.0, None),
                Bien::S => { let d = nan_theo_dau(&mut pre, &tl, &c.kc, ts); (d.so_dinh, d.trung_vi, d.lon_nhat, Some(g.dinh.clone())) }
                Bien::Mat => { pre.iter_mut().for_each(|p| *p += dy); (0, 0.0, 0.0, None) }
                Bien::Xt(bx) => {
                    pre.iter_mut().for_each(|p| *p += dy);
                    let g2 = pre.clone();
                    let d = bx.ap(&mut pre);
                    (d.so_dinh, d.trung_vi, d.lon_nhat, Some(g2))
                }
            };
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let (lmax, l99) = goc_u.map_or((0.0, 0.0), |g2| {
                let u: Vec<Vec3> = pre.iter().zip(&g2).map(|(a, b)| *a - *b).collect();
                let (a, b99, (i, j)) = lip(&g.dinh, &u, &g.tam);
                if let (Bien::Xt(bx), true) = (b, bien("OM_LIP").is_some()) {
                    for k in [i, j] {
                        let v = g2[k] - bx.tam;
                        let (ra, de, tin) = bx.tra(v.normalize());
                        println!("  LIP {:.2} {} dinh {k}: huong {:.3?} r {:.1} h {:.1} de {:.2} tin {:.3} u {:.2} mm, canh {:.3} mm", a, t.id, v.normalize(), v.length() * 1e3, (v.length() - ra) * 1e3, de * 1e3, tin, u[k].length() * 1e3, g.dinh[i].distance(g.dinh[j]) * 1e3);
                    }
                }
                (a, b99)
            });
            let mut p = pre.clone();
            let d = day_va_do(&mut p, &c.kc, 1e-3);
            let h = ho(c, &dt, p.clone(), raw.uv.clone(), g.tam.clone(), a);
            let bd = bien_dang(&g.dinh, &p, &g.tam);
            let (mut pm, mut ps, mut loai) = (Vec::new(), Vec::new(), [0usize; 4]);
            for (i, q) in g.dinh.iter().enumerate() {
                if q.y >= c.y_dinh - 0.08 && (-0.005..=0.030).contains(&dm[i]) {
                    pm.push(dm[i]);
                    ps.push(c.kc.kc(p[i]).0);
                }
                if p[i] != pre[i] {
                    let x = if dm[i] > 0.040 { 2 } else if dm[i] >= 0.001 { 0 } else { 1 };
                    loai[x] += 1;
                    loai[3] += usize::from(dm[i] >= 0.001);
                }
            }
            let (s0, s1, mcan) = if lt == "2" {
                (mc.boi.sat_theo(&p0, &ids_sat), mc.boi.sat_theo(&p, &ids_sat), giai(&mc.boi, &p, &ids_sat, 50.0).0)
            } else { (f32::NAN, f32::NAN, f32::NAN) };
            let (m0, m1) = if lt.starts_with('5') { (mc.boi.sat_theo(&p0, &ids_dai), mc.boi.sat_theo(&p, &ids_dai)) } else { (f32::NAN, f32::NAN) };
            let hs: Vec<String> = h.iter().map(|x| format!("{x:.2}")).collect();
            let dong = format!(
                "{}\t{}\t{ms:.2}\t{so}\t{:.2}\t{:.2}\t{}\t{}\t{:.1}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{lt}\t{s0:.1}\t{s1:.1}\t{mcan:.1}\t{m0:.1}\t{m1:.1}",
                t.id, g.dinh.len(), tv * 1e3, mx * 1e3, hs.join("\t"), d.so_day, d.doi_max * 1e3, bd.0, bd.1, bd.2, bd.3, bd.4, pm.len(),
                trung_vi(pm.clone()) * 1e3, trung_vi(ps) * 1e3, loai[3], loai[0], loai[1], loai[2], lmax, l99
            );
            ra[vi] += &(dong + "\n");
        }
        println!("{} xong", t.id);
    }
    ra
}
