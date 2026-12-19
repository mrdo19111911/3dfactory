//! Máy quay cận mặt (hàm thuần): đích trong vùng đầu, đầu chiếm 60–80 % khung, bất biến theo gốc/thu phóng, suy biến an toàn.
use glam::{Vec3, Vec4};
use xuong_xem::ve::may_quay::MayQuay;

const HOP: (Vec3, Vec3) = (Vec3::new(-0.4, 0.0, -0.2), Vec3::new(0.4, 1.7, 0.2));

/// Tỉ lệ chiều cao khung mà đoạn đỉnh đầu → cằm chiếm (đỉnh = hop.max.y, cằm = đỉnh − 13 % cao).
fn chiem(m: &MayQuay, hop: (Vec3, Vec3)) -> f32 {
    let (cx, cz) = ((hop.0.x + hop.1.x) * 0.5, (hop.0.z + hop.1.z) * 0.5);
    let cao = hop.1.y - hop.0.y;
    let ndc_y = |y: f32| {
        let p = m.nhin_chieu() * Vec4::new(cx, y, cz, 1.0);
        p.y / p.w
    };
    (ndc_y(hop.1.y) - ndc_y(hop.1.y - 0.13 * cao)).abs() / 2.0
}

#[test]
fn dich_trong_vung_dau_va_nhin_chinh_dien() {
    let m = MayQuay::can_mat(HOP, 1.6);
    assert!(m.tam.y > 1.7 - 0.13 * 1.7 && m.tam.y < 1.7, "tâm y = {}", m.tam.y);
    let huong_may = (m.mat() - m.tam).normalize();
    assert!((huong_may - Vec3::Z).length() < 1e-5, "phải nhìn từ +z (như góc trước)");
}

#[test]
fn dau_chiem_60_den_80_phan_tram_khung() {
    let c = chiem(&MayQuay::can_mat(HOP, 1.6), HOP);
    assert!((0.6..=0.8).contains(&c), "chiếm {c}");
}

#[test]
fn lech_goc_va_thu_phong_van_dung() {
    for (d, k) in [(Vec3::new(5.0, -2.0, 3.0), 1.0), (Vec3::new(-1.0, 10.0, 0.5), 0.01), (Vec3::ZERO, 50.0)] {
        let hop = (HOP.0 * k + d, HOP.1 * k + d);
        let m = MayQuay::can_mat(hop, 1.0);
        let c = chiem(&m, hop);
        assert!((0.6..=0.8).contains(&c), "d={d} k={k}: chiếm {c}");
        assert!(m.tam.y > hop.1.y - 0.13 * (hop.1.y - hop.0.y) && m.tam.y < hop.1.y);
    }
}

#[test]
fn hop_suy_bien_khong_panic_tra_goc_mac_dinh() {
    let mac_dinh = MayQuay::default();
    let xau = [
        (Vec3::ZERO, Vec3::ZERO),
        (Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        (Vec3::splat(f32::NAN), Vec3::ONE),
        (Vec3::ZERO, Vec3::new(1.0, f32::INFINITY, 1.0)),
        (Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
    ];
    for h in xau {
        let m = MayQuay::can_mat(h, 1.3);
        assert_eq!((m.tam, m.huong, m.nghieng, m.khoang_cach), (mac_dinh.tam, 0.0, 0.0, mac_dinh.khoang_cach));
        assert!(m.nhin_chieu().is_finite());
    }
}

#[test]
fn lenh_can_mat_dat_may_quay_giong_ham_thuan() {
    let mut m = MayQuay::default();
    m.xoay(100.0, 30.0);
    m.lenh(xuong_xem::kieu::LenhCam::CanMat, HOP);
    let c = MayQuay::can_mat(HOP, m.ti_le);
    assert_eq!((m.tam, m.huong, m.nghieng, m.khoang_cach), (c.tam, c.huong, c.nghieng, c.khoang_cach));
}
