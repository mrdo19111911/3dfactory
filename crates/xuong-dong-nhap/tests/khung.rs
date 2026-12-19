//! Test khói DONG-0.2 cho `xuong-dong-nhap`.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong_nhap::gia::{BVH_HONG, BVH_NHO};
use xuong_dong_nhap::kieu::*;

#[test]
fn bvh_khu_hoi_chay() {
    let b = doc_bvh(BVH_NHO).unwrap();
    let (k, cd) = bvh_sang_cd(&b, 0.01, DoiTruc::GiuNguyen);
    assert_eq!(cd.so_xuong, k.so_xuong());
    let _ = ghi_bvh(&k, &cd, 0.01);
    let _ = doc_bvh(BVH_HONG);
    let _ = euler_sang_q(&[0.0, 10.0, 5.0], &[KenhBvh::Zrot, KenhBvh::Xrot, KenhBvh::Yrot]);
    let _ = tach_tu(BVH_NHO);
}

#[test]
fn ten_gan_sau_nhap_chay() {
    let (map, la) = anh_xa_ten(&["mixamorig:Hips".to_string()]);
    assert!(map.len() + la.len() <= 1);
    let _ = chuan_hoa_ten("DEF-upper_arm.L");
    let k = khung_gia(0, true, &[]);
    let cd = chuyen_dong_nghi_gia(&k, 5, 30.0);
    let mut ra = gan_vrm(&k, &cd, &map, &k);
    assert_eq!(ra.so_khung, 5);
    let _ = sau_nhap(&k, &mut ra, &bang_gioi_han());
}
