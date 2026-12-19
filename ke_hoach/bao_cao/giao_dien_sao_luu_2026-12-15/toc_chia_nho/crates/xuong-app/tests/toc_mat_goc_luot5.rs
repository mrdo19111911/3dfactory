//! Lượt 5, VIỆC 1: tra GỐC "nâng thêm mà thiếu tăng" của `day_mat` lượt 4 (bản sao trong `chung_day_mat/bien_the.rs`, chế độ L4).
//! (a) `kc(p).1` có đúng là hướng ra ngoài của da (kể cả dưới da) không, bằng sai phân; (b) với mọi mảnh võng cuối cùng còn thiếu > 0,1 mm và
//! không chạm trần: từng lượt in điểm thấp nhất p*, n_i·g(p*) (gốc / hiện tại), góc quay pháp tuyến, mức tăng bậc một dự đoán so với đo được;
//! xếp cơ chế (C) điểm thấp nhất nhảy sang chỗ khác, (B) pháp tuyến đỉnh lệch hướng da ở chỗ chìm (n_gốc·g < 0,7), (A) pháp tuyến quay > 20°, KHÁC.
//! Ghi `ket_luot4_goc.tsv`, `ket_luot4_goc_tom.txt`, `kc_huong.txt`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test toc_mat_goc_luot5 -- --ignored --nocapture --test-threads=1`
mod chung_day_mat;
use chung_day_mat::bien_the::{canh_dai, chay, chia, mau, vung_cua, Mode};
use chung_day_mat::{chuan_bi, ctx, truoc_day_mat};
use std::collections::BTreeMap;
use xuong_toc::day_mat::NANG_TRAN;
use xuong_toc::kieu::{TruongKc, Vec3};

const KHE: f32 = 0.0005;

#[test]
#[ignore = "dữ liệu thật; 1a: ý nghĩa của kc(p).1"]
fn kc_huong() {
    let b = chuan_bi();
    let mut s = 12345u64;
    let mut rnd = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 33) as f32) / (1u64 << 31) as f32 };
    let (mut duoi, mut tren, mut d_ok, mut t_ok, mut d_am, mut t_am) = (0, 0, 0, 0, 0, 0);
    let (mut rd, mut rt) = (vec![], vec![]);
    while duoi + tren < 1000 || duoi < 400 {
        let v = b.nv.dinh[(rnd() * b.nv.dinh.len() as f32) as usize % b.nv.dinh.len()];
        let dir = Vec3::new(rnd() * 2.0 - 1.0, rnd() * 2.0 - 1.0, rnd() * 2.0 - 1.0).normalize_or_zero();
        let p = v + dir * (rnd() * 0.012);
        let (d, g) = b.kc.kc(p);
        let tang = (b.kc.kc(p + g * 2e-4).0 - d) / 2e-4;
        if d < 0.0 { duoi += 1; rd.push(tang); if (tang - 1.0).abs() <= 0.1 { d_ok += 1 } if tang < 0.0 { d_am += 1 } }
        else if d.is_finite() { tren += 1; rt.push(tang); if (tang - 1.0).abs() <= 0.1 { t_ok += 1 } if tang < 0.0 { t_am += 1 } }
        if duoi + tren > 20000 { break }
    }
    rd.sort_by(|a, c| a.total_cmp(c));
    rt.sort_by(|a, c| a.total_cmp(c));
    let tv = |r: &Vec<f32>| if r.is_empty() { f32::NAN } else { r[r.len() / 2] };
    let t = format!("kc(p + 0,2 mm·g) − kc(p) chia 0,2 mm, ngưỡng đạt |tỉ lệ − 1| ≤ 0,1\ndưới da (kc<0): {duoi} điểm, đạt {d_ok} ({:.1} %), tỉ lệ âm {d_am}, trung vị {:.3}\ntrên da (kc≥0): {tren} điểm, đạt {t_ok} ({:.1} %), tỉ lệ âm {t_am}, trung vị {:.3}\n", 100.0 * d_ok as f32 / duoi as f32, tv(&rd), 100.0 * t_ok as f32 / tren as f32, tv(&rt));
    std::fs::write(b.goc.join("xuong/_log/dot_1812i/day_mat/kc_huong.txt"), &t).unwrap();
    println!("{t}");
}

#[test]
#[ignore = "dữ liệu thật; 1b: gốc từng mảnh còn thiếu của lượt 4"]
fn goc_luot4() {
    let b = chuan_bi();
    let x = ctx(&b);
    let mode = match std::env::var("GOC_MODE").as_deref() { Ok("V1") => Mode::V1, Ok("V2") => Mode::V2, _ => Mode::L4 };
    let hau = if mode == Mode::L4 { String::new() } else { format!("_{mode:?}") };
    let mut tsv = String::from("id\ttam_giac\tvung\tluot\tthieu_mm\tbary_p*\tnhay\tkc_p*_mm\tdot_goc(3)\tdot_hien(3)\tgoc_quay_do(3)\tmin_dot_goc_mau_gan_da\ts_ap_mm(3)\tdu_doan_mm\tdo_duoc_mm\n");
    let (mut tom, mut cc, mut cv): (String, BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
    let mut flags = [0usize; 3];
    let mut tong = 0;
    for (id, tep) in &b.ds {
        let (v0, tam) = truoc_day_mat(&b, tep);
        let ket = chay(mode, &v0, &tam, &b.kc, KHE, true);
        for (j, &(ti, _)) in ket.vong.iter().enumerate() {
            if !(ket.thieu_cuoi[j] > 1e-4) || ket.tran(&tam, ti) { continue }
            let np = ket.ap.len();
            let tri = |s: usize| tam[ti].map(|i| ket.snap[s][i as usize]);
            // đo từng lượt
            struct L { th: f32, bary: [f32; 3], kc: f32, gs: Vec3, no: [Vec3; 3], nh: [Vec3; 3], mind: f32 }
            let o: Vec<L> = (0..=np).map(|s| {
                let v = tri(s);
                let k = v.map(|p| b.kc.kc(p));
                let k0 = tri(0).map(|p| b.kc.kc(p));
                let ms = mau(&v, chia(&v));
                let m: Vec<(f32, Vec3)> = ms.iter().map(|(p, _)| b.kc.kc(*p)).collect();
                let at = (0..m.len()).min_by(|&a, &c| m[a].0.total_cmp(&m[c].0)).unwrap();
                let mind = m.iter().filter(|q| q.0 < KHE + NANG_TRAN).flat_map(|q| k0.iter().map(move |y| y.1.dot(q.1))).fold(f32::MAX, f32::min);
                L { th: (KHE - m[at].0).max(0.0), bary: ms[at].1, kc: m[at].0, gs: m[at].1, no: k0.map(|y| y.1), nh: k.map(|y| y.1), mind }
            }).collect();
            let cent = (tri(0)[0] + tri(0)[1] + tri(0)[2]) / 3.0;
            let (_, p0) = (0, { let v = tri(0); mau(&v, chia(&v)).into_iter().map(|(p, _)| p).min_by(|a, c| b.kc.kc(*a).0.total_cmp(&b.kc.kc(*c).0)).unwrap() });
            let vung = vung_cua(&b, &x, cent, p0);
            let mut dt = vec![];
            for s in 0..=np {
                let l = &o[s];
                let (mut pred_o, mut pred_h, mut meas, mut sa) = (f32::NAN, f32::NAN, f32::NAN, [0.0f32; 3]);
                if s < np {
                    sa = [0, 1, 2].map(|i| ket.ap[s][tam[ti][i] as usize]);
                    pred_o = (0..3).map(|i| l.bary[i] * sa[i] * l.no[i].dot(l.gs)).sum();
                    pred_h = (0..3).map(|i| l.bary[i] * sa[i] * l.nh[i].dot(l.gs)).sum();
                    let v1 = tri(s + 1);
                    meas = b.kc.kc(v1[0] * l.bary[0] + v1[1] * l.bary[1] + v1[2] * l.bary[2]).0 - l.kc;
                }
                let ang = [0, 1, 2].map(|i| l.no[i].dot(l.nh[i]).clamp(-1.0, 1.0).acos().to_degrees());
                let nhay = s > 0 && (0..3).any(|i| (o[s - 1].bary[i] - l.bary[i]).abs() > 1e-3);
                dt.push((l.th, nhay, ang, pred_h, meas, l.mind));
                tsv += &format!("{id}\t{ti}\t{vung}\t{s}\t{:.3}\t{:.2}/{:.2}/{:.2}\t{}\t{:.3}\t{:.2}/{:.2}/{:.2}\t{:.2}/{:.2}/{:.2}\t{:.1}/{:.1}/{:.1}\t{:.2}\t{:.2}/{:.2}/{:.2}\t{:.3}|{:.3}\t{:.3}\n", l.th * 1e3, l.bary[0], l.bary[1], l.bary[2], nhay as u8, l.kc * 1e3,
                    l.no[0].dot(l.gs), l.no[1].dot(l.gs), l.no[2].dot(l.gs), l.nh[0].dot(l.gs), l.nh[1].dot(l.gs), l.nh[2].dot(l.gs), ang[0], ang[1], ang[2], l.mind, sa[0] * 1e3, sa[1] * 1e3, sa[2] * 1e3, pred_o * 1e3, pred_h * 1e3, meas * 1e3);
            }
            // mô tả cơ chế tại bước tăng đầu tiên (không có thì bước cuối)
            let k = (0..np).find(|&s| dt[s + 1].0 > dt[s].0 + 1e-6).unwrap_or(np.saturating_sub(1));
            let tang = k < np && dt[k + 1].0 > dt[k].0 + 1e-6;
            let c = tang && dt[k + 1].1 && (KHE - (o[k].kc + dt[k].4)) <= 1e-4;
            let bb = dt[k].5 < 0.7;
            let a = dt[k].2.iter().cloned().fold(0.0f32, f32::max) > 20.0;
            flags[0] += c as usize; flags[1] += bb as usize; flags[2] += a as usize;
            let cc_ = if c { "C" } else if bb { "B" } else if a { "A" } else if tang { "KHAC_tang" } else { "KHAC_giam_deu_chua_du_3_luot" };
            *cc.entry(cc_.into()).or_default() += 1;
            *cv.entry(format!("{cc_}/{vung}")).or_default() += 1;
            tong += 1;
            tom += &format!("{id}#{ti} [{vung}] {cc_}: thieu {:?} mm\n", dt.iter().map(|d| (d.0 * 1e3 * 1000.0).round() / 1000.0).collect::<Vec<_>>());
        }
    }
    let _ = canh_dai;
    let mut s = format!("{tong} mảnh võng còn thiếu > 0,1 mm, không chạm trần (lượt 4)\nCờ (có thể chồng): C {} / B {} / A {}\nCơ chế chính (C > B > A):\n", flags[0], flags[1], flags[2]);
    cc.iter().for_each(|(k, v)| s += &format!("  {k}: {v}\n"));
    s += "Theo vùng (cơ chế/vùng):\n";
    cv.iter().for_each(|(k, v)| s += &format!("  {k}: {v}\n"));
    s += &tom;
    let ra = b.goc.join("xuong/_log/dot_1812i/day_mat");
    std::fs::write(ra.join(format!("ket_luot4_goc{hau}.tsv")), &tsv).unwrap();
    std::fs::write(ra.join(format!("ket_luot4_goc_tom{hau}.txt")), &s).unwrap();
    println!("{s}");
}
