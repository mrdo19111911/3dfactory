//! DONG-7.3 (giới hạn): vượt giới hạn 10° → báo đúng xương, khung, độ (± 1e-3°); nghỉ → 0; NaN → ∞.

use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::truc_khop;
use xuong_dong::xoay_tg::q_the_gioi_thuan;
use xuong_dong_do::kieu::*;

#[test]
fn vuot_10_do_bao_dung() {
    let k = khung_gia(5, true, &[]);
    let bang = bang_gioi_han();
    let mut cd = ChuyenDong::nghi(&k, 8, 30.0, "vuot");
    assert_eq!(do_gioi_han(&k, &cd, &bang, 0.5), (0, 0.0));
    // Khuỷu trái gập 160° (giới hạn 150°) ở khung 3; gối phải gập 150° (giới hạn 140°) ở khung 6.
    for (t, f, goc) in [(TenVrm::LeftLowerArm, 3, 160.0), (TenVrm::RightLowerLeg, 6, 150.0)] {
        let i = k.vrm_xuong(t).unwrap();
        let w = Q::from_axis_angle(truc_khop(&k, i, t).gap, f64::to_radians(goc));
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(q_the_gioi_thuan(xoay_nghi(&k, i), w));
    }
    let ds = ds_vuot(&k, &cd, &bang, 0.5);
    println!("{ds:?}");
    assert_eq!(ds.len(), 2);
    for (v, (t, f)) in ds.iter().zip([(TenVrm::LeftLowerArm, 3), (TenVrm::RightLowerLeg, 6)]) {
        assert_eq!((v.xuong, v.khung), (k.vrm_xuong(t).unwrap(), f));
        assert!((v.do_vuot - 10.0).abs() <= 1e-3, "{t:?}: {}", v.do_vuot);
    }
    let (so, max) = do_gioi_han(&k, &cd, &bang, 0.5);
    assert!(so == 2 && (max - 10.0).abs() <= 1e-3);
    assert_eq!(do_gioi_han(&k, &cd, &bang, 20.0), (0, 0.0), "ngưỡng 20° thì không báo");
    let o = cd.o(1, k.vrm_xuong(TenVrm::LeftUpperLeg).unwrap());
    cd.xoay[o] = q_sang_f(Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0));
    assert!(do_gioi_han(&k, &cd, &bang, 0.5).1.is_infinite(), "NaN → ∞");
}
