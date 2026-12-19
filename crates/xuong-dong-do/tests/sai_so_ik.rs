//! DONG-7.3 (sai số IK): đích = đầu xương thật → 0; đích dời 7 mm → 7 mm; độ dài sai / chỉ số sai / NaN → NaN.

use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::*;

#[test]
fn sai_so_dung_va_ca_xau() {
    let k = khung_gia(0, false, &[]);
    let mut cd = ChuyenDong::nghi(&k, 5, 30.0, "x");
    let (i, h) = (k.vrm_xuong(TenVrm::LeftHand).unwrap(), k.vrm_xuong(TenVrm::LeftUpperArm).unwrap());
    for f in 0..5 {
        xoay_the_gioi(&k, &mut cd, f, h, q_truc(TRAI, 0.2 * f as f64));
    }
    let that: Vec<V3> = (0..5).map(|f| the_gioi_d(&k, &cd, f)[i].w_axis.truncate()).collect();
    assert!(sai_so_diem(&k, &cd, i, &that) <= 1e-12);
    let lech: Vec<V3> = that.iter().enumerate().map(|(f, p)| *p + V3::new(0.0, 0.0, if f == 2 { 0.007 } else { 0.001 })).collect();
    assert!((sai_so_diem(&k, &cd, i, &lech) - 0.007).abs() <= 1e-9);
    assert!(sai_so_diem(&k, &cd, i, &that[..4]).is_nan());
    assert!(sai_so_diem(&k, &cd, 999, &that).is_nan());
    let mut nan = that.clone();
    nan[1].x = f64::NAN;
    assert!(sai_so_diem(&k, &cd, i, &nan).is_nan());
    assert_eq!(sai_so_diem(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), i, &[]), 0.0);
}
