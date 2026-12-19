//! Kiểm dữ liệu giả của xuong-pbd (VAI-0.1) + mọi chữ ký khung gọi được, không NaN.

use std::collections::BTreeMap;
use xuong_pbd::kieu::*;
use xuong_pbd::{buoc, dung, ghim, gia, keo, so_do, tich_phan, uon, va_cham_vai};

/// Đếm cạnh và cạnh có đúng 2 tam giác (tính tay, độc lập với `dung`).
fn dem_canh(tam: &[[u32; 3]]) -> (usize, usize) {
    let mut m: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *m.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    (m.len(), m.values().filter(|&&c| c == 2).count())
}

fn dien_tich(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    tam.iter()
        .map(|t| {
            let (a, b, c) = (dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
            0.5 * (b - a).cross(c - a).length() as f64
        })
        .sum()
}

#[test]
fn dai_20cm_dung_so_luong() {
    let (dinh, tam) = gia::dai_20cm();
    assert_eq!(dinh.len(), 441);
    assert_eq!(tam.len(), 800);
    assert_eq!(dem_canh(&tam), (1240, 1160));
    assert!((dien_tich(&dinh, &tam) - 0.04).abs() < 1e-6);
    // pháp tuyến mọi tam giác +y
    for t in &tam {
        let (a, b, c) = (dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
        assert!((b - a).cross(c - a).y > 0.0);
    }
}

#[test]
fn luoi_5k_va_chuoi() {
    let (dinh, tam) = gia::luoi_5k();
    assert_eq!(dinh.len(), 5041);
    assert_eq!(tam.len(), 9800);
    let (v, k) = gia::chuoi_hat(10, 0.05);
    assert_eq!((v.so_dinh(), v.v.len(), v.w.len(), k.len()), (10, 10, 10, 9));
    assert_eq!(v.w[0], 0.0);
    assert!(k.iter().all(|r| ((v.x[r.b as usize] - v.x[r.a as usize]).length() - r.l0).abs() < 1e-7));
}

#[test]
fn tam_gap_goc_90() {
    let (v, tam, u) = gia::tam_gap_90();
    assert_eq!(tam.len(), 2);
    // Góc có dấu tính tay: N1 = e×(c−a), N2 = (d−a)×e, φ = atan2((N2×N1)·ê, N1·N2).
    let goc = |x: &[Vec3]| {
        let [a, b, c, d] = u.p.map(|i| x[i as usize]);
        let e = b - a;
        let (n1, n2) = (e.cross(c - a), (d - a).cross(e));
        n2.cross(n1).dot(e.normalize()).atan2(n1.dot(n2))
    };
    assert!((goc(&v.x) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    assert!(goc(&gia::tam_phang()).abs() < 1e-6);
    assert!((goc(&gia::tam_gap(-1.0)) + 1.0).abs() < 1e-5);
    assert_eq!(u.goc0, 0.0);
}

#[test]
fn truong_kc_gia() {
    let c = gia::CauGiai { tam: Vec3::new(0.0, 1.0, 0.0), r: 0.1 };
    let (d, n) = c.kc(Vec3::new(0.0, 1.3, 0.0));
    assert!((d - 0.2).abs() < 1e-6 && (n - Vec3::Y).length() < 1e-6);
    assert!(c.kc(Vec3::new(0.0, 1.0, 0.05)).0 < 0.0);
    let vc: &dyn TruongKc = &gia::KhongVat;
    assert!(vc.kc(Vec3::ZERO).0 > 1.0);
}

#[test]
fn khung_goi_duoc_khong_nan() {
    let (dinh, tam) = gia::dai_20cm();
    let (mut v, k, u) = dung::dung(&dinh, &tam, 0.2);
    assert_eq!((v.x.len(), v.v.len(), v.w.len()), (441, 441, 441));
    let _ = (dung::canh(&tam), dung::cap_ke(&tam), dung::khoi_luong(&dinh, &tam, 0.2));
    let g = [Ghim { dinh: 0, dich: dinh[0], mem: 0.0 }];
    let ts = ThamSoVai::default();
    buoc::buoc(&mut v, &k, &u, &g, &gia::KhongVat, &ts, 1.0 / 60.0).unwrap();
    let mut x_cu = v.x.clone();
    tich_phan::du_doan(&mut v, ts.trong_luc, ts.tat_dan, 0.01, &mut x_cu);
    tich_phan::cap_nhat_van_toc(&mut v, &x_cu, 0.01);
    let mut lam = 0.0;
    let rk = RangBuocKeo { a: 0, b: 1, l0: 0.01, mem: 0.0 };
    keo::giai_keo(&mut v.x, &v.w, &rk, &mut lam, 0.01);
    let ru = RangBuocUon { p: [0, 1, 21, 22], goc0: 0.0, mem: 0.0 };
    uon::giai_uon(&mut v.x, &v.w, &ru, &mut lam, 0.01);
    let _ = uon::goc_nhi_dien(&v.x, ru.p);
    ghim::giai_ghim(&mut v.x, &v.w, &g[0], &mut lam, 0.01);
    let c = gia::CauGiai { tam: Vec3::ZERO, r: 0.05 };
    let _ = va_cham_vai::day_dinh(v.x[0], v.x[0], &c, 0.005, MA_SAT);
    assert_eq!(va_cham_vai::va_cham(&mut v.x, &x_cu, &v.w, &c, 0.005, ts.ma_sat), 0);
    assert_eq!(ts.ma_sat, MA_SAT);
    let s = so_do::do_vai(&v, &k, ts.trong_luc);
    assert!(!s.nan && so_do::nang_luong(&s).is_finite());
    assert!(v.x.iter().all(|p| p.is_finite()));
}
