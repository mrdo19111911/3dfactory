//! Test DONG-0.3: các khung thử của `xuong-dong-tac`.

use xuong_dong_tac::gia::*;
use xuong_dong_tac::kieu::*;

#[test]
fn cac_khung_dung_so_xuong() {
    let ds = cac_khung_gia();
    let so: Vec<(&str, usize)> = ds.iter().map(|(t, k)| (*t, k.so_xuong())).collect();
    assert_eq!(so, vec![("du", 53), ("khong_ngon", 23), ("thieu_tuy_chon", 18), ("du_roll_khac", 53)]);
    let k = &ds[2].1;
    assert!(BO_TUY_CHON.iter().all(|t| k.vrm_xuong(*t).is_none()));
    assert!(TenVrm::BAT_BUOC.iter().all(|t| k.vrm_xuong(*t).is_some()));
    for i in 0..53 {
        assert!((ds[0].1.dau(i) - ds[3].1.dau(i)).length() < 1e-6);
    }
}

#[test]
fn thieu_bat_buoc() {
    let k = khung_thieu_bat_buoc();
    assert!(k.vrm_xuong(TenVrm::LeftFoot).is_none());
    assert_eq!(xuong_dong::tra_xuong::bat(&k, TenVrm::LeftFoot).unwrap_err(), LoiDong::ThieuXuong(vec![TenVrm::LeftFoot]));
}
