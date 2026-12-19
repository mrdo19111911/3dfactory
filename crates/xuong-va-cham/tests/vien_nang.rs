//! TOC-1.2: đẩy khỏi viên nang — 10⁵ điểm seed cố định (gồm vùng hai đầu mút), viên nang suy biến a = b,
//! điểm nằm trên trục không NaN.

use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;
use xuong_va_cham::vien_nang::{day_khoi_vien_nang, diem_gan_doan, kc_vien_nang};

fn bit(p: Vec3) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

/// Khoảng cách tới đoạn tính độc lập (lấy mẫu dày + kẹp) để đối chiếu `diem_gan_doan`.
fn kc_doan_tham(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    (0..=2000).map(|i| (p - a.lerp(b, i as f32 / 2000.0)).length()).fold(f32::MAX, f32::min)
}

fn vien_nang_ngau(rng: &mut XorShift, i: u32) -> VienNang {
    if i < 1000 {
        return vien_nang_gia();
    }
    let a = rng.vec3(Vec3::splat(-2.0), Vec3::splat(2.0));
    // 10% viên nang suy biến a = b.
    let b = if i % 10 == 0 { a } else { a + rng.vec3(Vec3::splat(-0.4), Vec3::splat(0.4)) };
    VienNang { xuong: 0, a, b, r: rng.khoang(0.005, 0.2) }
}

#[test]
fn day_1e5_diem_ra_ngoai() {
    let mut rng = XorShift::moi(SEED ^ 0x12);
    let (mut lech_min, mut so_ngoai, mut so_dau_mut) = (f32::MAX, 0u32, 0u32);
    for i in 0..100_000u32 {
        let v = vien_nang_ngau(&mut rng, i);
        let r_hat = rng.khoang(0.0, 0.05);
        let muc = v.r + r_hat;
        // Điểm quanh đoạn kéo dài 1.5 lần mỗi phía → có vùng hai đầu mút.
        let t = rng.khoang(-0.5, 1.5);
        let p = v.a.lerp(v.b, t) + rng.vec3(Vec3::splat(-1.5 * muc), Vec3::splat(1.5 * muc));
        if !(0.0..=1.0).contains(&t) {
            so_dau_mut += 1;
        }
        let q = day_khoi_vien_nang(p, r_hat, &v);
        assert!(q.is_finite());
        let l = (q - diem_gan_doan(q, v.a, v.b)).length();
        assert!(l >= muc - 1e-6, "điểm {i}: kc = {l} < {muc}");
        lech_min = lech_min.min(l - muc);
        if (p - diem_gan_doan(p, v.a, v.b)).length() >= muc {
            so_ngoai += 1;
            assert_eq!(bit(q), bit(p), "điểm ngoài {i} bị đổi");
        }
    }
    assert!(so_dau_mut > 30_000 && so_ngoai > 10_000);
    println!("TOC-1.2: min(kc − (r+r_hat)) = {lech_min:e}; ngoài = {so_ngoai}; vùng đầu mút = {so_dau_mut}");
}

#[test]
fn diem_gan_doan_dung() {
    let mut rng = XorShift::moi(SEED ^ 0x34);
    for _ in 0..200 {
        let a = rng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0));
        let b = rng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0));
        let p = rng.vec3(Vec3::splat(-2.0), Vec3::splat(2.0));
        let l = (p - diem_gan_doan(p, a, b)).length();
        assert!((l - kc_doan_tham(p, a, b)).abs() < 2e-3 && l <= kc_doan_tham(p, a, b) + 1e-6);
    }
    let a = Vec3::new(0.1, 0.2, 0.3);
    assert_eq!(diem_gan_doan(Vec3::ONE, a, a), a);
}

#[test]
fn tren_truc_va_suy_bien_khong_nan() {
    let v = vien_nang_gia();
    // Trên trục giữa đoạn, đúng hai đầu mút, và trục song song Y (hướng dự phòng +Y nằm dọc trục).
    for p in [Vec3::new(0.0, 0.1, 0.0), v.a, v.b] {
        let q = day_khoi_vien_nang(p, 0.01, &v);
        assert!(q.is_finite());
        assert!((q - diem_gan_doan(q, v.a, v.b)).length() >= 0.06 - 1e-6, "{p:?} → {q:?}");
        let (k, n) = kc_vien_nang(p, &v);
        assert!(k.is_finite() && n == Vec3::Y && (k + v.r).abs() < 1e-7);
    }
    // Suy biến a = b: hành xử như cầu.
    let c = Cau { xuong: 0, tam: Vec3::new(0.0, 1.0, 0.0), r: 0.07 };
    let vs = VienNang { xuong: 0, a: c.tam, b: c.tam, r: c.r };
    let q = day_khoi_vien_nang(c.tam, 0.0, &vs);
    assert!((q - (c.tam + Vec3::Y * 0.07)).length() < 1e-6);
    let mut rng = XorShift::moi(SEED ^ 0x56);
    for _ in 0..1000 {
        let p = c.tam + rng.vec3(Vec3::splat(-0.2), Vec3::splat(0.2));
        assert_eq!(kc_vien_nang(p, &vs), xuong_va_cham::cau::kc_cau(p, &c));
        assert_eq!(bit(day_khoi_vien_nang(p, 0.01, &vs)), bit(xuong_va_cham::cau::day_khoi_cau(p, 0.01, &c)));
    }
    assert_eq!(vs.kc(Vec3::ZERO), kc_vien_nang(Vec3::ZERO, &vs));
}

/// Khoảng cách điểm–đoạn tính ở f64 (độc lập với thư viện).
fn kc_doan_f64(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let f = |v: Vec3| [v.x as f64, v.y as f64, v.z as f64];
    let (p, a, b) = (f(p), f(a), f(b));
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let l2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if l2 > 0.0 { ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let d = [ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// Dời từng toạ độ k ulp (k ∈ [−4, 4]).
fn lech_ulp(p: Vec3, rng: &mut XorShift) -> Vec3 {
    let mut d = |x: f32| {
        let k = rng.chi_so(9) as i32 - 4;
        let bt = x.to_bits() as i32;
        if x == 0.0 { f32::from_bits(k.unsigned_abs()) * k.signum() as f32 } else { f32::from_bits((bt + k) as u32) }
    };
    Vec3::new(d(p.x), d(p.y), d(p.z))
}

/// Ca hồi quy (trượt vòng 1): p đúng tại a, b, trên trục, và lệch vài ulp quanh đó; trục hướng bất kỳ,
/// tâm xa gốc tới 2 m, dài 0…0.5 m. Khoảng cách tới ĐOẠN (f64) sau đẩy ≥ r + r_hat − 1e-6.
#[test]
fn dau_mut_va_truc_lech_ulp() {
    let mut rng = XorShift::moi(SEED ^ 0xF0);
    let mut min_ca = [f64::MAX; 3]; // [đầu a, đầu b, trên trục]
    for i in 0..6000 {
        let tam = rng.vec3(Vec3::splat(-2.0), Vec3::splat(2.0));
        let huong = rng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or_zero();
        let dai = if i % 50 == 0 { 0.0 } else { rng.khoang(0.0, 0.5) };
        let v = VienNang { xuong: 0, a: tam - huong * (0.5 * dai), b: tam + huong * (0.5 * dai), r: rng.khoang(0.005, 0.2) };
        let r_hat = rng.khoang(0.0, 0.05);
        let muc = (v.r + r_hat) as f64;
        let giua = v.a.lerp(v.b, rng.f32());
        for (ca, goc) in [v.a, v.b, giua].into_iter().enumerate() {
            for k in 0..9 {
                let p = if k == 0 { goc } else { lech_ulp(goc, &mut rng) };
                let q = day_khoi_vien_nang(p, r_hat, &v);
                assert!(q.is_finite());
                let l = kc_doan_f64(q, v.a, v.b);
                assert!(l >= muc - 1e-6, "ca {ca}, viên nang {i}: p={p:?} → {q:?}, kc {l} < {muc}");
                min_ca[ca] = min_ca[ca].min(l - muc);
                assert!(kc_vien_nang(p, &v).1.is_finite());
            }
        }
    }
    println!("TOC-1.2 ulp: min(kc − muc) đầu a = {:e}, đầu b = {:e}, trên trục = {:e}", min_ca[0], min_ca[1], min_ca[2]);
}
