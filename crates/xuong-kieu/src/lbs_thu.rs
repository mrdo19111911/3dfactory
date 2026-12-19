//! Test đơn vị của `lbs` (không cần file golden).

use super::*;
use crate::dong_hoc::tu_the_khung;
use crate::gia::{chuyen_dong_gia, nhan_vat_gia};

#[test]
fn tu_the_nghi_cho_lai_dinh_goc() {
    let nv = nhan_vat_gia(12, 25);
    let mut ra = Vec::new();
    lbs(&nv, &nv.tu_the_nghi(), &mut ra);
    assert_eq!(ra.len(), nv.dinh.len());
    let lech = ra.iter().zip(&nv.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    assert!(lech <= 1e-6, "lệch {lech}");
}

#[test]
fn cong_hinh_chi_doi_dinh_cua_nut_gat() {
    let nv = nhan_vat_gia(12, 25);
    let mut ra = Vec::new();
    cong_hinh(&nv, &[1.0], &mut ra);
    let h = &nv.hinh[0];
    for (i, (a, b)) in ra.iter().zip(&nv.dinh).enumerate() {
        match h.chi_so.iter().position(|&c| c as usize == i) {
            Some(k) => assert!((*a - (*b + h.delta[k])).length() < 1e-7),
            None => assert_eq!(a, b),
        }
    }
    // Thiếu giá trị (gia_tri ngắn hơn) = 0.
    cong_hinh(&nv, &[], &mut ra);
    assert_eq!(ra, nv.dinh);
}

/// Đợt 1: `lbs_vao` (bộ nhớ của người gọi) trùng tuyệt đối `lbs`, giữ ma trận thế giới, không cấp phát lại.
#[test]
fn lbs_vao_trung_lbs() {
    let nv = nhan_vat_gia(12, 25);
    let cd = chuyen_dong_gia(&nv, 16);
    let (mut tt, mut tam, mut a, mut b) = (Default::default(), BoNhoLbs::default(), Vec::new(), Vec::new());
    let mut con_tro = None;
    for f in 0..cd.so_khung {
        tu_the_khung(&nv, &cd, f, &mut tt);
        lbs(&nv, &tt, &mut a);
        lbs_vao(&nv, &tt, &mut tam, &mut b);
        assert_eq!(a, b, "khung {f}");
        let mut tg = Vec::new();
        crate::dong_hoc::the_gioi(&nv.khung, &tt, &mut tg);
        assert_eq!(tam.the_gioi, tg);
        let p = (tam.the_gioi.as_ptr(), tam.ma_tran_da.as_ptr(), tam.dinh.as_ptr(), b.as_ptr());
        assert_eq!(*con_tro.get_or_insert(p), p, "không cấp phát lại");
    }
}

#[test]
fn hang_da_rong_giu_nguyen_dinh() {
    let da = Da { con_tro: vec![0, 1, 1], xuong: vec![0], trong_so: vec![1.0] };
    let m = [Mat4::from_translation(Vec3::X)];
    let mut ra = Vec::new();
    lbs_dinh(&[Vec3::ZERO, Vec3::Y], &da, &m, &mut ra);
    assert_eq!(ra, vec![Vec3::X, Vec3::Y]);
}

#[test]
fn khong_da_chi_cong_hinh() {
    let mut nv = nhan_vat_gia(12, 25);
    nv.da = None;
    let mut tt = nv.tu_the_nghi();
    tt.hinh[0] = 0.5;
    let (mut a, mut b) = (Vec::new(), Vec::new());
    lbs(&nv, &tt, &mut a);
    cong_hinh(&nv, &[0.5], &mut b);
    assert_eq!(a, b);
}

#[test]
fn phap_tuyen_don_vi_va_huong_ra_ngoai() {
    let nv = nhan_vat_gia(12, 25);
    let cd = chuyen_dong_gia(&nv, 16);
    let (mut tt, mut dinh, mut n) = (Default::default(), Vec::new(), Vec::new());
    for f in [0, 5, 9] {
        tu_the_khung(&nv, &cd, f, &mut tt);
        lbs(&nv, &tt, &mut dinh);
        phap_tuyen(&dinh, &nv.tam, &mut n);
        assert_eq!(n.len(), dinh.len());
        for v in &n {
            assert!((v.length() - 1.0).abs() <= 1e-5, "|n| = {}", v.length());
        }
    }
    // Ống nghỉ: pháp tuyến hướng ra xa trục (trục: y = 1,2, z = 0).
    phap_tuyen(&nv.dinh, &nv.tam, &mut n);
    for (p, v) in nv.dinh.iter().zip(&n) {
        let ra_ngoai = Vec3::new(0.0, p.y - 1.2, p.z);
        assert!(v.dot(ra_ngoai) > 0.0);
    }
    // Đỉnh lẻ (không thuộc tam giác) → (0, 1, 0).
    phap_tuyen(&[Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::ONE], &[[0, 1, 2]], &mut n);
    assert!(n[0].abs_diff_eq(Vec3::Z, 1e-6));
    assert_eq!(n[3], Vec3::Y);
}
