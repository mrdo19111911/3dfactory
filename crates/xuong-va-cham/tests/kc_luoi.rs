//! TOC-1.4: lưới băm + khoảng cách có dấu tới lưới kín (so vét cạn, so giải tích cầu, lặp lại bit, suy biến).

use std::time::Instant;
use xuong_va_cham::gia::*;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, kc_vet_can};
use xuong_va_cham::kieu::*;

/// Điểm thử: nửa gần mặt (đỉnh ngẫu nhiên + lệch ≤ `sat`), nửa rải trong hộp bao nới `noi`.
fn diem_thu(dinh: &[Vec3], so: usize, sat: f32, noi: f32, seed: u64) -> Vec<Vec3> {
    let mut r = XorShift::moi(seed);
    let (lo, hi) = dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(l, h), &p| (l.min(p), h.max(p)));
    (0..so)
        .map(|i| {
            if i % 2 == 0 {
                dinh[r.chi_so(dinh.len())] + r.vec3(Vec3::splat(-sat), Vec3::splat(sat))
            } else {
                r.vec3(lo - noi, hi + noi)
            }
        })
        .collect()
}

#[test]
fn luoi_bam_chua_moi_tam_giac_tang_dan() {
    let (dinh, tam) = luoi_cau_gia(0.1, Vec3::ZERO);
    let b = LuoiBam::dung(&dinh, &tam, 0.0);
    let n = b.so_o();
    let mut thay = vec![false; tam.len()];
    for z in 0..n[2] as i32 {
        for y in 0..n[1] as i32 {
            for x in 0..n[0] as i32 {
                let ds = b.tam_trong_o([x, y, z]);
                assert!(ds.windows(2).all(|w| w[0] < w[1]));
                ds.iter().for_each(|&t| thay[t as usize] = true);
            }
        }
    }
    assert!(thay.iter().all(|&t| t));
    assert!(b.tam_trong_o([-1, 0, 0]).is_empty() && b.tam_trong_o([0, n[1] as i32, 0]).is_empty());
    // Ô chứa mỗi đỉnh có tam giác chứa đỉnh đó.
    let t0 = tam[7];
    assert!(b.tam_trong_o(b.o_cua(dinh[t0[0] as usize])).contains(&7));
    assert!(LuoiBam::dung(&[], &[], 0.0).tam_trong_o([0, 0, 0]).is_empty());
}

#[test]
fn diem_gan_tam_giac_cac_vung() {
    let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Y);
    assert_eq!(diem_gan_tam_giac(Vec3::new(-1.0, -1.0, 0.5), a, b, c), (a, Vec3::X));
    let (q, w) = diem_gan_tam_giac(Vec3::new(0.5, -1.0, 0.0), a, b, c);
    assert_eq!((q, w), (Vec3::new(0.5, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.0)));
    let (q, w) = diem_gan_tam_giac(Vec3::new(0.2, 0.3, 2.0), a, b, c);
    assert!((q - Vec3::new(0.2, 0.3, 0.0)).length() < 1e-6 && (w.x + w.y + w.z - 1.0).abs() < 1e-6);
}

#[test]
fn so_vet_can_1e4_diem() {
    // Thân trụ 4096 tam giác, nắp phẳng (có cạnh/đỉnh sắc → thử đủ pseudo-normal mặt/cạnh/đỉnh).
    let ThanGia { dinh, tam, .. } = than_tru_gia();
    let kc = KcLuoi::moi(&dinh, &tam);
    let ps = diem_thu(&dinh, 10_000, 0.02, 0.05, SEED);
    let (mut lech, mut sai_dau) = (0.0f32, 0);
    for &p in &ps {
        let (d, n) = kc.kc(p);
        let (dv, _) = kc_vet_can(&dinh, &tam, p);
        lech = lech.max((d - dv).abs());
        if (d < 0.0) != (dv < 0.0) {
            sai_dau += 1;
        }
        assert!(d.is_finite() && (n.length() - 1.0).abs() < 1e-4);
    }
    println!("so vét cạn: lệch max {lech:e} m, sai dấu {sai_dau}/{}", ps.len());
    assert!(lech < 1e-5 && sai_dau == 0, "lệch {lech}, sai dấu {sai_dau}");
}

/// Dấu đúng theo hình học thật: thân tròn xoay (trong ⇔ bán kính nhỏ hơn vòng nội suy), điểm cách mặt > 2 mm.
#[test]
fn dau_than_dung_hinh_hoc() {
    let (dinh, tam) = luoi_than_kin_gia();
    let kc = KcLuoi::moi(&dinh, &tam);
    for p in diem_thu(&dinh, 4000, 0.02, 0.05, SEED ^ 7) {
        let (d, _) = kc.kc(p);
        if p.y > 0.9 && p.y < 1.5 && d.abs() > 2e-3 {
            let t = (p.y - 0.9) / 0.6;
            let rho = 0.12 + 0.02 * (std::f32::consts::PI * t).sin();
            let trong = (p.x * p.x + p.z * p.z).sqrt() < rho;
            assert_eq!(d < 0.0, trong, "p = {p}, d = {d}");
        }
    }
}

#[test]
fn cau_so_giai_tich() {
    let (r, c) = (0.1f32, Vec3::new(0.2, 1.0, -0.1));
    let (dinh, tam) = luoi_cau_gia(r, c);
    let kc = KcLuoi::moi(&dinh, &tam);
    let mut rd = XorShift::moi(SEED ^ 3);
    let (mut lech, mut xet) = (0.0f32, 0);
    for _ in 0..10_000 {
        let p = rd.vec3(c - 0.25, c + 0.25);
        let gt = (p - c).length() - r;
        let (d, n) = kc.kc(p);
        lech = lech.max((d - gt).abs());
        if gt.abs() > 1e-3 {
            xet += 1;
            assert_eq!(d < 0.0, gt < 0.0, "p = {p}, d = {d}, gt = {gt}");
            assert!(n.dot((p - c).normalize()) > 0.9);
        }
    }
    println!("cầu: lệch giải tích max {:.4} mm, xét dấu {xet} điểm", lech * 1e3);
    assert!(lech < 1e-3);
}

#[test]
fn lap_lai_bit_va_diem_xa() {
    let (dinh, tam) = luoi_cau_gia(0.1, Vec3::ZERO);
    let (k1, k2) = (KcLuoi::moi(&dinh, &tam), KcLuoi::moi(&dinh, &tam));
    assert_eq!(k1, k2);
    for p in diem_thu(&dinh, 2000, 0.01, 2.0, 11) {
        let (a, b) = (k1.kc(p), k2.kc(p));
        assert_eq!((a.0.to_bits(), a.1.to_array().map(f32::to_bits)), (b.0.to_bits(), b.1.to_array().map(f32::to_bits)));
        assert_eq!(a.0.to_bits(), kc_vet_can(&dinh, &tam, p).0.to_bits(), "p = {p}");
    }
    let (q, t) = k1.diem_gan(Vec3::new(0.0, 5.0, 0.0));
    assert!((q - Vec3::new(0.0, 0.1, 0.0)).length() < 1e-6 && (t as usize) < tam.len());
}

#[test]
fn suy_bien_khong_nan_va_rong() {
    let (mut dinh, mut tam) = luoi_cau_gia(0.1, Vec3::ZERO);
    let n = dinh.len() as u32;
    dinh.push(Vec3::new(0.3, 0.0, 0.0));
    dinh.push(Vec3::new(0.4, 0.0, 0.0));
    tam.extend([[0, 0, 0], [n, n, n + 1], [n, n + 1, n + 1], [1, 2, 1]]);
    let kc = KcLuoi::moi(&dinh, &tam);
    for p in diem_thu(&dinh, 3000, 0.05, 0.2, 5) {
        let (d, v) = kc.kc(p);
        assert!(d.is_finite() && v.is_finite(), "p = {p}");
    }
    let (q, w) = diem_gan_tam_giac(Vec3::ONE, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    assert!(q.is_finite() && w.is_finite());
    let rong = KcLuoi::moi(&[], &[]);
    assert_eq!((rong.kc(Vec3::ONE), rong.diem_gan(Vec3::ONE)), ((KC_XA, Vec3::Y), (Vec3::ONE, u32::MAX)));
}

/// Đo tốc độ (release): `cargo test -p xuong-va-cham --release --test kc_luoi -- --ignored do_ --nocapture`.
#[test]
#[ignore = "đo tốc độ: chạy tay --release -- --ignored --nocapture"]
fn do_toc_do_than_20k() {
    let (dinh, tam) = luoi_than_kin_gia();
    let t0 = Instant::now();
    let kc = KcLuoi::moi(&dinh, &tam);
    let ms_dung = t0.elapsed().as_secs_f64() * 1e3;
    let ps = diem_thu(&dinh, 20_000, 0.03, 0.03, SEED ^ 99);
    let t0 = Instant::now();
    let s1: f32 = ps.iter().map(|&p| kc.kc(p).0).sum();
    let ms_luoi = t0.elapsed().as_secs_f64() * 1e3 / ps.len() as f64;
    let m = 500;
    let t0 = Instant::now();
    let s2: f32 = ps[..m].iter().map(|&p| kc_vet_can(&dinh, &tam, p).0).sum();
    let ms_vc = t0.elapsed().as_secs_f64() * 1e3 / m as f64;
    let ti_so = ms_vc / ms_luoi;
    println!("dựng {ms_dung:.2} ms; lưới {:.5} ms/truy vấn; vét cạn {ms_vc:.4} ms/truy vấn; tỉ số {ti_so:.1}× ({s1} {s2})", ms_luoi);
    assert!(ti_so >= 20.0, "tỉ số {ti_so}");
}
