//! Test đơn vị của `may_quay` (tách riêng cho file chính gọn).
use super::*;

const HOP: (Vec3, Vec3) = (Vec3::new(-0.4, 0.0, -0.2), Vec3::new(0.4, 1.6, 0.2));

fn gan(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn can_mat_nham_hop_dau_roi_ve_toan_than() {
    let mut m = MayQuay::default();
    m.lenh(LenhCam::CanMat, HOP);
    assert!(gan((m.mat() - m.tam).normalize(), Vec3::Z));
    assert!(m.tam.y > 1.4 && m.ban_kinh < 0.2);
    let kc = m.khoang_cach;
    m.lenh(LenhCam::CanDau, HOP);
    assert!(m.khoang_cach > kc && m.tam.y > 1.3);
    m.lenh(LenhCam::VuaKhung, HOP);
    assert!(gan(m.tam, Vec3::new(0.0, 0.8, 0.0)) && m.ban_kinh > 0.8);
}

#[test]
fn ba_huong_dat_may_dung_phia() {
    let mut m = MayQuay::default();
    m.lenh(LenhCam::Truoc, HOP);
    assert!(gan((m.mat() - m.tam).normalize(), Vec3::Z));
    m.lenh(LenhCam::Ben, HOP);
    assert!(gan((m.mat() - m.tam).normalize(), Vec3::X));
    m.lenh(LenhCam::Sau, HOP);
    assert!(gan((m.mat() - m.tam).normalize(), -Vec3::Z));
    assert!(gan(m.tam, Vec3::new(0.0, 0.8, 0.0)));
}

#[test]
fn truc_vuong_goc_va_thuan_tay_phai() {
    let mut m = MayQuay::default();
    m.xoay(123.0, -45.0);
    let (p, l, lui) = m.truc();
    assert!(p.dot(l).abs() < 1e-5 && p.dot(lui).abs() < 1e-5 && l.dot(lui).abs() < 1e-5);
    assert!(gan(p.cross(l), lui));
    assert!(l.y > 0.0);
}

#[test]
fn vua_khung_thay_het_8_goc_hop() {
    for ti_le in [0.5, 1.0, 1.6, 3.0] {
        let mut m = MayQuay { ti_le, ..MayQuay::default() };
        m.xoay(200.0, 80.0);
        m.lenh(LenhCam::VuaKhung, HOP);
        let vp = m.nhin_chieu();
        for i in 0..8 {
            let p = Vec3::new(if i & 1 == 0 { HOP.0.x } else { HOP.1.x }, if i & 2 == 0 { HOP.0.y } else { HOP.1.y }, if i & 4 == 0 { HOP.0.z } else { HOP.1.z });
            let c = vp * p.extend(1.0);
            let n = c.truncate() / c.w;
            assert!(c.w > 0.0 && n.x.abs() <= 1.0 && n.y.abs() <= 1.0 && (0.0..=1.0).contains(&n.z), "góc {i} lọt ra ngoài: {n:?} (tỉ lệ {ti_le})");
        }
    }
}

#[test]
fn vua_khung_giu_huong() {
    let mut m = MayQuay::default();
    m.xoay(100.0, 50.0);
    let (h, n) = (m.huong, m.nghieng);
    m.lenh(LenhCam::VuaKhung, HOP);
    assert_eq!((m.huong, m.nghieng), (h, n));
}

#[test]
fn phong_va_doi() {
    let mut m = MayQuay::default();
    m.lenh(LenhCam::Truoc, HOP);
    let d = m.khoang_cach;
    m.phong(1.0);
    assert!(m.khoang_cach < d);
    m.phong(-1.0);
    assert!((m.khoang_cach - d).abs() < 1e-4);
    // kéo sang phải 100 px → tâm đi sang trái (−x khi nhìn từ trước), vật trượt theo tay
    let tam = m.tam;
    m.doi(100.0, 0.0, 800.0);
    assert!(m.tam.x < tam.x && (m.tam.y - tam.y).abs() < 1e-6);
    m.doi(0.0, 100.0, 800.0);
    assert!(m.tam.y > tam.y);
    for _ in 0..1000 {
        m.phong(5.0);
    }
    assert!(m.khoang_cach > 0.0 && m.gan_xa().0 > 0.0);
}

#[test]
fn tu_dong_chi_dat_lai_khi_can() {
    let mut m = MayQuay::default();
    assert!(!m.tu_dong(false, 1, HOP), "chưa có lưới thì không làm gì");
    assert!(m.tu_dong(true, 1, HOP), "lần đầu có lưới");
    m.xoay(300.0, 40.0);
    let h = m.huong;
    assert!(!m.tu_dong(true, 1, HOP));
    // lưới mới cỡ gần bằng → giữ góc nhìn
    assert!(!m.tu_dong(true, 2, (HOP.0 * 1.2, HOP.1 * 1.2)));
    assert_eq!(m.huong, h);
    // lưới mới to gấp 10 → đặt lại
    assert!(m.tu_dong(true, 3, (HOP.0 * 12.0, HOP.1 * 12.0)));
    assert_eq!(m.huong, 0.0);
    // hộp hỏng không làm sập
    assert!(!m.tu_dong(true, 4, (Vec3::NAN, Vec3::ONE)));
}

#[test]
fn dat_co_nhu_phong_nguoi_k_lan() {
    let mut goc = MayQuay::default();
    goc.lenh(LenhCam::CanMat, HOP);
    goc.xoay(30.0, -12.0);
    let mut m = goc.clone();
    m.dat_co(1.0);
    assert_eq!(m, goc, "k = 1 không đổi bit nào");
    m.dat_co(1.1);
    for p in [HOP.0, HOP.1, Vec3::new(0.1, 1.5, -0.1)] {
        let (a, b) = (m.nhin_chieu().project_point3(p), goc.nhin_chieu().project_point3(p * 1.1));
        assert!((a - b).truncate().length() < 1e-4, "{a} khác {b}");
    }
    m.dat_co(1.0);
    assert!(gan(m.tam, goc.tam) && (m.khoang_cach - goc.khoang_cach).abs() < 1e-5);
}
