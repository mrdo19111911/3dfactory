//! Lượt 5, VIỆC 2: so L4 (= lõi lượt 4) / V1 (hướng nâng đo một lần trên hình gốc) / V2 (V1 + bỏ nâng thử, hq = min n_i·g(p) trên mẫu gần da)
//! trên 67 kiểu, bằng bản sao `chung_day_mat/bien_the.rs` (không đụng `src/`). Ghi `bien_the_bang.tsv` (mỗi kiểu × biến thể), `bien_the_tom.txt`,
//! `bien_the_ket.tsv` (từng lượt cho mảnh võng còn thiếu > 0,1 mm không chạm trần).
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_bien_the -- --ignored --nocapture --test-threads=1`
mod chung_day_mat;
use chung_day_mat::bien_the::{chay, hq_chi_tiet, kiem_doc_lap, vung_cua, Mode};
use xuong_toc::day_mat::NANG_TRAN;
use chung_day_mat::{chuan_bi, ctx, truoc_day_mat};
use std::collections::BTreeMap;
use xuong_toc::day_mat::day_mat;

const KHE: f32 = 0.0005;

#[test]
#[ignore = "dữ liệu thật; so ba biến thể day_mat"]
fn bien_the_67_kieu() {
    let b = chuan_bi();
    let x = ctx(&b);
    let modes = [Mode::L4, Mode::V1, Mode::V2];
    let mut bang = String::from("id\tbien_the\tvong\txuyen\tdinh_nang\tnang_max_mm\tvuot\tthieu_con_mm\tcon_thieu_khong_tran\tkiem_vi_pham\tkiem_vi_pham_luoi_min_5mm\tkc_goi\n");
    let mut ket_tsv = String::from("id\tbien_the\ttam_giac\tthieu_mm_tung_luot\ttong_nang_3dinh_mm\n");
    let mut tong: BTreeMap<(usize, &str), usize> = BTreeMap::new(); // (mode, khoa) → số
    let mut sick: Vec<Vec<(String, f32)>> = vec![vec![]; 3];
    let mut vm_t = [0usize; 3];
    let mut ls = vec![(0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0.0f32); 3];
    for (id, tep) in &b.ds {
        let (v0, tam) = truoc_day_mat(&b, tep);
        for (mi, &m) in modes.iter().enumerate() {
            let k = chay(m, &v0, &tam, &b.kc, KHE, false);
            if m == Mode::L4 {
                let mut v = v0.clone();
                let d = day_mat(&mut v, &tam, &b.kc, KHE, &|_| true);
                let nlech = v.iter().zip(&k.dinh).filter(|(a, c)| a.to_array().map(f32::to_bits) != c.to_array().map(f32::to_bits)).count();
                println!("{id}: lệch {nlech} đỉnh; src thieu_con {} vuot {} nang {}; sao {} {} {}", d.thieu_con, d.so_tam_vuot, d.so_dinh_nang, k.thieu_con, k.so_vuot, k.tong.iter().filter(|&&t| t > 0.0).count());
                assert!(v.iter().zip(&k.dinh).all(|(a, c)| a.to_array().map(f32::to_bits) == c.to_array().map(f32::to_bits)) && d.thieu_con == k.thieu_con && d.so_tam_vuot == k.so_vuot, "{id}: bản sao L4 lệch lõi trong src");
            }
            let con: Vec<usize> = (0..k.vong.len()).filter(|&j| k.thieu_cuoi[j] > 1e-4 && !k.tran(&tam, k.vong[j].0)).collect();
            let (vp, _, _) = kiem_doc_lap(0.010, m, &v0, &k, &tam, &b.kc, KHE);
            let (vm, _, _) = kiem_doc_lap(0.005, m, &v0, &k, &tam, &b.kc, KHE);
            for (ti, vong, thieu, p) in k.thieu_ds.iter().map(|d| (d.0, d.1, d.2, d.3)) {
                let _ = thieu;
                let cent = (v0[tam[ti][0] as usize] + v0[tam[ti][1] as usize] + v0[tam[ti][2] as usize]) / 3.0;
                let z = vung_cua(&b, &x, cent, p);
                *tong.entry((mi, if vong { "vong" } else { "xuyen" })).or_default() += 1;
                *tong.entry((mi, Box::leak(format!("{}/{z}", if vong { "vong" } else { "xuyen" }).into_boxed_str()))).or_default() += 1;
            }
            let dn = k.tong.iter().filter(|&&t| t > 0.0).count();
            let nmax = k.tong.iter().copied().fold(0.0, f32::max);
            bang += &format!("{id}\t{m:?}\t{}\t{}\t{dn}\t{:.3}\t{}\t{:.3}\t{}\t{vp}\t{vm}\t{}\n", k.vong.len(), k.so_bo, nmax * 1e3, k.so_vuot, k.thieu_con * 1e3, con.len(), k.kc_goi);
            if k.thieu_con > 1e-4 { sick[mi].push((id.clone(), k.thieu_con * 1e3)) }
            vm_t[mi] += vm;
            let l = &mut ls[mi];
            l.0 += k.vong.len(); l.1 += k.so_bo; l.2 += dn; l.3 += k.so_vuot; l.4 += con.len() + 0; l.5 += vp; l.6 = l.6.max(nmax);
            *tong.entry((mi, "kc")).or_default() += k.kc_goi;
            if m != Mode::L4 || !con.is_empty() {
                for &j in &con {
                    let ti = k.vong[j].0;
                    ket_tsv += &format!("{id}\t{m:?}\t{ti}\t{:?}\t(cuối)\n", k.lich_su.iter().map(|h| (h[j] * 1e6).round() / 1e3).collect::<Vec<_>>());
                }
            }
        }
    }
    let mut s = String::new();
    for (mi, m) in modes.iter().enumerate() {
        let l = ls[mi];
        s += &format!("== {m:?}: võng {} / xuyên {} / đỉnh nâng {} / nang_max {:.3} mm / vượt (bị trần chặn) {} / còn thiếu>0,1 mm không chạm trần {} / kiểm độc lập vi phạm {} (lưới 5 mm: {}) / kc gọi {}\n   kiểu thieu_con>0,1 mm: {} {:?}\n", l.0, l.1, l.2, l.6 * 1e3, l.3, l.4, l.5, vm_t[mi], tong[&(mi, "kc")], sick[mi].iter().filter(|x| x.1 > 0.1).count(), sick[mi].iter().filter(|x| x.1 > 0.1).collect::<Vec<_>>());
        for z in ["dinh_sau", "tai", "vai", "gay_co", "tran_mat"] {
            let v = tong.get(&(mi, Box::leak(format!("vong/{z}").into_boxed_str()) as &str)).copied().unwrap_or(0);
            let xu = tong.get(&(mi, Box::leak(format!("xuyen/{z}").into_boxed_str()) as &str)).copied().unwrap_or(0);
            s += &format!("   vùng {z}: võng {v} / xuyên {xu}\n");
        }
    }
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::write(ra.join("bien_the_bang.tsv"), &bang).unwrap();
    std::fs::write(ra.join("bien_the_ket.tsv"), &ket_tsv).unwrap();
    std::fs::write(ra.join("bien_the_tom.txt"), &s).unwrap();
    println!("{s}");
}

#[test]
#[ignore = "dữ liệu thật; vì sao V2 loại mảnh võng ở đỉnh-sau"]
fn v2_xuyen_dinh_sau() {
    let b = chuan_bi();
    let x = ctx(&b);
    let mut rows: Vec<(f32, f32, f32, f32, f32, f32, usize, f32)> = vec![]; // L, thieu, hq(<8,5mm), worst dist, kc worst, hq(<khe), vertex, hq(<2mm)
    for (_, tep) in &b.ds {
        let (v0, tam) = truoc_day_mat(&b, tep);
        let l4 = chay(Mode::L4, &v0, &tam, &b.kc, KHE, false);
        let v2 = chay(Mode::V2, &v0, &tam, &b.kc, KHE, false);
        let vong2: std::collections::HashSet<usize> = v2.vong.iter().map(|x| x.0).collect();
        for &(ti, _) in &l4.vong {
            if vong2.contains(&ti) { continue }
            let v = tam[ti].map(|i| v0[i as usize]);
            let (_, _, _, p) = l4.thieu_ds.iter().find(|d| d.0 == ti).map(|d| (d.0, d.1, d.2, d.3)).unwrap();
            if vung_cua(&b, &x, (v[0] + v[1] + v[2]) / 3.0, p) != "dinh_sau" { continue }
            let th = l4.thieu_ds.iter().find(|d| d.0 == ti).unwrap().2;
            let (h, i, dist, kk) = hq_chi_tiet(&v, &b.kc, KHE + NANG_TRAN);
            rows.push((chung_day_mat::bien_the::canh_dai(&v), th, h, dist, kk, hq_chi_tiet(&v, &b.kc, KHE).0, i, hq_chi_tiet(&v, &b.kc, 0.002).0));
        }
    }
    let pc = |f: &dyn Fn(&(f32, f32, f32, f32, f32, f32, usize, f32)) -> f32, q: f32| { let mut a: Vec<f32> = rows.iter().map(f).collect(); a.sort_by(|x, y| x.total_cmp(y)); a[((a.len() - 1) as f32 * q) as usize] };
    let ok = |f: &dyn Fn(&(f32, f32, f32, f32, f32, f32, usize, f32)) -> f32| rows.iter().filter(|r| f(r) >= 0.7).count();
    let t = format!("{} mảnh võng ở đỉnh-sau theo L4 nhưng V2 xếp xuyên\nL mm p10/p50/p90: {:.1}/{:.1}/{:.1}; thiếu mm p50/p90: {:.2}/{:.2}\nhq V2 (mẫu kc<8,5 mm) p10/p50/p90: {:.3}/{:.3}/{:.3}\nkhoảng cách mẫu xấu nhất–đỉnh xấu mm p50/p90: {:.1}/{:.1}; kc mẫu xấu nhất mm p50/p90: {:.2}/{:.2}\nsố mảnh có hq ≥ 0,7 nếu chỉ xét mẫu kc<khe (0,5 mm): {}; kc<2 mm: {}\n",
        rows.len(), pc(&|r| r.0 * 1e3, 0.1), pc(&|r| r.0 * 1e3, 0.5), pc(&|r| r.0 * 1e3, 0.9), pc(&|r| r.1 * 1e3, 0.5), pc(&|r| r.1 * 1e3, 0.9), pc(&|r| r.2, 0.1), pc(&|r| r.2, 0.5), pc(&|r| r.2, 0.9), pc(&|r| r.3 * 1e3, 0.5), pc(&|r| r.3 * 1e3, 0.9), pc(&|r| r.4 * 1e3, 0.5), pc(&|r| r.4 * 1e3, 0.9), ok(&|r| r.5), ok(&|r| r.7));
    std::fs::write(b.goc.join("xuong/_log/dot_1812i/day_mat/v2_xuyen_dinh_sau.txt"), &t).unwrap();
    println!("{t}");
}
