//! Test MAT-2.3 trượt: mảng phẳng + cầu giả; dời đúng ±1 %, ngoài mặt nạ 0, đỉnh nằm trên mặt.

use super::*;
use crate::gia::{cau, mang_phang};
use crate::kieu::Ke;
use crate::trac_dia::mat_na_trac_dia;

/// Sai số tương đối lớn nhất của |dời| so với w·bien_do (bỏ đỉnh dời < 1 µm).
fn sai_so_lon_nhat(goc: &[Vec3], moi: &[Vec3], m: &MatNa, bien_do: f32, quang: impl Fn(Vec3, Vec3) -> f32) -> f32 {
    let mut lon = 0f32;
    for (&i, &w) in m.chi_so.iter().zip(&m.trong_so) {
        let can = w * bien_do;
        if can > 1e-6 {
            lon = lon.max((quang(goc[i as usize], moi[i as usize]) - can).abs() / can);
        }
    }
    lon
}

/// Đỉnh ngoài mặt nạ giữ nguyên từng bit.
fn ngoai_mat_na_nguyen(goc: &[Vec3], moi: &[Vec3], m: &MatNa) -> bool {
    (0..goc.len()).filter(|i| m.chi_so.binary_search(&(*i as u32)).is_err()).all(|i| goc[i] == moi[i])
}

#[test]
fn mang_phang_doi_dung() {
    let (d, t) = mang_phang(31, 0.001);
    let ke = Ke::tu_tam(&t, d.len());
    let m = mat_na_trac_dia(&d, &ke, &[15 * 31 + 15], 0.003, 0.01);
    let be = BeMat::moi(&d, &t);
    let mut out = d.clone();
    truot_tren_mat(&be, &m, Vec3::new(1.0, 0.0, 0.3), 0.002, &mut out);
    let e = sai_so_lon_nhat(&d, &out, &m, 0.002, |a, b| a.distance(b));
    println!("phẳng: {} đỉnh trong mặt nạ, sai số dời max {:.4} %", m.chi_so.len(), e * 100.0);
    assert!(e < 0.01, "{e}");
    for &i in &m.chi_so {
        let v = out[i as usize] - d[i as usize];
        assert!(v.z == 0.0 && v.y.abs() < 1e-7 && v.x >= 0.0, "{v}");
    }
    assert!(ngoai_mat_na_nguyen(&d, &out, &m));
    // Biên độ âm = ngược hướng.
    let mut nguoc = d.clone();
    truot_tren_mat(&be, &m, Vec3::X, -0.002, &mut nguoc);
    let c = 15 * 31 + 15;
    assert!((nguoc[c] - d[c]).abs_diff_eq(Vec3::new(-0.002, 0.0, 0.0), 1e-6));
}

#[test]
fn cau_doi_dung_va_nam_tren_mat() {
    let r = 0.09;
    let (d, t) = cau(Vec3::ZERO, r, 40, 80);
    let ke = Ke::tu_tam(&t, d.len());
    let c = 1 + 20 * 80; // vòng giữa (gần xích đạo), mặt trước +z
    let m = mat_na_trac_dia(&d, &ke, &[c as u32], 0.008, 0.01);
    let be = BeMat::moi(&d, &t);
    let mut out = d.clone();
    truot_tren_mat(&be, &m, Vec3::Y, 0.005, &mut out);
    // Quãng dọc mặt cầu = cung lớn r·góc (lưới cách cầu thật ≤ độ võng cạnh ~0,07 mm).
    // Góc tính f64 bằng atan2(|a×b|, a·b) — acos f32 sát 1 sai tới vài % với cung 0,1 mm.
    let cung = |a: Vec3, b: Vec3| {
        let (a, b) = (a.as_dvec3(), b.as_dvec3());
        (r as f64 * a.cross(b).length().atan2(a.dot(b))) as f32
    };
    let e = sai_so_lon_nhat(&d, &out, &m, 0.005, cung);
    println!("cầu: {} đỉnh trong mặt nạ, sai số cung max {:.4} %", m.chi_so.len(), e * 100.0);
    assert!(e < 0.01, "{e}");
    let mut xa_mat = 0f32;
    for &i in &m.chi_so {
        let p = out[i as usize];
        let q = be.chieu(p, be.tam_quanh(i as usize)[0]).unwrap();
        xa_mat = xa_mat.max(q.p.distance(p));
        assert!((out[i as usize] - d[i as usize]).y >= 0.0);
    }
    println!("cầu: khoảng cách tới mặt lưới max {:.2e} m", xa_mat);
    assert!(xa_mat < 1e-6);
    assert!(ngoai_mat_na_nguyen(&d, &out, &m));
}

#[test]
fn dau_vao_xau_khong_hoang() {
    let (d, t) = mang_phang(3, 0.01);
    let be = BeMat::moi(&d, &[[0, 1, 99], t[0]]);
    assert_eq!(be.tam.len(), 1);
    let m = MatNa { chi_so: vec![0, 8, 50], trong_so: vec![1.0, 1.0, 1.0] };
    let mut out = d.clone();
    truot_tren_mat(&be, &m, Vec3::X, 0.001, &mut out);
    assert_eq!(out[8], d[8]); // đỉnh lẻ (không tam giác) không đụng
    let rong = BeMat::moi(&d, &[]);
    assert!(rong.chieu(Vec3::ZERO, 0).is_none());
}

/// Ghi chú người kiểm MAT-2.3: NaN/∞ ở hướng, biên độ, trọng số hay đỉnh lưới không lan ra `out`.
#[test]
fn nan_khong_lan_ra_out() {
    let (d, t) = mang_phang(11, 0.001);
    let m = MatNa { chi_so: vec![60, 61, 62], trong_so: vec![1.0, f32::NAN, 1.0] };
    let be = BeMat::moi(&d, &t);
    let huu_han = |v: &[Vec3]| v.iter().all(|p| p.is_finite());
    for (h, bd) in [(Vec3::new(f32::NAN, 0.0, 0.0), 0.001), (Vec3::X, f32::NAN), (Vec3::X, f32::INFINITY), (Vec3::splat(f32::INFINITY), 0.001)] {
        let mut out = d.clone();
        truot_tren_mat(&be, &m, h, bd, &mut out);
        assert!(huu_han(&out), "hướng {h} biên độ {bd}");
    }
    let mut out = d.clone();
    truot_tren_mat(&be, &m, Vec3::X, 0.001, &mut out);
    assert!(huu_han(&out) && out[60] != d[60] && out[61] == d[61]);
    // Đỉnh lưới NaN: đỉnh đó bị bỏ, đỉnh khác vẫn trượt.
    let mut d_xau = d.clone();
    d_xau[62] = Vec3::splat(f32::NAN);
    let be = BeMat::moi(&d_xau, &t);
    let mut out = d.clone();
    truot_tren_mat(&be, &MatNa { chi_so: vec![62, 30], trong_so: vec![1.0, 1.0] }, Vec3::X, 0.001, &mut out);
    assert!(be.canh_tb.is_finite());
    assert!(huu_han(&out) && ((out[30] - d[30]).x - 0.001).abs() < 1e-5, "{}", out[30] - d[30]);
}

