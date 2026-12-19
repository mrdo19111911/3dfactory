//! DA-3.3 (the_tich.rs): thể tích kín + nắp quạt — trụ, hộp, cầu, bất biến, đáp án Python.

use super::chung::*;
use std::f64::consts::{PI, TAU};
use xuong_do_da::kieu::VungKhop;
use xuong_do_da::the_tich::*;
use xuong_kieu::kieu::*;

/// Trụ trục z tự dựng (khác gia.rs): `nap` bit0 = nắp đáy, bit1 = nắp trên. Pháp tuyến hướng ra.
fn tru(r: f64, h: f64, n: usize, nap: u8, m: DMat4) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = Vec::new();
    for z in [0.0, h] {
        for i in 0..n {
            let g = TAU * i as f64 / n as f64;
            d.push(DVec3::new(r * g.cos(), r * g.sin(), z));
        }
    }
    let (n32, c0, c1) = (n as u32, 2 * n as u32, 2 * n as u32 + 1);
    d.push(DVec3::ZERO);
    d.push(DVec3::new(0.0, 0.0, h));
    let mut t = Vec::new();
    for i in 0..n32 {
        let j = (i + 1) % n32;
        t.push([i, j, n32 + j]);
        t.push([i, n32 + j, n32 + i]);
        if nap & 1 != 0 {
            t.push([c0, j, i]);
        }
        if nap & 2 != 0 {
            t.push([c1, n32 + i, n32 + j]);
        }
    }
    (d.iter().map(|&p| m.transform_point3(p).as_vec3()).collect(), t)
}

fn v_dg(r: f64, h: f64, n: usize) -> f64 {
    0.5 * n as f64 * r * r * (TAU / n as f64).sin() * h
}

fn gop(a: (Vec<Vec3>, Vec<[u32; 3]>), b: (Vec<Vec3>, Vec<[u32; 3]>)) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let o = a.0.len() as u32;
    let (mut d, mut t) = a;
    d.extend(b.0);
    t.extend(b.1.iter().map(|x| x.map(|i| i + o)));
    (d, t)
}

#[test]
fn tru_kin_ho_nap_mot_nap() {
    for (r, h) in [(0.05, 0.3), (1.0, 0.02), (0.002, 2.0)] {
        for n in [8usize, 16, 64, 256] {
            for nap in 0..4u8 {
                let (d, t) = tru(r, h, n, nap, DMat4::IDENTITY);
                let v = the_tich_kin(&d, &t);
                let (dg, l_pi) = (v / v_dg(r, h, n) - 1.0, v / (PI * r * r * h) - 1.0);
                assert!(dg.abs() <= 2e-5, "r={r} h={h} n={n} nap={nap}: lệch đa giác {dg}");
                if n == 64 {
                    assert!(l_pi.abs() <= 0.005, "n=64 nap={nap}: lệch πr²h {l_pi}");
                }
            }
        }
    }
    let (d, t) = tru(0.05, 0.3, 64, 0, DMat4::IDENTITY);
    println!("trụ HỞ 64 phân đoạn: V = {:.6e}, πr²h = {:.6e}", the_tich_kin(&d, &t), PI * 0.05f64.powi(2) * 0.3);
}

#[test]
fn nhieu_vong_bien_tach_roi() {
    // hai ống hở cách xa nhau (4 vòng biên) + một trụ kín: tổng = cộng từng cái
    let a = tru(0.05, 0.3, 32, 0, DMat4::IDENTITY);
    let b = tru(0.03, 0.2, 24, 0, DMat4::from_translation(DVec3::new(1.0, 0.5, -0.3)));
    let c = tru(0.04, 0.1, 16, 3, DMat4::from_translation(DVec3::new(-1.0, 0.0, 0.7)));
    let tong = v_dg(0.05, 0.3, 32) + v_dg(0.03, 0.2, 24) + v_dg(0.04, 0.1, 16);
    let (d, t) = gop(gop(a, b), c);
    let v = the_tich_kin(&d, &t);
    println!("3 mảnh rời: đo {v:.6e}, mong {tong:.6e}");
    assert!((v / tong - 1.0).abs() < 1e-4);
}

#[test]
fn bat_bien_tinh_tien_xoay_dao_chieu() {
    let (r, h, n) = (0.05, 0.3, 64);
    let goc = tru(r, h, n, 0, DMat4::IDENTITY);
    let v0 = the_tich_kin(&goc.0, &goc.1);
    for hat in 1..=8u64 {
        let m = cung_ngau(hat, 10.0);
        let (d, t) = tru(r, h, n, 0, m);
        let v = the_tich_kin(&d, &t);
        assert!((v / v0 - 1.0).abs() < 1e-3, "hạt {hat}: {}", v / v0 - 1.0);
    }
    // đảo chiều mọi tam giác: kín → co_dau đổi dấu, kin không đổi
    let k = tru(r, h, n, 3, DMat4::IDENTITY);
    let dao: Vec<[u32; 3]> = k.1.iter().map(|t| [t[0], t[2], t[1]]).collect();
    let (a, b) = (the_tich_co_dau(&k.0, &k.1), the_tich_co_dau(&k.0, &dao));
    assert!(a > 0.0 && (a + b).abs() < 1e-9 * a, "{a} {b}");
    assert!((the_tich_kin(&k.0, &dao) / the_tich_kin(&k.0, &k.1) - 1.0).abs() < 1e-9);
    // co giãn đều ×s → ×s³ (dựng lại ở f64 rồi ép f32)
    for s in [0.5f64, 2.0, 7.0] {
        let (d, t) = tru(r * s, h * s, n, 0, DMat4::IDENTITY);
        assert!((the_tich_kin(&d, &t) / (v0 * s.powi(3)) - 1.0).abs() < 1e-5);
    }
}

#[test]
fn hop_cau_nua_cau() {
    // hộp 0,3×0,2×0,1 (12 tam giác) lệch gốc
    let (a, b, c) = (0.3f32, 0.2f32, 0.1f32);
    let d: Vec<Vec3> = (0..8u32).map(|k| Vec3::new(1.0 + a * (k & 1) as f32, -2.0 + b * ((k >> 1) & 1) as f32, 0.5 + c * (k >> 2) as f32)).collect();
    let t = vec![[0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4], [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5]];
    let v = the_tich_kin(&d, &t);
    assert!((v / (a as f64 * b as f64 * c as f64) - 1.0).abs() < 1e-5);
    // thiếu nắp trên (bỏ 2 tam giác) vẫn ra hộp
    let v_ho = the_tich_kin(&d, &t[..2].iter().chain(&t[4..]).copied().collect::<Vec<_>>());
    assert!((v_ho / v - 1.0).abs() < 1e-5, "hộp hở {v_ho} vs {v}");
    // cầu UV r = 0,1: kín và nửa cầu hở (nắp quạt ở xích đạo)
    let (nk, nv, r) = (64u32, 32u32, 0.1f64);
    let mut dd = Vec::new();
    for j in 1..nv {
        let phi = PI * j as f64 / nv as f64;
        for i in 0..nk {
            let th = TAU * i as f64 / nk as f64;
            dd.push(DVec3::new(r * phi.sin() * th.cos(), r * phi.sin() * th.sin(), r * phi.cos()).as_vec3());
        }
    }
    let (nor, sou) = (dd.len() as u32, dd.len() as u32 + 1);
    dd.extend([Vec3::new(0.0, 0.0, r as f32), Vec3::new(0.0, 0.0, -r as f32)]);
    let mut tt = Vec::new();
    for i in 0..nk {
        let i2 = (i + 1) % nk;
        tt.push([nor, i, i2]);
        for j in 0..nv - 2 {
            let (p, q) = (j * nk, (j + 1) * nk);
            tt.push([p + i, q + i, q + i2]);
            tt.push([p + i, q + i2, p + i2]);
        }
        let l = (nv - 2) * nk;
        tt.push([sou, l + i2, l + i]);
    }
    let vc = the_tich_kin(&dd, &tt);
    let ly_thuyet = 4.0 / 3.0 * PI * r.powi(3);
    println!("cầu UV 64x32: {vc:.6e} vs 4/3πr³ {ly_thuyet:.6e} ({:+.3e})", vc / ly_thuyet - 1.0);
    assert!(vc < ly_thuyet && (vc / ly_thuyet - 1.0).abs() < 0.01);
    assert!(the_tich_co_dau(&dd, &tt) > 0.0, "cầu hướng ra phải dương");
    // nửa trên z ≥ 0 (j ≤ nv/2 - 1 vòng + cực): xích đạo là vòng j = 16 (phi = π/2)
    let nua: Vec<[u32; 3]> = tt.iter().filter(|x| x.iter().all(|&i| i == nor || (i < nor && (i / nk) < 16))).copied().collect();
    let vn = the_tich_kin(&dd, &nua);
    println!("nửa cầu hở: {vn:.6e} (nửa của kín {:.6e})", vc / 2.0);
    assert!((vn / (vc / 2.0) - 1.0).abs() < 1e-4);
}

#[test]
fn rong_va_thoai_hoa_khong_panic() {
    assert_eq!(the_tich_kin(&[], &[]), 0.0);
    assert_eq!(the_tich_co_dau(&[], &[]), 0.0);
    let d = vec![Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::X];
    assert!(the_tich_kin(&d, &[[0, 1, 2]]).abs() < 1e-30);
    assert!(the_tich_kin(&d, &[[0, 1, 2], [1, 2, 3]]).is_finite());
    assert!(canh_bien(&[]).is_empty() && vong_bien(&[]).is_empty());
}

#[test]
fn vang_tat_ti_le_the_tich() {
    let (mut dem, mut lon) = (0, 0.0f64);
    let mut loi = String::new();
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let nv = nhan_vat(&v, "tat");
        let moi = v.vec3("vao.tat.dinh_moi").unwrap();
        for g in ten_theo(&v, "vao.vung.", ".tat.xuong") {
            let k = |s: &str| format!("vao.vung.{g}.tat.{s}");
            let vung = VungKhop { xuong: so(&v, &k("xuong")) as usize, tu: so(&v, &k("tu")) as f32, den: so(&v, &k("den")) as f32 };
            let vang = so(&v, &format!("ra.tat.vung.{g}.V"));
            let ra = ti_le_the_tich_f64(&nv, &moi, &vung);
            let l = (ra / vang - 1.0).abs();
            dem += 1;
            if l > lon {
                (lon, loi) = (l, format!("{ca}/{g}: {ra:.8} vs {vang:.8}"));
            }
            // tự đo lại từ tập tam giác vàng
            let tam: Vec<[u32; 3]> = u32s(&v, &k("tam")).iter().map(|&q| nv.tam[q as usize]).collect();
            let tl2 = the_tich_kin(&moi, &tam) / the_tich_kin(&nv.dinh, &tam);
            assert!((tl2 / vang - 1.0).abs() <= 1e-4, "{ca}/{g}: tự đo {tl2} vs {vang}");
        }
    }
    println!("DA-3.3 vàng TẮT: {dem} vùng, lệch tương đối lớn nhất {lon:.3e} ({loi})");
    assert!(dem >= 20 && lon <= 1e-4, "{lon} {loi}");
}

