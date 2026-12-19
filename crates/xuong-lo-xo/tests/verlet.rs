//! TOC-2.1: bước Verlet VRM — khớp tính tay, rủ theo trọng lực, về hướng nghỉ theo stiffness.

use xuong_kieu::kieu::DVec3;
use xuong_lo_xo::do_dai::giu_do_dai;
use xuong_lo_xo::gia::khop_mac_dinh;
use xuong_lo_xo::kieu::*;
use xuong_lo_xo::verlet::{huong_nghi, verlet};

fn d(v: Vec3) -> DVec3 {
    v.as_dvec3()
}

/// Góc (độ) giữa hai vectơ, tính f64.
fn goc_do(a: Vec3, b: Vec3) -> f64 {
    let (a, b) = (d(a).normalize(), d(b).normalize());
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Chạy `n` bước một khớp gốc tại `dau` (cha = đơn vị), trả đuôi cuối.
fn chay(k: &KhopLoXo, dau: Vec3, truc: Vec3, dau_duoi: Vec3, l0: f32, n: usize) -> Vec3 {
    let huong = huong_nghi(&Mat4::IDENTITY, &Trs::DON_VI, truc);
    let (mut hien, mut truoc) = (dau_duoi, dau_duoi);
    for _ in 0..n {
        let duoi = giu_do_dai(dau, verlet(hien, truoc, huong, k, DT_CHUAN), l0);
        truoc = hien;
        hien = duoi;
    }
    hien
}

#[test]
fn mot_buoc_khop_tinh_tay() {
    let k = KhopLoXo {
        xuong: 1,
        r_cham: 0.01,
        cung: 0.7,
        luc_trong: 0.3,
        huong_trong: Vec3::new(0.2, -0.9, 0.1).normalize(),
        can: 0.35,
    };
    let (hien, truoc) = (Vec3::new(0.11, 1.42, -0.03), Vec3::new(0.105, 1.43, -0.028));
    let huong = Vec3::new(0.6, 0.0, 0.8);
    let dt = 1.0f32 / 60.0;
    let ra = verlet(hien, truoc, huong, &k, dt);
    let tay = d(hien)
        + (d(hien) - d(truoc)) * (1.0 - k.can as f64)
        + d(huong) * (k.cung as f64 * dt as f64)
        + d(k.huong_trong) * (k.luc_trong as f64 * dt as f64);
    let lech = (d(ra) - tay).length();
    println!("lệch 1 bước so với tính tay f64: {lech:e}");
    assert!(lech < 1e-6, "lệch {lech}");
}

#[test]
fn huong_nghi_qua_cha_xoay_va_co_gian() {
    let cb = Trs { t: Vec3::new(0.0, 0.1, 0.0), r: Quat::from_rotation_z(0.5), s: Vec3::ONE };
    let cha = Mat4::from_scale_rotation_translation(
        Vec3::splat(2.5),
        Quat::from_rotation_x(0.8),
        Vec3::new(1.0, 2.0, 3.0),
    );
    let h = huong_nghi(&cha, &cb, Vec3::Y);
    let mong = Quat::from_rotation_x(0.8) * Quat::from_rotation_z(0.5) * Vec3::Y;
    assert!((h - mong).length() < 1e-6 && (h.length() - 1.0).abs() < 1e-6, "{h} vs {mong}");
    // Gốc: cha đơn vị, cb đơn vị → chính trục (chuẩn hoá).
    let g = huong_nghi(&Mat4::IDENTITY, &Trs::DON_VI, Vec3::new(0.0, 3.0, 0.0));
    assert_eq!(g, Vec3::Y);
}

#[test]
fn chi_trong_luc_ru_thang_xuong() {
    // Mặc định của gia: cung 1, luc_trong 0 → không rủ. Dùng cung 0, luc_trong 1, can 0.4 (mặc định).
    let k = KhopLoXo { cung: 0.0, luc_trong: 1.0, ..khop_mac_dinh(1) };
    let dau = Vec3::new(0.0, 1.5, 0.0);
    let l0 = 0.05;
    let duoi = chay(&k, dau, Vec3::X, dau + Vec3::X * l0, l0, 300);
    let goc = goc_do(duoi - dau, Vec3::NEG_Y);
    println!("trọng lực: lệch so với −Y sau 300 bước = {goc:.6}°");
    assert!(goc < 1.0, "lệch {goc}°");
    let sai = ((d(duoi) - d(dau)).length() - l0 as f64).abs() / l0 as f64;
    assert!(sai < 1e-5, "độ dài sai {sai}");
}

#[test]
fn chi_do_cung_ve_huong_nghi() {
    let k = KhopLoXo { luc_trong: 0.0, ..khop_mac_dinh(1) };
    let dau = Vec3::new(0.0, 1.5, 0.0);
    let l0 = 0.05;
    let lech45 = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4) * Vec3::X;
    let duoi = chay(&k, dau, Vec3::X, dau + lech45 * l0, l0, 300);
    let goc = goc_do(duoi - dau, Vec3::X);
    println!("stiffness: lệch so với hướng nghỉ sau 300 bước = {goc:.6}°");
    assert!(goc < 0.5, "lệch {goc}°");
}

#[test]
fn lap_lai_tung_bit() {
    let k = KhopLoXo { luc_trong: 0.5, ..khop_mac_dinh(1) };
    let dau = Vec3::new(0.0, 1.5, 0.0);
    let a = chay(&k, dau, Vec3::X, dau + Vec3::Z * 0.05, 0.05, 300);
    let b = chay(&k, dau, Vec3::X, dau + Vec3::Z * 0.05, 0.05, 300);
    assert_eq!(a.to_array().map(f32::to_bits), b.to_array().map(f32::to_bits));
}
