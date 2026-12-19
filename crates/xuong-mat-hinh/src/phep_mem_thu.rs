//! Test MAT-2.3 phồng/xoay: cầu + đầu giả; phồng 5 mm ±0,1 mm theo pháp tuyến, xoay giữ khoảng cách tới trục
//! ±0,05 mm, ngoài mặt nạ 0, biên mềm.

use super::*;
use crate::gia::{cau, dau_gia};
use crate::khung_dinh::khung_dinh;
use crate::kieu::Ke;
use crate::phong::phong;
use crate::trac_dia::mat_na_trac_dia;

/// Dời lớn nhất ở đỉnh trong mặt nạ có láng giềng ngoài mặt nạ (= bậc nhảy ở biên vùng).
fn bac_bien(ke: &Ke, m: &MatNa, goc: &[Vec3], moi: &[Vec3]) -> f32 {
    let trong = |j: u32| m.chi_so.binary_search(&j).is_ok();
    m.chi_so
        .iter()
        .filter(|&&i| ke.hang(i as usize).iter().any(|&j| !trong(j)))
        .map(|&i| goc[i as usize].distance(moi[i as usize]))
        .fold(0.0, f32::max)
}

fn ngoai_nguyen(goc: &[Vec3], moi: &[Vec3], m: &MatNa) -> bool {
    (0..goc.len()).filter(|i| m.chi_so.binary_search(&(*i as u32)).is_err()).all(|i| goc[i] == moi[i])
}

#[test]
fn phong_5mm_theo_phap_tuyen() {
    for (ten, (d, t), nguon) in [("cầu", cau(Vec3::ZERO, 0.09, 30, 60), 1 + 15 * 60), ("đầu giả", dau_gia(), 1 + 13 * 48 + 8)] {
        let ke = Ke::tu_tam(&t, d.len());
        let k = khung_dinh(&d, &t, &ke);
        let m = mat_na_trac_dia(&d, &ke, &[nguon as u32], 0.012, 0.01);
        let mut out = d.clone();
        phong_mem(&m, &k, 0.005, 0.01, &mut out);
        let v = out[nguon] - d[nguon];
        let doc = v.dot(k[nguon].n);
        println!("{ten}: đỉnh nguồn dời {:.4} mm theo pháp tuyến, lệch ngang {:.1e} m", doc * 1e3, (v - k[nguon].n * doc).length());
        assert!((doc - 0.005).abs() <= 1e-4, "{doc}");
        // Mọi đỉnh dời đúng theo pháp tuyến của nó.
        for &i in &m.chi_so {
            let v = out[i as usize] - d[i as usize];
            assert!((v - k[i as usize].n * v.dot(k[i as usize].n)).length() < 1e-7);
        }
        assert!(ngoai_nguyen(&d, &out, &m));
        let mut tho = d.clone();
        phong(&m, &k, 0.005, &mut tho);
        let (b_mem, b_tho) = (bac_bien(&ke, &m, &d, &out), bac_bien(&ke, &m, &d, &tho));
        println!("{ten}: bậc ở biên mặt nạ: mềm {:.4} mm, thô {:.4} mm", b_mem * 1e3, b_tho * 1e3);
        assert!(b_mem < 0.5 * b_tho);
    }
}

#[test]
fn phong_tren_cau_tang_ban_kinh() {
    let (d, t) = cau(Vec3::ZERO, 0.09, 30, 60);
    let ke = Ke::tu_tam(&t, d.len());
    let k = khung_dinh(&d, &t, &ke);
    let c = 1 + 15 * 60;
    let m = mat_na_trac_dia(&d, &ke, &[c as u32], 0.012, 0.01);
    let mut out = d.clone();
    phong_mem(&m, &k, 0.005, 0.01, &mut out);
    assert!((out[c].length() - 0.095).abs() < 1e-4);
}

#[test]
fn xoay_giu_khoang_cach_toi_truc() {
    let (d, t) = dau_gia();
    let ke = Ke::tu_tam(&t, d.len());
    let moi_duoi = 1 + 15 * 48; // vòng 16, cột 0: bờ dưới khe miệng
    let m = mat_na_trac_dia(&d, &ke, &[moi_duoi as u32], 0.006, 0.01);
    let (tam, truc, goc) = (d[moi_duoi] - Vec3::Z * 0.005, Vec3::X, 0.5f32);
    let mut out = d.clone();
    xoay_mem(&d, &m, tam, truc, goc, 0.01, &mut out);
    let toi_truc = |p: Vec3| {
        let h = p - tam;
        (h - truc * h.dot(truc)).length()
    };
    let lech = m.chi_so.iter().map(|&i| (toi_truc(out[i as usize]) - toi_truc(d[i as usize])).abs()).fold(0.0, f32::max);
    let h0 = d[moi_duoi] - tam;
    let h1 = out[moi_duoi] - tam;
    let goc_do = h0.angle_between(h1);
    println!("xoay: {} đỉnh, lệch khoảng cách tới trục max {:.2e} m, góc đỉnh nguồn {goc_do:.5} rad", m.chi_so.len(), lech);
    assert!(lech < 1e-6, "{lech}"); // tiêu chí 0,05 mm; thực tế ~1e-9 m
    assert!((goc_do - goc).abs() < 1e-4);
    assert!(ngoai_nguyen(&d, &out, &m));
    assert!(bac_bien(&ke, &m, &d, &out) < 0.5 * 0.006 * goc);
    // Trục suy biến: không làm gì.
    let mut y = d.clone();
    xoay_mem(&d, &m, tam, Vec3::ZERO, goc, 0.01, &mut y);
    assert_eq!(y, d);
}

/// Ghi chú người kiểm MAT-2.3: NaN/∞ không được lan lặng lẽ ra `out` — đỉnh hỏng bị bỏ qua, đỉnh lành vẫn chạy.
#[test]
fn nan_khong_lan_ra_out() {
    let (d, t) = cau(Vec3::ZERO, 0.09, 12, 24);
    let ke = Ke::tu_tam(&t, d.len());
    let k = khung_dinh(&d, &t, &ke);
    let m = MatNa { chi_so: vec![50, 51, 52], trong_so: vec![1.0, f32::NAN, 1.0] };
    let huu_han = |v: &[Vec3]| v.iter().all(|p| p.is_finite());
    for (bd, cat) in [(f32::NAN, 0.01), (f32::INFINITY, 0.01), (0.005, f32::NAN)] {
        let mut out = d.clone();
        phong_mem(&m, &k, bd, cat, &mut out);
        assert!(huu_han(&out), "phồng bd {bd} cat {cat}");
    }
    let mut out = d.clone();
    phong_mem(&m, &k, 0.005, 0.0, &mut out);
    assert!(huu_han(&out) && out[50] != d[50] && out[52] != d[52]);
    let mut d_xau = d.clone();
    d_xau[52] = Vec3::splat(f32::NAN);
    let truc = Vec3::X;
    for (dd, tam, goc) in [(&d, Vec3::ZERO, f32::NAN), (&d, Vec3::new(f32::NAN, 0.0, 0.0), 0.3), (&d, Vec3::ZERO, f32::INFINITY), (&d_xau, Vec3::ZERO, 0.3)] {
        let mut out = d.clone();
        xoay_mem(dd, &m, tam, truc, goc, 0.0, &mut out);
        assert!(huu_han(&out), "xoay tâm {tam} góc {goc}");
    }
    let mut out = d.clone();
    xoay_mem(&d_xau, &m, Vec3::ZERO, Vec3::new(f32::NAN, 1.0, 0.0), 0.3, 0.0, &mut out);
    assert_eq!(out, d);
    // Đỉnh lành (50) vẫn quay khi đỉnh 52 hỏng.
    let mut out = d.clone();
    xoay_mem(&d_xau, &m, Vec3::ZERO, truc, 0.3, 0.0, &mut out);
    assert!(out[50] != d[50] && out[52] == d[52]);
}
