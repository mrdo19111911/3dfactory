//! Test thước giật thân + trọng tâm ngoài đế (ca dựng tay, đáp số biết trước). Chưa chấm ngưỡng.
use glam::DQuat;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::than_trong_tam::*;

fn qy(do_: f64) -> DQuat {
    DQuat::from_rotation_y(do_.to_radians())
}

#[test]
fn xoay_dung_toc_do_va_giat() {
    // 0°, 1°, 2°, 10°, 11° quanh Y: bước 1, 1, 8, 1 °/khung; giật lớn nhất = |8 − 1| = 7 ở bước bắt đầu khung 1 (hoặc 2: |1−8| = 7, lấy đầu).
    let q = [qy(0.0), qy(1.0), qy(2.0), qy(10.0), qy(11.0)];
    let t = thong_ke_xoay(&q, 30.0, false);
    assert!((t.toc_do_khung - 8.0).abs() < 1e-9 && t.khung_toc_do == 2);
    assert!((t.toc_do_giay - 240.0).abs() < 1e-7);
    assert!((t.giat_khung - 7.0).abs() < 1e-9 && t.khung_giat == 1);
    assert!((t.giat_giay2 - 7.0 * 900.0).abs() < 1e-6);
    assert!((t.trung_vi_khung - 1.0).abs() < 1e-9);
    // dấu quaternion đối (−q) không đổi kết quả; góc nhỏ vẫn chính xác
    let a = goc_giua_do(qy(0.0), -qy(0.001));
    assert!((a - 0.001).abs() < 1e-9, "{a}");
    // lặp: bước cuối → đầu được tính
    let l = thong_ke_xoay(&[qy(0.0), qy(1.0), qy(2.0)], 30.0, true);
    assert!((l.toc_do_khung - 2.0).abs() < 1e-9 && l.khung_toc_do == 2);
    assert_eq!(thong_ke_xoay(&[qy(0.0)], 30.0, false), ThongKeXoay::default());
}

#[test]
fn bao_loi_va_khoang_ra_ngoai() {
    // Hình chữ nhật 0..2 × 0..1 kèm điểm trong (1, 0.5).
    let r = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0], [1.0, 0.5]];
    assert_eq!(bao_loi(&r).len(), 4);
    assert_eq!(ngoai_bao_loi(&r, [1.0, 0.5]), 0.0);
    assert_eq!(ngoai_bao_loi(&r, [2.0, 1.0]), 0.0); // trên đỉnh
    assert!((ngoai_bao_loi(&r, [3.0, 0.5]) - 1.0).abs() < 1e-12); // cạnh phải
    assert!((ngoai_bao_loi(&r, [3.0, 2.0]) - 2f64.sqrt()).abs() < 1e-12); // góc
    // suy biến: đoạn thẳng và một điểm
    assert!((ngoai_bao_loi(&[[0.0, 0.0], [2.0, 0.0]], [1.0, 0.5]) - 0.5).abs() < 1e-12);
    assert!((ngoai_bao_loi(&[[1.0, 1.0]], [4.0, 5.0]) - 5.0).abs() < 1e-12);
    assert!(ngoai_bao_loi(&[], [0.0, 0.0]).is_infinite());
}

#[test]
fn dung_nghi_khung_gia_trong_tam_trong_de() {
    let k = khung_gia(0, true, &[]);
    let mut cd = ChuyenDong::nghi(&k, 4, 30.0, "nghi");
    let y = xuong_dong_do::ghe::day_chau_tu(&k, &cd, 2, &xuong_dong::xoay_tg::the_gioi_d(&k, &cd, 2)).unwrap().y;
    cd.meta.insert("cao_ghe".into(), format!("{y:?}"));
    let cham = xuong_dong_do::gia::cham_ca_clip(&k, Ben::Trai, 4).into_iter().chain(xuong_dong_do::gia::cham_ca_clip(&k, Ben::Phai, 4)).collect();
    let ra = DongTacRa { cd, cham, moc: vec![("cham_ghe".into(), 2.0 / 30.0), ("roi_ghe".into(), 3.0 / 30.0)] };
    assert_eq!(bo_qua_ghe(&k, &ra), vec![(2, 3)]);
    let (xoay, de) = do_than_trong_tam(&k, &ra, None);
    assert_eq!(de.so_khung_bo_qua, 2);
    assert_eq!(de.so_khung_xet, 2);
    println!("nghỉ giả: {de:?}");
    assert_eq!(de.so_khung_ngoai, 0, "tư thế nghỉ phải có trọng tâm trong đế: {de:?}");
    assert!(xoay.iter().all(|(_, s)| s.toc_do_khung < 1e-6 && s.giat_khung < 1e-6), "đứng yên mà xoay: {xoay:?}");
}
