//! KIỂM ĐỘC LẬP DA-3.1: tự dựng lưới (không dùng gia.rs) rồi đo bằng `the_tich_co_dau`; tự đếm lại dữ liệu giả.

use std::collections::HashMap;
use std::f64::consts::PI;
use xuong_do_da::{gia, the_tich::*};
use xuong_kieu::kieu::*;

/// Trụ kín trục z (khác gia.rs: trục z, nắp tách đỉnh, chia nắp bằng tâm), xoay/dời bằng `m`.
fn tru_rieng(r: f64, h: f64, n: usize, m: DMat4) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for z in [0.0, h] {
        for i in 0..n {
            let g = 2.0 * PI * i as f64 / n as f64;
            d.push(DVec3::new(r * g.cos(), r * g.sin(), z));
        }
    }
    d.push(DVec3::ZERO);
    d.push(DVec3::new(0.0, 0.0, h));
    let n = n as u32;
    let mut t = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        t.push([i, j, n + j]);
        t.push([i, n + j, n + i]);
        t.push([2 * n, j, i]);
        t.push([2 * n + 1, n + i, n + j]);
    }
    (d.iter().map(|&p| m.transform_point3(p).as_vec3()).collect(), t)
}

fn v_da_giac(r: f64, h: f64, n: usize) -> f64 {
    0.5 * n as f64 * r * r * (2.0 * PI / n as f64).sin() * h
}

#[test]
fn a_tru_rieng() {
    let xoay = DMat4::from_quat(DQuat::from_axis_angle(DVec3::new(0.3, -0.8, 0.5).normalize(), 2.3));
    let xa = DMat4::from_translation(DVec3::new(100.0, -100.0, 100.0)) * xoay;
    for (r, h) in [(0.05, 0.3), (1.0, 0.01), (0.002, 2.0)] {
        for n in [8usize, 16, 64, 256] {
            for (ten, m) in [("goc", DMat4::IDENTITY), ("xoay", xoay), ("xa100m", xa)] {
                let (d, t) = tru_rieng(r, h, n, m);
                let v = the_tich_co_dau(&d, &t);
                let l_pi = v / (PI * r * r * h) - 1.0;
                let l_dg = v / v_da_giac(r, h, n) - 1.0;
                println!("r={r} h={h} n={n} {ten}: lech_pi={:+.4e} lech_dagiac={:+.3e}", l_pi, l_dg);
                assert!(v > 0.0);
                if n == 64 {
                    assert!(l_pi.abs() <= 0.005, "lệch πr²h {l_pi}");
                }
                if ten != "xa100m" {
                    assert!(l_dg.abs() <= 1e-5, "lệch đa giác {l_dg}");
                }
            }
        }
    }
}

#[test]
fn b_hop_tu_dien_cau() {
    // hộp 0,3×0,2×0,1 lệch gốc: 8 đỉnh, 12 tam giác
    let (a, b, c) = (0.3f32, 0.2f32, 0.1f32);
    let o = Vec3::new(2.0, -1.0, 0.5);
    let d: Vec<Vec3> = (0..8)
        .map(|k| o + Vec3::new(a * (k & 1) as f32, b * ((k >> 1) & 1) as f32, c * ((k >> 2) & 1) as f32))
        .collect();
    let t = vec![
        [0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4],
        [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5],
    ];
    let v = the_tich_co_dau(&d, &t);
    println!("hop: {v:.9e} vs {:.9e}", (a * b * c) as f64);
    assert!((v / (a as f64 * b as f64 * c as f64) - 1.0).abs() < 1e-5);
    // tứ diện góc vuông cạnh 1 → 1/6
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    let t = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let v = the_tich_co_dau(&d, &t);
    assert!((v - 1.0 / 6.0).abs() < 1e-7, "{v}");
    // cầu UV (64 kinh × 32 vĩ, r = 0,1): hội tụ về 4/3πr³
    let (r, nk, nv) = (0.1f64, 64u32, 32u32);
    let mut d = vec![Vec3::new(0.0, r as f32, 0.0), Vec3::new(0.0, -r as f32, 0.0)];
    for a in 1..nv {
        let th = PI * a as f64 / nv as f64;
        for b in 0..nk {
            let ph = 2.0 * PI * b as f64 / nk as f64;
            d.push(DVec3::new(r * th.sin() * ph.cos(), r * th.cos(), r * th.sin() * ph.sin()).as_vec3());
        }
    }
    let id = |a: u32, b: u32| 2 + (a - 1) * nk + b % nk;
    let mut t = Vec::new();
    for b in 0..nk {
        t.push([0, id(1, b + 1), id(1, b)]);
        t.push([1, id(nv - 1, b), id(nv - 1, b + 1)]);
        for a in 1..nv - 1 {
            t.push([id(a, b), id(a, b + 1), id(a + 1, b + 1)]);
            t.push([id(a, b), id(a + 1, b + 1), id(a + 1, b)]);
        }
    }
    let v = the_tich_co_dau(&d, &t);
    let l = v / (4.0 / 3.0 * PI * r.powi(3)) - 1.0;
    println!("cau 64x32: lech {l:+.4e}");
    assert!(v > 0.0 && l < 0.0 && l > -0.02);
}

/// Kín: mỗi cạnh có hướng xuất hiện đúng 1 lần và cạnh ngược cũng đúng 1 lần.
fn kin_dung_chieu(t: &[[u32; 3]]) -> bool {
    let mut dem: HashMap<(u32, u32), u32> = HashMap::new();
    for x in t {
        for k in 0..3 {
            *dem.entry((x[k], x[(k + 1) % 3])).or_default() += 1;
        }
    }
    dem.iter().all(|(&(a, b), &c)| c == 1 && dem.get(&(b, a)) == Some(&1))
}

#[test]
fn c_tru_kin_gia_kin_va_huong_ra() {
    for n in [3usize, 8, 64] {
        let (d, t) = gia::tru_kin(0.05, 0.3, n);
        assert!(kin_dung_chieu(&t), "n={n} không kín");
        let tam_y = Vec3::new(0.0, 0.15, 0.0);
        for x in &t {
            let [a, b, c] = x.map(|i| d[i as usize]);
            let pt = (b - a).cross(c - a);
            assert!(pt.dot((a + b + c) / 3.0 - tam_y) > 0.0, "pháp tuyến hướng vào");
        }
    }
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    assert!(kin_dung_chieu(&o.tam));
}

/// Tam giác–tam giác cắt nhau: cách riêng — giao đoạn thẳng với mặt phẳng + kiểm trong bằng toạ độ trọng tâm.
fn doan_trong(p: DVec3, q: DVec3, t: [DVec3; 3]) -> bool {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let (sp, sq) = (n.dot(p - t[0]), n.dot(q - t[0]));
    if sp * sq >= 0.0 {
        return false;
    }
    let x = p + (q - p) * (sp / (sp - sq));
    (0..3).all(|k| (t[(k + 1) % 3] - t[k]).cross(x - t[k]).dot(n) > 0.0)
}

fn dem_cap(d: &[Vec3], t: &[[u32; 3]], bo_chung: bool) -> usize {
    let g = |k: usize| t[k].map(|i| d[i as usize].as_dvec3());
    let mut s = 0;
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            if bo_chung && t[i].iter().any(|a| t[j].contains(a)) {
                continue;
            }
            let (a, b) = (g(i), g(j));
            let c = (0..3).any(|k| doan_trong(a[k], a[(k + 1) % 3], b))
                || (0..3).any(|k| doan_trong(b[k], b[(k + 1) % 3], a));
            s += c as usize;
        }
    }
    s
}

#[test]
fn d_du_lieu_gia_dem_lai() {
    let (d, t) = gia::bo_xuyen();
    assert_eq!(dem_cap(&d, &t, true), gia::SO_CAP_XUYEN);
    assert_eq!(dem_cap(&d, &t, false), gia::SO_CAP_XUYEN + 1);
    let (nghi, moi, t) = gia::bo_lat();
    let n = |d: &[Vec3], x: &[u32; 3]| (d[x[1] as usize] - d[x[0] as usize]).cross(d[x[2] as usize] - d[x[0] as usize]);
    let lat: Vec<usize> = (0..t.len()).filter(|&k| n(&nghi, &t[k]).dot(n(&moi, &t[k])) < 0.0).collect();
    assert_eq!((lat.len(), t.len()), (gia::SO_TAM_LAT, gia::SO_TAM_BO_LAT));
    assert_eq!(lat, vec![1, 4, 6]);
    let l = gia::luoi_doi_xung_lech();
    // gương tự tìm bằng toạ độ (không dùng l.doi), dung sai 1e-5
    let mut lech_max = 0.0f32;
    for (i, p) in l.dinh.iter().enumerate() {
        let gu = Vec3::new(-p.x, p.y, p.z);
        let j = (0..l.dinh.len()).min_by(|&a, &b| {
            let da = (l.dinh[a] - gu).length();
            da.partial_cmp(&(l.dinh[b] - gu).length()).unwrap()
        });
        let j = j.unwrap();
        assert_eq!(j as u32, l.doi[i]);
        lech_max = lech_max.max((l.dinh[j] - gu).length());
    }
    println!("doi xung: lech max = {:.6} mm", lech_max * 1000.0);
    assert!((lech_max - gia::LECH_CAI_SAN).abs() < 1e-6);
}

#[test]
fn e_ong_gap() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let mut dung_yen = 0;
    for (a, b) in o.nghi.iter().zip(&o.gap) {
        if a.y > 1e-7 {
            assert!((*b - Vec3::new(a.x, -a.z, a.y)).length() < 1e-7);
        } else {
            assert_eq!(a, b);
            dung_yen += (a.y.abs() < 1e-7) as usize;
        }
    }
    assert_eq!(dung_yen, 48, "vòng y = 0 phải đứng yên");
    let (v0, v1) = (the_tich_co_dau(&o.nghi, &o.tam), the_tich_co_dau(&o.gap, &o.tam));
    let n = |d: &[Vec3], x: &[u32; 3]| (d[x[1] as usize] - d[x[0] as usize]).cross(d[x[2] as usize] - d[x[0] as usize]);
    let lat = o.tam.iter().filter(|x| n(&o.nghi, x).dot(n(&o.gap, x)) < 0.0).count();
    let xuyen = dem_cap(&o.gap, &o.tam, true);
    let xuyen0 = dem_cap(&o.nghi, &o.tam, true);
    println!("ong gap: V1/V0 = {:.4}, lat (R = I) = {lat}, xuyen nghi = {xuyen0}, xuyen gap = {xuyen}", v1 / v0);
}
