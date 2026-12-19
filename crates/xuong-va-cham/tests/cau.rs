//! TOC-1.1: đẩy khỏi cầu — 10⁵ điểm seed cố định, điểm ngoài giữ nguyên bit, điểm trùng tâm không NaN.

use xuong_va_cham::cau::{day_khoi_cau, kc_cau};
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;

fn bit(p: Vec3) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

#[test]
fn day_1e5_diem_ra_ngoai() {
    let mut rng = XorShift::moi(SEED);
    let (mut lech_min, mut so_ngoai) = (f32::MAX, 0u32);
    for i in 0..100_000 {
        // Cầu thay đổi mỗi 1000 điểm (gồm cả cau_gia ở lô đầu), điểm trong hộp ±1.5(r + r_hat) quanh tâm.
        let c = if i < 1000 {
            cau_gia()
        } else {
            let tam = rng.vec3(Vec3::splat(-2.0), Vec3::splat(2.0));
            Cau { xuong: 0, tam, r: rng.khoang(0.005, 0.3) }
        };
        let r_hat = rng.khoang(0.0, 0.05);
        let muc = c.r + r_hat;
        let p = c.tam + rng.vec3(Vec3::splat(-1.5 * muc), Vec3::splat(1.5 * muc));
        let q = day_khoi_cau(p, r_hat, &c);
        assert!(q.is_finite());
        let l = (q - c.tam).length();
        assert!(l >= muc - 1e-6, "điểm {i}: |q−c| = {l} < {muc}");
        lech_min = lech_min.min(l - muc);
        if (p - c.tam).length() >= muc {
            so_ngoai += 1;
            assert_eq!(bit(q), bit(p), "điểm ngoài {i} bị đổi");
        }
    }
    assert!(so_ngoai > 10_000 && so_ngoai < 90_000, "phân bố lệch: {so_ngoai}");
    println!("TOC-1.1: min(|q−c| − (r+r_hat)) = {lech_min:e}; số điểm ngoài = {so_ngoai}");
}

#[test]
fn trung_tam_day_theo_y() {
    let c = cau_gia();
    let q = day_khoi_cau(c.tam, 0.01, &c);
    assert!(q.is_finite());
    assert!((q - (c.tam + Vec3::Y * 0.09)).length() < 1e-6, "{q:?}");
    let (k, n) = kc_cau(c.tam, &c);
    assert_eq!(n, Vec3::Y);
    assert!((k + c.r).abs() < 1e-7);
}

#[test]
fn kc_co_dau_va_phap_tuyen() {
    let c = cau_gia();
    let (k, n) = kc_cau(c.tam + Vec3::new(0.3, 0.0, 0.4), &c);
    assert!((k - (0.5 - 0.08)).abs() < 1e-6);
    assert!((n - Vec3::new(0.6, 0.0, 0.8)).length() < 1e-6);
    let (k, n) = kc_cau(c.tam + Vec3::new(0.0, 0.0, -0.02), &c);
    assert!((k + 0.06).abs() < 1e-6 && (n - Vec3::NEG_Z).length() < 1e-6);
    assert_eq!(c.kc(c.tam + Vec3::X), kc_cau(c.tam + Vec3::X, &c));
}
