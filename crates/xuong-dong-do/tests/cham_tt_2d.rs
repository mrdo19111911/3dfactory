//! Trọng tâm trong bao lồi 2D của đế (`tt_ngoai_de_2d_mm`, chấm quay_nguoi): clip dựng tay, đáp số biết trước.
use xuong_dong::de_chan::diem_de;
use xuong_dong::gia::{delta_tu_xoay_tg_nghi, khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::gia::{cham_ca_clip, ra_nghi_gia};
use xuong_dong_do::kieu::*;
use xuong_dong_do::than_trong_tam::do_than_trong_tam;
use xuong_dong_do::trong_tam::trong_tam_the_gioi;

const N: usize = 6;

fn clip(k: &BoKhung, quay_do: f64, nhac_trai: f64, dich_phai_x: f64) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    // Khai chạm cả hai chân cả clip (thước (b) chỉ tính điểm đã khai chạm VÀ không nhấc quá dung sai).
    ra.cham = cham_ca_clip(k, Ben::Trai, N);
    ra.cham.extend(cham_ca_clip(k, Ben::Phai, N));
    ra.cd.ten = "quay_nguoi".into();
    let (h, lf, rf) = (k.vrm_xuong(TenVrm::Hips).unwrap(), k.vrm_xuong(TenVrm::LeftFoot).unwrap(), k.vrm_xuong(TenVrm::RightFoot).unwrap());
    for f in 0..N {
        let o = ra.cd.o(f, h);
        ra.cd.xoay[o] = delta_tu_xoay_tg_nghi(k, h, Q::from_axis_angle(V3::Y, quay_do.to_radians()));
        let o = ra.cd.o(f, lf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, lf, V3::Y * nhac_trai);
        let o = ra.cd.o(f, rf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, rf, V3::X * dich_phai_x);
    }
    ra
}

#[test]
fn quay_90_hai_chan_2d_bang_0() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 90.0, 0.0, 0.0);
    let de = do_than_trong_tam(&k, &ra, None).1;
    println!("2D = {} mm, trục z = {} mm", de.vuot_max_mm, de.vuot_z_max_mm);
    assert!(de.so_khung_xet == N && de.vuot_max_mm == 0.0, "{de:?}");
    let (kq, dat) = do_tat_ca(&k, &ra, &nguong_cho("quay_nguoi"));
    assert!(kq.tt_ngoai_de_2d_mm == 0.0 && !ly_do_truot(&kq, &nguong_cho("quay_nguoi")).contains(&"tt_ngoai_de_2d"), "{kq:?} {dat}");
}

/// Khoảng (mm) từ (x, z) tới đoạn thẳng a–b, tính độc lập với `ngoai_bao_loi`.
fn den_doan(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (d, ap) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((ap[0] * d[0] + ap[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    ((ap[0] - t * d[0]).hypot(ap[1] - t * d[1])) * 1000.0
}

#[test]
fn nhac_mot_chan_tt_giua_hai_chan_fail_dung_so_mm() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.0, 0.1, 0.0);
    let tg = the_gioi_d(&k, &ra.cd, 0);
    let tt = trong_tam_the_gioi(&k, &tg);
    let b = diem_de(&k, Ben::Phai).unwrap();
    let mong = den_doan([tt.x, tt.z], [b.got.vi_tri.x, b.got.vi_tri.z], {
        let n = b.dau_ngon.unwrap_or(b.de);
        [n.vi_tri.x, n.vi_tri.z]
    });
    let de = do_than_trong_tam(&k, &ra, None).1;
    println!("mong {mong} mm, đo {} mm", de.vuot_max_mm);
    assert!(mong > 50.0 && (de.vuot_max_mm - mong).abs() < 1e-3, "{de:?} vs {mong}");
    let n = nguong_cho("quay_nguoi");
    let (kq, dat) = do_tat_ca(&k, &ra, &n);
    assert!(!dat && ly_do_truot(&kq, &n).contains(&"tt_ngoai_de_2d"), "{kq:?}");
}

#[test]
fn tt_tren_chan_tru_pass() {
    tt_tren_chan_tru(0.0);
}

/// Quay 90° + một chân trụ dưới trọng tâm: 2D = 0 (PASS).
#[test]
fn tt_tren_chan_tru_quay_90_pass() {
    tt_tren_chan_tru(90.0);
}

/// Quay 90°, trượt chân trụ dọc chiều dài bàn chân 0,3 m: trọng tâm ra ngoài mũi chân — 2D báo FAIL đúng, còn thước
/// trục z thế giới (sai khi đã quay: đoạn đế giờ nằm dọc x) vẫn báo 0 vì z trùng.
#[test]
fn quay_90_truot_doc_chan_2d_fail_thuoc_z_bo_sot() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, 90.0, 0.1, 0.1092);
    let rf = k.vrm_xuong(TenVrm::RightFoot).unwrap();
    for f in 0..N {
        let o = ra.cd.o(f, rf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(&k, rf, V3::X * 0.1092 + V3::Z * 0.3);
    }
    let de = do_than_trong_tam(&k, &ra, None).1;
    println!("2D = {} mm, trục z = {} mm", de.vuot_max_mm, de.vuot_z_max_mm);
    assert!(de.vuot_max_mm > 50.0, "{de:?}");
    let n = nguong_cho("quay_nguoi");
    assert!(ly_do_truot(&do_tat_ca(&k, &ra, &n).0, &n).contains(&"tt_ngoai_de_2d"));
}

fn tt_tren_chan_tru(quay: f64) {
    let k = khung_gia(0, true, &[]);
    let vuot = |s: f64| do_than_trong_tam(&k, &clip(&k, quay, 0.1, s), None).1.vuot_max_mm;
    // Đế là đoạn thẳng (bề ngang 0): dời chân trụ sang trọng tâm bằng tìm tam phân (vuot(s) hình chữ V).
    let (mut lo, mut hi) = (-0.5, 0.5);
    for _ in 0..200 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if vuot(a) < vuot(b) { hi = b } else { lo = a }
    }
    let ra = clip(&k, quay, 0.1, 0.5 * (lo + hi));
    let n = nguong_cho("quay_nguoi");
    let (kq, _) = do_tat_ca(&k, &ra, &n);
    println!("s = {} mm, 2D = {} mm", 500.0 * (lo + hi), kq.tt_ngoai_de_2d_mm);
    assert!(kq.tt_ngoai_de_2d_mm <= n.tt_ngoai_de_2d_mm, "{kq:?}");
    assert!(!ly_do_truot(&kq, &n).contains(&"tt_ngoai_de_2d"));
}

#[test]
fn nhom_khac_khong_doi_thuoc() {
    let k = khung_gia(0, true, &[]);
    let ra = clip(&k, 0.0, 0.1, 0.0);
    let (kq, _) = do_tat_ca(&k, &ra, &nguong_cho("dung_nghi"));
    assert!(kq.tt_ngoai_de_2d_mm > 50.0);
    for ten in ["dung_nghi", "tho", "ngoi", "di_bo", "chay", "thu_bien_do"] {
        assert!(!ly_do_truot(&kq, &nguong_cho(ten)).contains(&"tt_ngoai_de_2d"), "{ten}: số 2D chỉ in, không chấm");
    }
}

/// Chân phải nhấc 8 mm (không khai chạm), chân trái khai chạm: đế chỉ là chân trái ⇒ trọng tâm giữa hai chân phải ra ngoài.
#[test]
fn chan_nhac_8mm_khong_khai_cham_khong_la_de() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, 0.0, 0.0, 0.0);
    let rf = k.vrm_xuong(TenVrm::RightFoot).unwrap();
    for f in 0..N {
        let o = ra.cd.o(f, rf);
        ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(&k, rf, V3::Y * 0.008);
    }
    let de_hai = do_than_trong_tam(&k, &ra, None).1;
    ra.cham.retain(|c| c.ben == Ben::Trai);
    let de = do_than_trong_tam(&k, &ra, None).1;
    println!("hai chân khai: {} mm; chỉ chân trái khai: {} mm", de_hai.vuot_max_mm, de.vuot_max_mm);
    assert!(de.so_khung_xet == N && de.vuot_max_mm > 20.0, "{de:?}");
}

/// Hông NaN: không được nuốt thành "bay"/0, phải ra NaN để FAIL.
#[test]
fn hips_nan_ra_nan() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, 0.0, 0.0, 0.0);
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    let o = ra.cd.o(2, h);
    ra.cd.tinh_tien[o].y = f32::NAN;
    let de = do_than_trong_tam(&k, &ra, None).1;
    assert!(de.vuot_max_mm.is_nan() && de.vuot_z_max_mm.is_nan(), "{de:?}");
    let n = nguong_cho("quay_nguoi");
    let (kq, dat) = do_tat_ca(&k, &ra, &n);
    assert!(!dat && !ly_do_truot(&kq, &n).is_empty(), "{kq:?}");
}
