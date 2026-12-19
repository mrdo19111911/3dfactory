//! Lượt 6: so L4 / V3a / V3b trên 67 kiểu bằng bản sao (`chung_day_mat/bien_the3.rs`), không đụng `src/`.
//! Ghi `bien_the3_bang.tsv`, `bien_the3_tom.txt`, `bien_the3_ket.tsv` (mảnh võng còn kẹt, từng lượt), `bien_the3_11.txt` (số phận 11 mảnh đã biết).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_bien_the3 -- --ignored --nocapture --test-threads=1`
mod chung_day_mat;
use chung_day_mat::bien_the::{canh_dai, chay, vung_cua, Mode};
use chung_day_mat::bien_the3::{chay3, kiem3};
use chung_day_mat::{chuan_bi, ctx, truoc_day_mat};
use std::collections::{BTreeMap, HashMap};

const KHE: f32 = 0.0005;
const M11: [(&str, usize); 11] = [("long2", 1279), ("long2", 1285), ("long2", 1291), ("curly2", 2405), ("curly2", 2457), ("curly2", 3771), ("chinesebob01", 4782), ("chinesebob01", 5685), ("micky_afro", 1668), ("bun_blonde_braids", 5147), ("long2", 2520)];
const VUNG: [&str; 5] = ["dinh_sau", "tai", "vai", "gay_co", "tran_mat"];
const LY: [&str; 5] = ["vong", "hq_goc<0,7", "nang_thu", "n.g<0", "thieu>L2/BK|phap_tuyen"];

fn tv(mut a: Vec<f32>) -> f32 {
    a.sort_by(|x, y| x.total_cmp(y));
    if a.is_empty() { f32::NAN } else { a[a.len() / 2] }
}

#[test]
#[ignore = "dữ liệu thật; so L4 / V3a / V3b"]
fn bien_the3_67_kieu() {
    let b = chuan_bi();
    let x = ctx(&b);
    let modes = [Mode::L4, Mode::V3a, Mode::V3b];
    let mut bang = String::from("id\tbien_the\tvong\txuyen\tdinh_nang\tnang_max_mm\tvuot\tchan_doi_dien\tthieu_con_mm\tcon_thieu\tkiem_vi_pham\tkc_goi\n");
    let mut ket = String::from("id\tbien_the\ttam_giac\tthieu_mm_tung_luot\thq_tung_luot\n");
    let mut so: BTreeMap<(usize, String), usize> = BTreeMap::new();
    let mut tot = [[0usize; 8]; 3]; // vong, xuyen, dinh_nang, vuot, chan, con_thieu, vi_pham, kc
    let mut nmax = [0.0f32; 3];
    let mut sick: Vec<Vec<(String, f32)>> = vec![vec![]; 3];
    let mut roi: Vec<Vec<(usize, f32, f32)>> = vec![vec![]; 3]; // đỉnh-sau: L4 võng → xuyên: (lý do, L, hq gốc)
    let mut m11 = String::new();
    let mut benh = String::new();
    for (id, tep) in &b.ds {
        let (v0, tam) = truoc_day_mat(&b, tep);
        let kq: Vec<_> = modes.iter().map(|&m| if m == Mode::L4 { chay(m, &v0, &tam, &b.kc, KHE, false) } else { chay3(m, &v0, &tam, &b.kc, KHE, false) }).collect();
        let zone = |ti: usize, p| vung_cua(&b, &x, (v0[tam[ti][0] as usize] + v0[tam[ti][1] as usize] + v0[tam[ti][2] as usize]) / 3.0, p);
        let vung_l4: HashMap<usize, &str> = kq[0].thieu_ds.iter().map(|d| (d.0, zone(d.0, d.3))).collect();
        for (mi, k) in kq.iter().enumerate() {
            let m = modes[mi];
            let con: Vec<usize> = (0..k.vong.len()).filter(|&j| k.thieu_cuoi[j] > 1e-4 && !k.tran(&tam, k.vong[j].0) && !k.chan.iter().any(|c| c.0 == k.vong[j].0)).collect();
            let vp = if m == Mode::L4 { chung_day_mat::bien_the::kiem_doc_lap(0.010, m, &v0, k, &tam, &b.kc, KHE).0 } else { kiem3(m, &v0, k, &tam, &b.kc, KHE) };
            for d in &k.thieu_ds {
                let z = zone(d.0, d.3);
                *so.entry((mi, format!("{}/{z}", if d.1 { "vong" } else { "xuyen" }))).or_default() += 1;
            }
            for c in &k.chan { *so.entry((mi, format!("chan/{}", zone(c.0, c.1)))).or_default() += 1 }
            for d in k.ly_do.iter().filter(|d| d.1 == 2) { *so.entry((mi, format!("thu/{}", zone(d.0, k.thieu_ds.iter().find(|y| y.0 == d.0).unwrap().3)))).or_default() += 1 }
            if mi > 0 {
                let vv: std::collections::HashSet<usize> = k.vong.iter().map(|y| y.0).collect();
                for &(ti, _) in &kq[0].vong {
                    if vung_l4.get(&ti) == Some(&"dinh_sau") && !vv.contains(&ti) {
                        let (_, ma, hq) = k.ly_do.iter().find(|y| y.0 == ti).copied().unwrap_or((ti, 5, f32::NAN));
                        roi[mi].push((ma as usize, canh_dai(&tam[ti].map(|i| v0[i as usize])), hq));
                    }
                }
            }
            let dn = k.tong.iter().filter(|&&t| t > 0.0).count();
            let nm = k.tong.iter().copied().fold(0.0, f32::max);
            nmax[mi] = nmax[mi].max(nm);
            bang += &format!("{id}\t{m:?}\t{}\t{}\t{dn}\t{:.3}\t{}\t{}\t{:.3}\t{}\t{vp}\t{}\n", k.vong.len(), k.so_bo, nm * 1e3, k.so_vuot, k.chan.len(), k.thieu_con * 1e3, con.len(), k.kc_goi);
            for (i, v) in [k.vong.len(), k.so_bo, dn, k.so_vuot, k.chan.len(), con.len(), vp, k.kc_goi].into_iter().enumerate() { tot[mi][i] += v }
            if k.thieu_con > 1e-4 { sick[mi].push((id.clone(), k.thieu_con * 1e3)) }
            if mi > 0 {
                for &j in &con {
                    ket += &format!("{id}\t{m:?}\t{}\t{:?}\t{:?}\n", k.vong[j].0, k.lich_su.iter().map(|h| (h[j] * 1e6).round() / 1e3).collect::<Vec<_>>(), k.hq_su.iter().map(|h| (h[j] * 1e3).round() / 1e3).collect::<Vec<_>>());
                }
            }
            if mi > 0 && ["culturalibre_hair_18", "elvs_witchy_lil_bob", "grinsegold_wig_bow_tie"].iter().any(|s| id.ends_with(s)) {
                benh += &format!("{id} {m:?}: võng {} / xuyên {} / đỉnh nâng {dn} / nang_max {:.3} / vượt {} (chặn {}) / thieu_con {:.3}\n", k.vong.len(), k.so_bo, nm * 1e3, k.so_vuot, k.chan.len(), k.thieu_con * 1e3);
            }
            for &(suf, ti) in M11.iter().filter(|y| id.ends_with(y.0)) {
                let loai = k.ly_do.iter().find(|y| y.0 == ti).map(|y| LY[y.1 as usize]).unwrap_or(if mi == 0 { "(xem lich_su)" } else { "không thiếu" });
                let j = k.vong.iter().position(|y| y.0 == ti);
                let ls = j.map(|j| k.lich_su.iter().map(|h| (h[j] * 1e6).round() / 1e3).collect::<Vec<_>>());
                let ch = k.chan.iter().any(|c| c.0 == ti);
                m11 += &format!("{suf}#{ti} {m:?}: {loai}{}; thiếu từng lượt {:?}; chạm trần {}; bị chặn {ch}\n", if mi == 0 && j.is_none() { " (xuyên)" } else { "" }, ls, j.map_or(false, |_| k.tran(&tam, ti)));
            }
        }
    }
    let mut s = String::new();
    for (mi, m) in modes.iter().enumerate() {
        let t = tot[mi];
        s += &format!("== {m:?}: võng {} / xuyên {} / đỉnh nâng {} / nang_max {:.3} mm / vượt (trần + chặn) {} (trong đó chặn đối diện {}) / còn thiếu>0,1 mm không trần không chặn {} / kiểm độc lập vi phạm {} / kc gọi {}\n   kiểu thieu_con>0,1 mm: {} {:?}\n", t[0], t[1], t[2], nmax[mi] * 1e3, t[3], t[4], t[5], t[6], t[7], sick[mi].iter().filter(|y| y.1 > 0.1).count(), sick[mi].iter().filter(|y| y.1 > 0.1).collect::<Vec<_>>());
        for z in VUNG {
            let g = |k: &str| so.get(&(mi, format!("{k}/{z}"))).copied().unwrap_or(0);
            s += &format!("   vùng {z}: võng {} / xuyên {} / chặn đối diện {} / loại bởi nâng thử {}\n", g("vong"), g("xuyen"), g("chan"), g("thu"));
        }
        if mi > 0 {
            s += &format!("   đỉnh-sau: L4 võng → {m:?} xuyên: {} mảnh. Theo lý do:", roi[mi].len());
            for c in 0..6 {
                let r: Vec<_> = roi[mi].iter().filter(|y| y.0 == c).collect();
                if !r.is_empty() { s += &format!(" [{}: {} mảnh, L trung vị {:.1} mm, hq gốc trung vị {:.3}]", if c < 5 { LY[c] } else { "không thiếu" }, r.len(), tv(r.iter().map(|y| y.1 * 1e3).collect()), tv(r.iter().map(|y| y.2).collect())) }
            }
            s += "\n";
        }
    }
    s += &format!("\nBa kiểu bệnh:\n{benh}\n11 mảnh đã biết:\n{m11}");
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::write(ra.join("bien_the3_bang.tsv"), &bang).unwrap();
    std::fs::write(ra.join("bien_the3_ket.tsv"), &ket).unwrap();
    std::fs::write(ra.join("bien_the3_tom.txt"), &s).unwrap();
    println!("{s}");
}
