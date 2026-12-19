//! Gói sửa TOC-1.4: `KcLuoi` (cây hộp bao) trùng TỪNG BIT với vét cạn ở điểm gần mặt / sâu trong / xa
//! ngoài trên thân 20k tam giác, và đo tốc độ ba nhóm đó (release, `#[ignore]`).

use std::time::Instant;
use xuong_va_cham::gia::*;
use xuong_va_cham::kc_luoi::kc_vet_can;
use xuong_va_cham::kieu::*;

/// Ba nhóm điểm: gần mặt (đỉnh + lệch ≤ 3 cm), sâu trong (≤ 3 cm quanh trục thân), xa ngoài (1–2 m).
fn ba_nhom(dinh: &[Vec3], so: usize, seed: u64) -> [Vec<Vec3>; 3] {
    let mut r = XorShift::moi(seed);
    let gan = (0..so).map(|_| dinh[r.chi_so(dinh.len())] + r.vec3(Vec3::splat(-0.03), Vec3::splat(0.03))).collect();
    let sau = (0..so)
        .map(|_| {
            let (g, k) = (r.khoang(0.0, std::f32::consts::TAU), r.khoang(0.0, 0.03));
            Vec3::new(k * g.cos(), r.khoang(0.95, 1.45), k * g.sin())
        })
        .collect();
    let xa = (0..so)
        .map(|_| {
            let u = r.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::X);
            Vec3::new(0.0, 1.2, 0.0) + u * r.khoang(1.0, 2.0)
        })
        .collect();
    [gan, sau, xa]
}

fn bit(k: (f32, Vec3)) -> [u32; 4] {
    [k.0.to_bits(), k.1.x.to_bits(), k.1.y.to_bits(), k.1.z.to_bits()]
}

#[test]
fn than_20k_trung_bit_vet_can() {
    let (dinh, tam) = luoi_than_kin_gia();
    let kc = KcLuoi::moi(&dinh, &tam);
    for (ten, ps) in ["gần", "sâu", "xa"].iter().zip(ba_nhom(&dinh, 120, SEED ^ 0x20)) {
        for p in ps {
            assert_eq!(bit(kc.kc(p)), bit(kc_vet_can(&dinh, &tam, p)), "nhóm {ten}, p = {p}");
        }
    }
}

/// `cargo test -p xuong-va-cham --release --test toc_do_kc -- --ignored do_ --nocapture`
#[test]
#[ignore = "đo tốc độ: chạy tay --release -- --ignored --nocapture"]
fn do_ba_nhom_than_20k() {
    let (dinh, tam) = luoi_than_kin_gia();
    let t0 = Instant::now();
    let kc = KcLuoi::moi(&dinh, &tam);
    println!("dựng {:.2} ms", t0.elapsed().as_secs_f64() * 1e3);
    let mut ti_so = Vec::new();
    for (ten, ps) in ["gần mặt", "sâu trong", "xa ngoài"].iter().zip(ba_nhom(&dinh, 5000, SEED ^ 0x99)) {
        let t0 = Instant::now();
        let s1: f32 = ps.iter().map(|&p| kc.kc(p).0).sum();
        let ms = t0.elapsed().as_secs_f64() * 1e3 / ps.len() as f64;
        let m = 300;
        let t0 = Instant::now();
        let s2: f32 = ps[..m].iter().map(|&p| kc_vet_can(&dinh, &tam, p).0).sum();
        let ms_vc = t0.elapsed().as_secs_f64() * 1e3 / m as f64;
        let s3: f32 = ps[..m].iter().map(|&p| kc.kc(p).0).sum();
        assert_eq!(s2.to_bits(), s3.to_bits(), "{ten}: lệch vét cạn");
        println!("{ten}: cây {ms:.5} ms/truy vấn; vét cạn {ms_vc:.4} ms; tỉ số {:.1}× ({s1})", ms_vc / ms);
        ti_so.push(ms_vc / ms);
    }
    assert!(ti_so.iter().all(|&t| t >= 20.0), "tỉ số {ti_so:?}");
}
