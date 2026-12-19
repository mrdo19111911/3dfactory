//! Test VAI-1.4 (gói sửa): ràng buộc góc nhị diện CÓ DẤU (phẳng = 0, φ ∈ (−π, π]).

use std::f32::consts::{FRAC_PI_2, PI};
use xuong_pbd::gia::{tam_gap, tam_gap_90, tam_phang};
use xuong_pbd::kieu::{RangBuocUon, Vec3};
use xuong_pbd::uon::{boc_goc, giai_uon, goc_nhi_dien, grad_goc};

const DT: f32 = 1.0 / 240.0;
const P: [u32; 4] = [0, 1, 2, 3];

/// Chạy `vong` lần giải trong cùng một bước con (λ giữ qua các vòng).
fn chay(x: &mut [Vec3], w: &[f32], u: &RangBuocUon, vong: usize) -> f32 {
    let mut lambda = 0.0;
    for _ in 0..vong {
        giai_uon(x, w, u, &mut lambda, DT);
    }
    lambda
}

fn lech_do(x: &[Vec3], goc0: f32) -> f32 {
    boc_goc(goc_nhi_dien(x, P) - goc0).abs().to_degrees()
}

#[test]
fn goc_ban_dau_dung_quy_uoc() {
    let (v, _, u) = tam_gap_90();
    assert!((goc_nhi_dien(&v.x, u.p) - FRAC_PI_2).abs() < 1e-5);
    assert_eq!(goc_nhi_dien(&tam_phang(), u.p), 0.0);
    assert!((goc_nhi_dien(&tam_gap(-FRAC_PI_2), P) + FRAC_PI_2).abs() < 1e-5);
    assert!((goc_nhi_dien(&tam_gap(2.5), P) - 2.5).abs() < 1e-5);
    assert!((boc_goc(3.0 * PI / 2.0) + FRAC_PI_2).abs() < 1e-6 && boc_goc(-PI) == PI);
}

#[test]
fn phang_tuyet_doi_ve_dung_dau() {
    // (a) Tấm phẳng tuyệt đối với goc0 = ±90° phải gập đúng phía (góc không dấu cũ đứng yên ở đây).
    let (v, _, mut u) = tam_gap_90();
    for goc0 in [FRAC_PI_2, -FRAC_PI_2] {
        u.goc0 = goc0;
        let mut x = tam_phang();
        chay(&mut x, &v.w, &u, 50);
        let l = lech_do(&x, goc0);
        println!("phang -> goc0 = {:.0} do: lech {l:.2e} do", goc0.to_degrees());
        assert!(l < 1.0);
    }
}

#[test]
fn gap_cong_tru_90_ve_phang() {
    // (b) Gập +90° và −90° về phẳng sau 50 vòng.
    let (v, _, u) = tam_gap_90();
    for phi in [FRAC_PI_2, -FRAC_PI_2] {
        let mut x = tam_gap(phi);
        chay(&mut x, &v.w, &u, 50);
        let l = lech_do(&x, 0.0);
        println!("gap {:.0} do -> phang: lech {l:.2e} do", phi.to_degrees());
        assert!(l < 1.0 && x.iter().all(|p| p.is_finite()));
    }
}

#[test]
fn ve_goc_nghi_120_do() {
    let (mut v, _, mut u) = tam_gap_90();
    u.goc0 = 2.0 * PI / 3.0;
    chay(&mut v.x, &v.w, &u, 50);
    assert!(lech_do(&v.x, u.goc0) < 0.1);
}

#[test]
fn tam_giac_suy_bien_khong_nan() {
    let (v, _, u) = tam_gap_90();
    // c nằm trên cạnh chung (diện tích 0); a trùng b; c trùng a; d trùng a; NaN.
    let ca_suy_bien: [(usize, Vec3); 5] = [
        (2, Vec3::new(0.0, 0.0, 0.05)),
        (1, Vec3::ZERO),
        (2, Vec3::ZERO),
        (3, Vec3::ZERO),
        (3, Vec3::new(f32::NAN, 0.0, 0.0)),
    ];
    for (i, p) in ca_suy_bien {
        let mut x = v.x.clone();
        x[i] = p;
        assert!(goc_nhi_dien(&x, u.p).is_finite() && grad_goc(&x, u.p).is_none());
        let truoc: Vec<[u32; 3]> = x.iter().map(|p| p.to_array().map(f32::to_bits)).collect();
        let mut lambda = 0.0;
        for _ in 0..50 {
            assert!(!giai_uon(&mut x, &v.w, &u, &mut lambda, DT), "suy biến phải trả false");
        }
        assert_eq!(lambda, 0.0);
        let sau: Vec<[u32; 3]> = x.iter().map(|p| p.to_array().map(f32::to_bits)).collect();
        assert_eq!(sau, truoc, "tam giác suy biến phải được bỏ qua");
    }
    // Chỉ số ngoài mảng.
    let mut x = v.x.clone();
    let mut lambda = 0.0;
    assert!(!giai_uon(&mut x, &v.w, &RangBuocUon { p: [0, 1, 2, 9], ..u }, &mut lambda, DT));
}

#[test]
fn tam_phang_khong_dich_chuyen() {
    let (v, _, u) = tam_gap_90();
    let mut x = tam_phang();
    let truoc = x.clone();
    chay(&mut x, &v.w, &u, 50);
    let doi = x.iter().zip(&truoc).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
    assert!(doi < 1e-7, "doi = {doi:e}");
}

#[test]
fn dinh_w_0_khong_doi_bit() {
    let (mut v, _, u) = tam_gap_90();
    v.w[0] = 0.0;
    v.w[3] = 0.0;
    let truoc = v.x.clone();
    chay(&mut v.x, &v.w, &u, 50);
    for i in [0, 3] {
        assert_eq!(v.x[i].to_array().map(f32::to_bits), truoc[i].to_array().map(f32::to_bits));
    }
    assert!(v.x[2] != truoc[2], "đỉnh tự do phải di chuyển");
    assert!(lech_do(&v.x, 0.0) < 1.0);
    // Mọi đỉnh cố định, cứng: không có gì để dời, không phải suy biến.
    let mut lambda = 0.0;
    assert!(giai_uon(&mut v.x, &[0.0; 4], &u, &mut lambda, DT));
}

#[test]
fn chay_hai_lan_giong_tung_bit() {
    let (v, _, mut u) = tam_gap_90();
    u.mem = 1e-5;
    let ww = vec![1.0, 2.0, 0.5, 3.0];
    let lan = || {
        let mut x = v.x.clone();
        let l = chay(&mut x, &ww, &u, 20);
        (x.iter().flat_map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>(), l.to_bits())
    };
    assert_eq!(lan(), lan());
}

#[test]
fn mem_lon_di_chuyen_it_hon() {
    let (v, _, mut u) = tam_gap_90();
    let mut x0 = v.x.clone();
    chay(&mut x0, &v.w, &u, 1);
    u.mem = 1.0;
    let mut x1 = v.x.clone();
    chay(&mut x1, &v.w, &u, 1);
    let (g0, g1) = (goc_nhi_dien(&x0, u.p), goc_nhi_dien(&x1, u.p));
    assert!(g1 > g0 && g1 <= FRAC_PI_2 + 1e-6, "g0={g0}, g1={g1}");
}
