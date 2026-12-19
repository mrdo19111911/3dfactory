//! G4: chớp mắt / nhìn theo (trong_so, phu_mat_song) + mọi núm trong bieu_cam.tsv là núm có hình.
use std::time::{Duration, Instant};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_mat_song::trong_so;
use xuong_bang::ten_viet::bieu_cam;
use xuong_kieu::kieu::{Trs, Vec3};
use xuong_mat::cong_thuc::cong_thuc_goc;
use xuong_mat::kieu::NutArkit;

fn mat() -> (Trs, Trs) {
    let m = |x| Trs { t: Vec3::new(x, 1.6, 0.0), ..Trs::DON_VI };
    (m(0.03), m(-0.03))
}

#[test]
fn chop_bat_trong_khoang_va_co_luc_nham() {
    let mut max = 0.0f32;
    for k in 0..600 {
        let w = trong_so(k as f32 / 60.0, true, None);
        assert_eq!((w[0].0, w[1].0), ("eyeBlinkLeft", "eyeBlinkRight"));
        for (_, v) in &w[..2] {
            assert!((0.0..=1.0).contains(v));
            max = max.max(*v);
        }
    }
    assert!(max > 0.5, "10 s không có lần chớp nào: {max}");
}

#[test]
fn tat_thi_bang_khong() {
    for k in 0..600 {
        assert!(trong_so(k as f32 / 60.0, false, None).iter().all(|x| x.1 == 0.0));
    }
}

#[test]
fn nhin_sang_phai_len_cao_bat_eye_look() {
    let (l, r) = mat();
    let w = trong_so(1.0, false, Some((Vec3::new(2.0, 3.0, 2.0), l, r)));
    assert!(w[2..].iter().any(|x| x.1 > 0.1), "{w:?}");
    assert!(trong_so(1.0, false, Some((Vec3::new(0.0, 1.6, 5.0), l, r)))[2..].iter().all(|x| x.1 < 0.01));
}

#[test]
fn phu_khong_doi_du_an_goc() {
    let mut u = UngDungXuong::gia(0);
    u.mat_song.chop = true;
    let t0 = Instant::now();
    // chớp đầu tiên của seed rơi trong 10 s: quét tới khi có khoá được ghi
    let mut d = u.du_an.clone();
    for k in 0..600 {
        u.buoc_mat_song(t0 + Duration::from_millis(k * 16));
        u.phu_mat_song(&mut d);
        if d.mat.get("eyeBlinkLeft").is_some_and(|v| *v > 0.5) {
            break;
        }
    }
    assert!(d.mat.get("eyeBlinkLeft").is_some_and(|v| *v > 0.5), "bản gửi không có chớp");
    assert!(u.du_an.mat.get("eyeBlinkLeft").is_none(), "dự án gốc bị ghi");
    assert_eq!(u.lich_su.so_buoc_lui(), 0);
}

#[test]
fn moi_num_bieu_cam_co_hinh() {
    for b in bieu_cam() {
        for (n, v) in &b.num {
            let nut = NutArkit::tu_ten(n).unwrap_or_else(|| panic!("{}: núm lạ {n}", b.ten));
            assert!(cong_thuc_goc(nut).is_some(), "{}: núm {n} không có hình", b.ten);
            assert!((0.0..=1.0).contains(v));
        }
    }
    assert!(bieu_cam().len() >= 10);
}
