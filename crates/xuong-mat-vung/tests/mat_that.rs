//! MAT-5.2 / MAT-5.3 trên Antonia: biên độ (khe nhắm theo cột hẹp, mí lên/xuống, góc nhãn cầu bằng khớp quay
//! cứng tốt nhất, mí trên theo nhìn xuống), rò ngoài vùng, đối xứng trái/phải. Ngưỡng lấy từ `bien_do`.
//! Bảng: `cargo test -p xuong-mat-vung --release --test mat_that -- --nocapture`.

mod chung_mat;
mod do_mat;
mod do_vung;
mod nap_mat;
#[path = "nap_moi/mod.rs"]
mod nap_moi;

use chung_mat::{nut_ben, Bo};
use do_mat::{goc_quay, khe_cot};
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{bang_nguong, dat_tieu_chi, DOI_XUNG_MAX_MM, DOI_XUNG_P95_MM, RO_NGOAI_VUNG_MM};
use xuong_mat::doi_xung::p95_max;
use xuong_mat::kieu::NutArkit;

type Tg = [Vec3; 3];

/// Đỉnh da gần khớp `ten` nhất.
fn moc(bo: &Bo, da: &[bool], ten: &str) -> usize {
    do_vung::moc(&bo.du.du.khop, &bo.nen, da, ten) as usize
}

/// Khe mắt lớn nhất theo các cột rộng 1 mm giữa hai khoé (mm).
fn khe(bo: &Bo, dang: &[Vec3], ben: usize, khoe: (f32, f32)) -> f32 {
    let c = bo.tam_mat[ben];
    // Da: mọi tam giác trong 60 mm (che cả phần nhãn cầu khuất sau trán / gò má); mắt: chỉ bên này.
    let tg = |ds: &[[u32; 3]], r: f32| -> Vec<Tg> {
        ds.iter().filter(|t| t.iter().any(|&i| bo.nen[i as usize].distance(c) < r)).map(|t| t.map(|i| dang[i as usize])).collect()
    };
    let g = &bo.du.du.nv.nhom[1];
    let (da, mat) = (tg(&bo.tam_da, 0.06), tg(&bo.du.du.nv.tam[g.tam.start as usize..g.tam.end as usize], 0.02));
    let (x0, x1) = (khoe.0.min(khoe.1), khoe.0.max(khoe.1));
    let mut lon = 0.0f32;
    let mut x = x0;
    while x < x1 {
        let k = khe_cot(&da, &mat, x, 1e-3, (c.y - 0.015, c.y + 0.015), 2e-5);
        if std::env::var("XUONG_MAT_IN").is_ok() && k > 3e-4 {
            println!("    cột x {:.1} mm (so tâm): khe {:.3} mm", (x - c.x) * 1e3, k * 1e3);
        }
        lon = lon.max(k);
        x += 1e-3;
    }
    lon * 1e3
}

/// Góc ngẩng (độ) của p quanh tâm c trong mặt y–z.
fn ngang(p: Vec3, c: Vec3) -> f32 {
    (p.y - c.y).atan2(p.z - c.z).to_degrees()
}

#[test]
fn mi_nhan_cau_bien_do() {
    let Some(bo) = Bo::nap() else { return };
    let n = bo.nen.len();
    let da = do_vung::la_da(n, &bo.tam_da);
    let bang = bang_nguong();
    let mut hong = Vec::new();
    let mut ghi = |nut: NutArkit, so: f32, chinh: bool| {
        let t = if chinh { &bang[nut.chi_so()].chinh } else { &bang[nut.chi_so()].phu[0] };
        let dat = dat_tieu_chi(t, so);
        println!("DO mat_bien_do_{}{}_mm={:.4}", if chinh { "" } else { "phu_" }, nut.ten(), so);
        println!("{:<18} {:<34} {:>16} {:>8.3} {}", nut.ten(), t.do_gi, format!("{:?}", t.nguong), so, match dat { Some(true) => "đạt", Some(false) => "HỎNG", None => "chờ người dùng" });
        if dat != Some(true) {
            hong.push(format!("{nut:?} {}", t.do_gi));
        }
    };
    for ben in 0..2 {
        let b = ["L", "R"][ben];
        let (mi, nhin) = nut_ben(ben);
        let c = bo.tam_mat[ben];
        let k = |t: &str| bo.nen[moc(&bo, &da, &format!("joint_lid.T.{b}{t}"))].x;
        let khoe = (k("_head"), k(".003_tail"));
        println!("bên {b}: khe nghỉ lớn nhất {:.3} mm", khe(&bo, &bo.nen, ben, khoe));
        for h in [0.25, 0.5, 0.75] {
            let kh = khe(&bo, &bo.dang(&[(mi[0], h)]), ben, khoe);
            println!("DO mat_blink_khe_{h}_mm={kh:.4} mm");
            println!("  blink {h}: khe {kh:.3} mm");
        }
        ghi(mi[0], khe(&bo, &bo.dang(&[(mi[0], 1.0)]), ben, khoe), true);
        let (tren, duoi) = (moc(&bo, &da, &format!("joint_lid.T.{b}.001_tail")), moc(&bo, &da, &format!("joint_lid.B.{b}.001_tail")));
        ghi(mi[1], (bo.dang(&[(mi[1], 1.0)])[duoi].y - bo.nen[duoi].y) * 1e3, true);
        ghi(mi[2], (bo.dang(&[(mi[2], 1.0)])[tren].y - bo.nen[tren].y) * 1e3, true);
        let dm: Vec<usize> = bo.dinh_mat[ben].iter().map(|&i| i as usize).collect();
        let a: Vec<Vec3> = dm.iter().map(|&i| bo.nen[i]).collect();
        for &nut in &nhin {
            let dang = bo.dang(&[(nut, 1.0)]);
            let g = goc_quay(&a, &dm.iter().map(|&i| dang[i]).collect::<Vec<_>>()) as f32;
            let nua = goc_quay(&a, &dm.iter().map(|&i| bo.dang(&[(nut, 0.5)])[i]).collect::<Vec<_>>());
            println!("  {nut:?} 0,5: {nua:.3}°");
            ghi(nut, g, true);
            if nut == nhin[1] {
                let theo = ngang(bo.nen[tren], c) - ngang(dang[tren], c);
                ghi(nut, 100.0 * theo / g, false);
            }
        }
    }
    hong.extend(ro_va_doi_xung(&bo));
    assert!(hong.is_empty(), "chưa đạt: {hong:?}");
}

/// Hai khoé (x) của mắt bên `ben`: khớp mí trên đầu và cuối.
fn khoe(bo: &Bo, da: &[bool], ben: usize) -> (f32, f32) {
    let b = ["L", "R"][ben];
    let k = |t: &str| bo.nen[moc(bo, da, &format!("joint_lid.T.{b}{t}"))].x;
    (k("_head"), k(".003_tail"))
}

/// Khe NHẮM theo hướng nhìn (MAT-5.2): blink 1 × mọi hướng nhìn có nghĩa (thẳng, 4 núm, 4 chéo) ở mức nhìn
/// 0,25 / 0,5 / 0,75 / 1 — mắt nhắm phải kín (≤ 0,3 mm) cả khi liếc.
#[test]
#[ignore = "TỒN ngoài lời 5.2"]
fn khe_nham_theo_nhin() {
    let Some(bo) = Bo::nap() else { return };
    let da = do_vung::la_da(bo.nen.len(), &bo.tam_da);
    let mut hong = Vec::new();
    let mut lon = (0.0f32, String::new());
    for ben in 0..2 {
        let (mi, nhin) = nut_ben(ben);
        let kh = khoe(&bo, &da, ben);
        let mut huong: Vec<Vec<usize>> = vec![vec![]];
        huong.extend((0..4).map(|k| vec![k]));
        huong.extend([[0, 2], [0, 3], [1, 2], [1, 3]].map(|c| c.to_vec()));
        for h in &huong {
            for m in [0.25, 0.5, 0.75, 1.0] {
                if h.is_empty() && m < 1.0 {
                    continue;
                }
                let mut n = vec![(mi[0], 1.0)];
                n.extend(h.iter().map(|&k| (nhin[k], m)));
                let k = khe(&bo, &bo.dang(&n), ben, kh);
                if k > lon.0 {
                    lon = (k, format!("{n:?}"));
                }
                if k > 0.3 || m == 1.0 {
                    println!("  bên {ben} {n:?}: khe {k:.3} mm{}", if k > 0.3 { " HỎNG" } else { "" });
                }
                if k > 0.3 {
                    hong.push(format!("{n:?}"));
                }
            }
        }
    }
    println!("DO mi_khe_nham_nhin_max_mm={:.4} mm ({})", lon.0, lon.1);
    assert!(hong.is_empty(), "nhắm + nhìn còn khe > 0,3 mm: {hong:?}");
}

/// Rò (dời lớn nhất của đỉnh xa cả hai tâm mắt hơn 2,4 × bán kính nhãn cầu) và đối xứng L/R từng cặp núm.
fn ro_va_doi_xung(bo: &Bo) -> Vec<String> {
    let mut v: Vec<u32> = bo.du.cau[0].iter().flatten().copied().collect();
    v.sort_unstable();
    v.dedup();
    let r = v.iter().map(|&i| bo.nen[i as usize].distance(bo.tam_mat[0])).sum::<f32>() / v.len() as f32;
    let xa: Vec<bool> = bo.nen.iter().map(|p| bo.tam_mat.iter().all(|c| p.distance(*c) > 2.4 * r)).collect();
    let cap = do_vung::guong(&bo.nen, 5e-4);
    let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    let (l, rr) = (nut_ben(0), nut_ben(1));
    let mut hong = Vec::new();
    for (a, b) in l.0.iter().chain(&l.1).zip(rr.0.iter().chain(&rr.1)) {
        let (dl, dr) = (bo.dang(&[(*a, 1.0)]), bo.dang(&[(*b, 1.0)]));
        let d = |x: &[Vec3], i: usize| x[i] - bo.nen[i];
        let ro = (0..bo.nen.len()).filter(|&i| xa[i]).map(|i| d(&dl, i).length().max(d(&dr, i).length())).fold(0.0f32, f32::max) * 1e3;
        let mut e: Vec<f32> = (0..bo.nen.len()).filter_map(|i| {
            let j = cap[i]?;
            (d(&dl, i).length() + d(&dr, j).length() > 1e-7).then(|| d(&dl, i).distance(lat(d(&dr, j))) * 1e3)
        }).collect();
        let so = e.len();
        let (p95, max) = p95_max(&mut e);
        println!("DO mat_ro_{}_{}_mm={ro:.4} mm", a.ten(), b.ten());
        println!("DO mat_dx_p95_mm={p95:.4} mm");
        println!("DO mat_dx_max_mm={max:.4} mm");
        println!("{a:?}/{b:?}: rò (> {:.1} mm từ tâm mắt) {ro:.4} mm; đối xứng {so} đỉnh p95 {p95:.4} max {max:.4} mm", 2.4 * r * 1e3);
        if ro > RO_NGOAI_VUNG_MM || p95 > DOI_XUNG_P95_MM || max > DOI_XUNG_MAX_MM {
            hong.push(format!("{a:?}: rò/đối xứng"));
        }
    }
    hong
}

/// Giãn cạnh lớn nhất (dài dáng / dài nghỉ, kèm cạnh) và số tam giác lật (pháp tuyến ngược lưới nghỉ) trên `tam`.
fn gian_lat(nen: &[Vec3], p: &[Vec3], tam: &[[u32; 3]], canh: &[(u32, u32)]) -> (f32, (u32, u32), usize) {
    let (mut g, mut c) = (0.0f32, (0, 0));
    for &(a, b) in canh {
        let x = p[a as usize].distance(p[b as usize]) / nen[a as usize].distance(nen[b as usize]).max(1e-12);
        if x > g {
            (g, c) = (x, (a, b));
        }
    }
    let n = |q: &[Vec3], t: [u32; 3]| (q[t[1] as usize] - q[t[0] as usize]).cross(q[t[2] as usize] - q[t[0] as usize]);
    (g, c, tam.iter().filter(|t| n(nen, **t).dot(n(p, **t)) < 0.0).count())
}

/// Giãn cạnh + tam giác lật của mí (in, không chấm — ngoài lời 5.2): núm đơn mí/nhìn ở 0,125…1 và lưới nhắm × nhìn
/// {0,125…1}² theo 4 núm + 4 chéo (in chỗ giãn lớn nhất (nhắm, nhìn); `XUONG_MI_IN=1` in cạnh từng dáng).
#[test]
fn mi_gian_lat() {
    let Some(bo) = Bo::nap() else { return };
    let c = (bo.tam_mat[0] + bo.tam_mat[1]) * 0.5;
    let tam: Vec<[u32; 3]> = bo.tam_da.iter().filter(|t| t.iter().any(|&i| bo.nen[i as usize].distance(c) < 0.07)).copied().collect();
    let mut canh: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
    canh.sort_unstable();
    canh.dedup();
    let do_ = |n: &[(NutArkit, f32)]| {
        let x = gian_lat(&bo.nen, &bo.dang(n), &tam, &canh);
        if std::env::var("XUONG_MI_IN").is_ok() {
            let r = |i: u32| (bo.nen[i as usize] - bo.tam_mat[0]) * 1e3;
            println!("    {n:?}: giãn {:.3} cạnh {:.2?} {:.2?}", x.0, r(x.1 .0), r(x.1 .1));
        }
        x
    };
    for ben in 0..2 {
        let (mi, nhin) = nut_ben(ben);
        let b = ["L", "R"][ben];
        for n in mi.iter().chain(&nhin) {
            let (mut g, mut l) = (0.0f32, 0usize);
            for h in (1..=8).map(|i| i as f32 / 8.0) {
                let x = do_(&[(*n, h)]);
                (g, l) = (g.max(x.0), l.max(x.2));
            }
            println!("DO mi_gian_{}_x={g:.3} x", n.ten());
            println!("DO mi_lat_{}={l}", n.ten());
        }
        let huong: [(&str, &[usize]); 8] = [("xuong", &[1]), ("len", &[0]), ("ra", &[2]), ("vao", &[3]), ("len_ra", &[0, 2]), ("len_vao", &[0, 3]), ("xuong_ra", &[1, 2]), ("xuong_vao", &[1, 3])];
        for (ten, ks) in huong {
            let (mut g, mut l, mut o, mut ol) = (0.0f32, 0usize, String::new(), String::new());
            for i in 1..=8 {
                for j in 1..=8 {
                    let (m, u) = (i as f32 / 8.0, j as f32 / 8.0);
                    let mut n = vec![(mi[0], m)];
                    n.extend(ks.iter().map(|&k| (nhin[k], u)));
                    let x = do_(&n);
                    if x.0 > g {
                        (g, o) = (x.0, format!("({m:.3},{u:.3})"));
                    }
                    if x.2 > l {
                        (l, ol) = (x.2, format!("({m:.3},{u:.3})"));
                    }
                }
            }
            println!("  bên {b} nhắm × {ten}: giãn max {g:.3} ở {o}, lật max {l} ở {ol}");
            println!("DO mi_gian_nham_{ten}_{b}_x={g:.3} x");
            println!("DO mi_lat_nham_{ten}_{b}={l}");
        }
    }
}

