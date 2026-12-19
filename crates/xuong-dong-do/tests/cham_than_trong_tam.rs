//! Chấm giật thân (quy 30 fps) và trọng tâm trong đế chân (trục z): clip dựng tay, đáp số biết trước.
use glam::DQuat;
use xuong_dong::gia::{delta_tu_xoay_tg_nghi, khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::gia::ra_nghi_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::than_trong_tam::*;

const N: usize = 12;

/// Hips xoay quanh Y: 0° ở khung < 6, `buoc`° từ khung 6 (một bước nhảy → giật = buoc °/khung).
fn clip_giat(k: &BoKhung, buoc: f64, ten: &str) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cd.ten = ten.into();
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    for f in 6..N {
        let o = ra.cd.o(f, h);
        ra.cd.xoay[o] = delta_tu_xoay_tg_nghi(k, h, Q::from_axis_angle(V3::Y, buoc.to_radians()));
    }
    ra
}

#[test]
fn giat_5_do_khung_fail_dung_ly_do() {
    let k = khung_gia(0, true, &[]);
    let ra = clip_giat(&k, 5.0, "dung_nghi");
    let (kq, _) = do_tat_ca(&k, &ra, &nguong_cho("dung_nghi"));
    println!("giat30 = {}", kq.giat_than_30);
    assert!((kq.giat_than_30 - 5.0).abs() < 1e-4, "{}", kq.giat_than_30);
    assert!(ly_do_truot(&kq, &nguong_cho("dung_nghi")).contains(&"giat_than"));
    // thu_bien_do: miễn giật (vẫn in số)
    let rb = clip_giat(&k, 5.0, "thu_bien_do");
    let (kb, _) = do_tat_ca(&k, &rb, &nguong_cho("thu_bien_do"));
    assert!((kb.giat_than_30 - 5.0).abs() < 1e-4);
    assert!(!ly_do_truot(&kb, &nguong_cho("thu_bien_do")).contains(&"giat_than"));
}

#[test]
fn clip_tron_pass() {
    let k = khung_gia(0, true, &[]);
    let mut ra = ra_nghi_gia(&k, N);
    ra.cd.ten = "dung_nghi".into();
    let kq = do_tat_ca(&k, &ra, &nguong_cho("dung_nghi")).0;
    assert!(kq.giat_than_30 < 1e-9 && kq.tt_ngoai_de_mm == 0.0, "{kq:?}");
    let n = nguong_cho("dung_nghi");
    let l = ly_do_truot(&kq, &n);
    assert!(!l.contains(&"giat_than") && !l.contains(&"tt_ngoai_de"), "{l:?}");
}

/// Dời hai bàn chân `s` mét theo ±TRUOC (chọn dấu cho vượt lớn hơn).
fn clip_lui_chan(k: &BoKhung, s: f64) -> (DongTacRa, f64) {
    let mut tot = (ra_nghi_gia(k, N), -1.0);
    for dau in [1.0, -1.0] {
        let mut ra = ra_nghi_gia(k, N);
        for t in [TenVrm::LeftFoot, TenVrm::RightFoot] {
            let i = k.vrm_xuong(t).unwrap();
            for f in 0..N {
                let o = ra.cd.o(f, i);
                ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, i, TRUOC * (dau * s));
            }
        }
        ra.cham = xuong_dong_do::gia::cham_ca_clip(k, Ben::Trai, N);
        let v = do_than_trong_tam(k, &ra, None).1.vuot_z_max_mm;
        if v > tot.1 {
            tot = (ra, v);
        }
    }
    tot
}

#[test]
fn trong_tam_ra_truoc_20mm() {
    let k = khung_gia(0, true, &[]);
    // Trọng tâm dịch theo cả khối chân nên vuot(s) không tuyến tính: chia đôi tìm s để vượt đúng 20 mm.
    let (mut lo, mut hi) = (0.0, 0.5);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if clip_lui_chan(&k, mid).1 < 20.0 { lo = mid } else { hi = mid }
    }
    let (mut ra, v20) = clip_lui_chan(&k, hi);
    println!("s = {} mm → vượt {v20} mm", hi * 1000.0);
    assert!((v20 - 20.0).abs() < 1e-3, "{v20}");
    ra.cd.ten = "dung_nghi".into();
    let (kq, dat) = do_tat_ca(&k, &ra, &nguong_cho("dung_nghi"));
    assert!((kq.tt_ngoai_de_mm - 20.0).abs() < 1e-3 && !dat);
    assert!(ly_do_truot(&kq, &nguong_cho("dung_nghi")).contains(&"tt_ngoai_de"));
    // cùng clip, ngưỡng di_bo / chay / quay_nguoi / thu_bien_do: không FAIL vì trọng tâm
    for ten in ["di_bo", "chay", "quay_nguoi", "thu_bien_do"] {
        assert!(!ly_do_truot(&kq, &nguong_cho(ten)).contains(&"tt_ngoai_de"), "{ten}");
    }
    assert!(ly_do_truot(&kq, &nguong_cho("ngoi")).contains(&"tt_ngoai_de"));
}

#[test]
fn quy_doi_fps() {
    // θ(t) = 15°·sin(2π·0,5·t): cùng chuyển động lấy mẫu 24/30/60 fps → giật quy 30 fps xấp xỉ nhau.
    let quy = |fps: f64| {
        let q: Vec<DQuat> = (0..(4.0 * fps) as usize)
            .map(|f| DQuat::from_rotation_y((15.0 * (std::f64::consts::PI * f as f64 / fps).sin()).to_radians()))
            .collect();
        thong_ke_xoay(&q, fps, false).giat_giay2 / 900.0
    };
    let (a, b, c) = (quy(24.0), quy(30.0), quy(60.0));
    println!("giật quy 30 fps: 24→{a}, 30→{b}, 60→{c}");
    assert!(b > 0.05);
    for x in [a, c] {
        assert!((x / b - 1.0).abs() < 0.05, "{x} vs {b}");
    }
    // ngưỡng 1°/khung@30 = 900 °/s²
    let t = ThongKeXoay { giat_giay2: 900.0, ..Default::default() };
    assert!((giat_than_quy_30(&vec![(TenVrm::Hips, t)]) - 1.0).abs() < 1e-12);
}
