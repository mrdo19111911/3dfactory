//! Test khói DONG-0.2 cho `xuong-dong-tron`.

use xuong_dong::gia::khung_gia;
use xuong_dong_tron::gia::{clip_gia, dong_thoi_gian_gia};
use xuong_dong_tron::kieu::*;

#[test]
fn noi_suy_tron_lop_chay() {
    let k = khung_gia(0, true, &[]);
    let a = clip_gia(&k, 10);
    let tt = lay_mau(&a, 0.1);
    assert_eq!(tt.cuc_bo.len(), k.so_xuong());
    assert_eq!(doi_fps(&a, 60.0).so_xuong, a.so_xuong);
    let t = tron(&[(&a, 0.5), (&a, 0.5)], true);
    assert_eq!(t.so_khung, 10);
    let _ = chuyen_tiep(&a, &a, 0.1, 0.2, KieuChuyenTiep::QuanTinh);
    let m = mat_na_nhom(&k, &[TenVrm::Spine], true);
    assert_eq!(cong_lop(&a, &a, &m, 1.0).so_khung, 10);
    let _ = slerp_ban_cau(Q::IDENTITY, Q::IDENTITY, 0.5);
}

#[test]
fn dong_thoi_gian_chay() {
    let k = khung_gia(0, false, &[]);
    let mut d = dong_thoi_gian_gia(&k);
    d.cat(0, 0.5);
    let cd = d.nuong(30.0);
    assert_eq!(cd.so_xuong, k.so_xuong());
    let chu = d.luu_json();
    assert!(chu.contains("ray"));
    assert!(DongThoiGian::doc_json(&chu).is_ok());
}
