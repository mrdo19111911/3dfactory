//! Test nội bộ NGUON-3.3: Rodrigues trực chuẩn, góc nhỏ → I, FK lỗi cây/độ dài, góc 0 → lưới giữ nguyên.

use super::*;
use crate::gia::ncm_gia;

#[test]
fn rodrigues_truc_chuan() {
    let mut s: u64 = 12345;
    let mut r = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    for _ in 0..200 {
        let g = DVec3::new(r(), r(), r()) * 3.0;
        let m = xoay(g);
        assert!((m.transpose() * m - DMat3::IDENTITY).to_cols_array().iter().all(|x| x.abs() < 1e-14));
        assert!((m.determinant() - 1.0).abs() < 1e-14);
        assert!((m * g - g).length() < 1e-14, "trục giữ nguyên");
    }
    assert_eq!(xoay(DVec3::splat(1e-13)), DMat3::IDENTITY);
    let z = xoay(DVec3::new(0.0, 0.0, std::f64::consts::FRAC_PI_2));
    assert!((z * DVec3::X - DVec3::Y).length() < 1e-15, "quay +90° quanh z: x → y");
    assert_eq!(xoay_nhieu(&[DVec3::ZERO, g0()]).len(), 2);
}

fn g0() -> DVec3 {
    DVec3::new(0.1, -0.2, 0.3)
}

#[test]
fn fk_loi_va_goc_khong() {
    let nv = ncm_gia();
    let x = nv.xuong.as_ref().unwrap();
    let dinh: Vec<DVec3> = nv.nen[0].iter().map(|p| DVec3::from(p.map(f64::from))).collect();
    let c = khop_tu_luoi(x, &dinh);
    assert_eq!(c.len(), 4);
    let goc0 = vec![DVec3::ZERO; 4];
    assert_eq!(dat_tu_the(x, &dinh, &goc0).unwrap(), {
        // Góc 0: G = I, mỗi hàng da tổng 1 → lưới gần như giữ nguyên.
        let y = lbs(x, &fk(x, &c, &goc0).unwrap(), &dinh);
        assert!(y.iter().zip(&dinh).all(|(a, b)| (*a - *b).length() < 1e-15));
        y
    });
    assert!(matches!(fk(x, &c, &goc0[..3]), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(dat_tu_the(x, &dinh[..5], &goc0), Err(LoiNguon::SaiCo { .. })));
    let mut vong = x.clone();
    vong.cha = vec![-1, 2, 1, 0];
    assert!(matches!(fk(&vong, &c, &goc0), Err(LoiNguon::CayVong)));
    let mut sai = x.clone();
    sai.khop_dau[1] = 40;
    assert!(matches!(fk(&sai, &c, &goc0), Err(LoiNguon::SaiCo { .. })));
}

#[test]
fn fk_chuoi_quanh_khop() {
    // Xoay riêng xương "lung" (cha của "co"): khớp đầu của lung đứng yên, co đi theo.
    let nv = ncm_gia();
    let x = nv.xuong.as_ref().unwrap();
    let dinh: Vec<DVec3> = nv.nen[0].iter().map(|p| DVec3::from(p.map(f64::from))).collect();
    let c = khop_tu_luoi(x, &dinh);
    let mut goc = vec![DVec3::ZERO; 4];
    goc[1] = DVec3::new(0.0, 0.7, 0.0);
    let g = fk(x, &c, &goc).unwrap();
    assert!((g[1].transform_point3(c[0]) - c[0]).length() < 1e-15);
    assert_eq!(g[2], g[1], "co không xoay riêng nên G_co = G_lung");
    assert_eq!(g[3], DAffine3::IDENTITY);
}
