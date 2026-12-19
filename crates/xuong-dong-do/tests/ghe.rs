//! Khung bỏ qua do tì ghế phải được HÌNH HỌC xác nhận (đáy chậu ở mặt ghế ± 5 mm), không chỉ tin mốc clip tự khai.
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::{dat_tinh_tien_tg, the_gioi_d};
use xuong_dong_do::ghe::{bo_qua_ghe, day_chau_tu, DUNG_SAI_GHE_M};
use xuong_dong_do::gia::ra_nghi_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::than_trong_tam::do_than_trong_tam;

const N: usize = 12;

/// Clip nghỉ giả, KHÔNG khai chạm (nên khung bỏ qua ghế khác khung bay), mốc ghế 2..=9, `cao_ghe` = y đáy chậu + `lech`.
fn clip(k: &BoKhung, lech: f64) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cham.clear();
    ra.moc = vec![("cham_ghe".into(), 2.0 / 30.0), ("roi_ghe".into(), 9.0 / 30.0)];
    let y = day_chau_tu(k, &ra.cd, 2, &the_gioi_d(k, &ra.cd, 2)).unwrap().y;
    ra.cd.meta.insert("cao_ghe".into(), format!("{:?}", y + lech));
    ra
}

#[test]
fn khai_dung_bo_qua_ca_doan() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.004); // lệch 4 mm < 5 mm
    assert_eq!(bo_qua_ghe(&k, &ra), vec![(2, 9)]);
    assert_eq!(do_than_trong_tam(&k, &ra, None).1.so_khung_bo_qua, 8);
}

#[test]
fn khai_som_mong_cach_ghe_10cm_khong_bo_qua() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.10);
    assert!(bo_qua_ghe(&k, &ra).is_empty());
    let de = do_than_trong_tam(&k, &ra, None).1;
    assert_eq!(de.so_khung_bo_qua, 0);
    assert_eq!(de.so_khung_xet, N, "mọi khung phải được chấm trọng tâm như thường: {de:?}");
    let ra2 = clip(&k, DUNG_SAI_GHE_M + 0.001); // vừa quá dung sai
    assert!(bo_qua_ghe(&k, &ra2).is_empty());
}

#[test]
fn chi_bo_qua_khung_o_mat_ghe_trong_doan_khai() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, 0.0);
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    for f in 2..6 {
        dat_tinh_tien_tg(&k, &mut ra.cd, f, h, V3::Y * 0.10); // khung 2..5 mông còn cao hơn ghế 10 cm
    }
    assert_eq!(bo_qua_ghe(&k, &ra), vec![(6, 9)]);
}

#[test]
fn thieu_cao_ghe_khong_bo_qua_khung_nao() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, 0.0);
    ra.cd.meta.remove("cao_ghe");
    assert!(bo_qua_ghe(&k, &ra).is_empty());
    ra.cd.meta.insert("cao_ghe".into(), "abc".into());
    assert!(bo_qua_ghe(&k, &ra).is_empty());
    ra.cd.meta.insert("cao_ghe".into(), "NaN".into());
    assert!(bo_qua_ghe(&k, &ra).is_empty());
    assert_eq!(do_than_trong_tam(&k, &ra, None).1.so_khung_bo_qua, 0);
}
