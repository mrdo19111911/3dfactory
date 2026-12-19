//! Test NGUON-5.2: Σ delta morph (vét cạn độc lập) ≤ 1e-7; tính chất với máy hình:
//! doi_truc(lưới(v = a) − lưới(v = b)) = (a − b)·Hinh ≤ 1e-6 (gia + cả 385 thanh Antonia); DUONG/AM tách; TO_HOP lỗi.

use super::*;
use crate::gia::ncm_gia;
use crate::kieu::MayHinh;
use crate::thanh::vang::{antonia, nap_vang};
use std::sync::Arc;

/// Hinh thưa → dày (N,) hệ glTF f64.
fn day(h: &Hinh, n: usize) -> Vec<DVec3> {
    let mut d = vec![DVec3::ZERO; n];
    assert_eq!(h.chi_so.len(), h.delta.len(), "{}: độ dài", h.ten);
    assert!(h.chi_so.windows(2).all(|w| w[0] < w[1]), "{}: chỉ số phải tăng ngặt", h.ten);
    for (&i, g) in h.chi_so.iter().zip(&h.delta) {
        d[i as usize] = g.as_dvec3();
    }
    d
}

/// Vét cạn: Σ delta (hệ Python, f64) mọi morph loại `loai` có trục đầu = thanh k, bật ở kiểu mặc định.
fn tong_vet_can(nv: &NcmNhanVat, k: usize, loai: i8) -> Vec<DVec3> {
    let b = &nv.thanh;
    let mut d = vec![DVec3::ZERO; nv.n_dinh()];
    for m in 0..nv.kho.so_morph() {
        let (a, e) = (b.tr_con_tro[m], b.tr_con_tro[m + 1]);
        if e <= a || b.loai[m] != loai || b.tr_thanh[a] as usize != k || !nv.bat[nv.kieu_mac_dinh][m] {
            continue;
        }
        for o in nv.kho.con_tro[m]..nv.kho.con_tro[m + 1] {
            d[nv.kho.chi_so[o] as usize] += DVec3::from_array(nv.kho.delta[o].map(f64::from));
        }
    }
    d
}

fn lech(a: &[DVec3], b: &[DVec3]) -> f64 {
    assert_eq!(a.len(), b.len(), "độ dài");
    a.iter().zip(b).map(|(x, y)| (*x - *y).abs().max_element()).fold(0.0, f64::max)
}

/// doi_truc(lưới(v = a) − lưới(v = b)) của thanh k (máy hình, các thanh khác mặc định).
fn chenh_may(may: &mut MayHinh, k: usize, a: f64, b: f64) -> Vec<DVec3> {
    let mac = may.v()[k];
    may.dat_thanh(k, a);
    let la = may.luoi_nghi_py();
    may.dat_thanh(k, b);
    let d = la.iter().zip(may.luoi_nghi_py_ref()).map(|(x, y)| huong_d(*x - *y)).collect();
    may.dat_thanh(k, mac);
    d
}

#[test]
fn gia_don_duong_am() {
    let nv = ncm_gia();
    let n = nv.n_dinh();
    let h = hinh(&nv, &["Don_rong", "Than_Cao"]).unwrap();
    let ten: Vec<&str> = h.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, ["Don_rong", "Than_Cao+", "Than_Cao−"]);
    let vc: Vec<Vec<DVec3>> = [(0, DON), (1, DUONG), (1, AM)]
        .iter()
        .map(|&(k, l)| tong_vet_can(&nv, k, l).into_iter().map(huong_d).collect())
        .collect();
    for (x, c) in h.iter().zip(&vc) {
        let l = lech(&day(x, n), c);
        assert!(l <= 1e-7, "{}: Σ delta lệch {l:e}", x.ten);
    }
    let mut may = MayHinh::moi(Arc::new(nv));
    let l0 = lech(&chenh_may(&mut may, 0, 1.0, 0.0), &day(&h[0], n));
    let l1 = lech(&chenh_may(&mut may, 1, 1.0, 0.0), &day(&h[1], n));
    let l2 = lech(&chenh_may(&mut may, 1, -1.0, 0.0), &day(&h[2], n));
    println!("gia: lệch máy hình DON {l0:.2e}, DUONG {l1:.2e}, AM {l2:.2e}");
    assert!(l0.max(l1).max(l2) <= 1e-6);
}

#[test]
fn gia_loi_ro() {
    let nv = ncm_gia();
    assert!(matches!(hinh(&nv, &["Mat_A"]), Err(LoiNguon::KhongHoTro(m)) if m.contains("Mat_A")));
    assert!(matches!(hinh(&nv, &["Mat_B"]), Err(LoiNguon::KhongHoTro(_))));
    assert!(matches!(hinh(&nv, &["khong_co"]), Err(LoiNguon::TenLa { loai: "thanh", .. })));
    assert!(hinh(&nv, &[]).unwrap().is_empty());
    let mut hong = ncm_gia();
    hong.kho.chi_so[0] = 99;
    assert!(matches!(hinh(&hong, &["Don_rong"]), Err(LoiNguon::Kieu(LoiKieu::ChiSoNgoai { .. }))));
    // Kiểu mặc định Kieu2: bản chung "Don_rong" tắt, dùng bản riêng "Kieu2/Don_rong".
    let mut k2 = ncm_gia();
    k2.kieu_mac_dinh = 1;
    let h = hinh(&k2, &["Don_rong"]).unwrap();
    assert_eq!(h[0].chi_so, [0, 2, 6, 8, 9, 11]);
}

/// Cả 385 thanh Antonia (đều DON): Σ delta ≤ 1e-7 và tính chất máy hình ≤ 1e-6.
#[test]
fn antonia_moi_thanh() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let nv = antonia(&v);
    let n = nv.n_dinh();
    let ten: Vec<&str> = nv.thanh.ten.iter().map(String::as_str).collect();
    let hs = hinh(&nv, &ten).unwrap();
    assert_eq!(hs.len(), 385, "Antonia: mỗi thanh DON đúng một Hinh");
    let mut may = MayHinh::moi(nv.clone());
    let (mut l_tong, mut l_may, mut so_o) = (0.0f64, 0.0f64, 0usize);
    for (k, h) in hs.iter().enumerate() {
        assert_eq!(h.ten, ten[k]);
        let d = day(h, n);
        let vc: Vec<DVec3> = tong_vet_can(&nv, k, DON).into_iter().map(huong_d).collect();
        l_tong = l_tong.max(lech(&d, &vc));
        let (a, b) = (nv.thanh.lon_nhat[k], nv.thanh.nho_nhat[k]);
        let c: Vec<DVec3> = d.iter().map(|x| *x * (a - b)).collect();
        l_may = l_may.max(lech(&chenh_may(&mut may, k, a, b), &c));
        so_o += h.chi_so.len();
    }
    println!("antonia: 385 Hinh, {so_o} ô; Σ delta lệch {l_tong:.2e} (≤ 1e-7); máy hình lệch {l_may:.2e} (≤ 1e-6)");
    assert!(l_tong <= 1e-7 && l_may <= 1e-6);
}
