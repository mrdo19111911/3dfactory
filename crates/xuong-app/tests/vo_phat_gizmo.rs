//! Đường còn hở của vỏ app (không cửa sổ, tầng giả): phát hoạt ảnh tiến giờ theo đồng hồ khung (Space / `Phat`,
//! `DatGiay`, lặp, tốc độ, không vào lịch sử); gizmo hiện NGAY khi chọn xương từ cây xương (chưa có chuột).
use egui::{Event, Key, Modifiers};
use std::time::Duration;
use xuong_app::gia::{self, TangGia};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_phat::{tien_giay, vung_lap, DT_TOI_DA};
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{LoaiChuot, NutChuot, SuKienChuot, UngDung, Vec2};

const HAN: Duration = Duration::from_secs(5);

fn app() -> (UngDungXuong, Vec<TangGia>) {
    let tang = gia::bo_tang_gia(0);
    let may = tang.iter().cloned().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    let mut u = UngDungXuong::moi_voi_may(may, None);
    u.xem = xuong_bang::gia::bo_cuc();
    assert!(u.cho_tinh_xong(HAN));
    (u, tang)
}

struct Chay {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
}

impl Chay {
    fn moi() -> Self {
        Chay { ctx: ctx_moi(), bv: BoVeGia::default(), gio: 0.0 }
    }
    /// Một khung: UI với sự kiện `sk`, rồi `khung(dt)`.
    fn khung(&mut self, u: &mut UngDungXuong, sk: Vec<Event>, dt: f32) {
        self.gio += 1.0 / 60.0;
        self.ctx.run_pass(dau_vao(1280.0, 800.0, sk, self.gio), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(dt, &mut self.bv);
    }
}

/// Nhấn rồi nhả Space trong cùng khung (nhả để lần nhấn sau không bị egui coi là phím lặp).
fn space() -> Vec<Event> {
    let k = |nhan| Event::Key { key: Key::Space, physical_key: None, pressed: nhan, repeat: false, modifiers: Modifiers::NONE };
    vec![k(true), k(false)]
}

#[test]
fn toan_tien_giay_va_vung_lap() {
    assert_eq!(vung_lap(2.0, None), (0.0, 2.0));
    assert_eq!(vung_lap(2.0, Some((0.5, 1.5))), (0.5, 1.5));
    for sai in [Some((1.5, 0.5)), Some((-0.1, 1.0)), Some((0.0, 2.5)), Some((f32::NAN, 1.0))] {
        assert_eq!(vung_lap(2.0, sai), (0.0, 2.0), "{sai:?}");
    }
    assert!((tien_giay(0.3, 0.1, 1.0, (0.0, 1.2)) - 0.4).abs() < 1e-6);
    assert!((tien_giay(1.15, 0.1, 1.0, (0.0, 1.2)) - 0.05).abs() < 1e-5, "lặp về đầu");
    assert!((tien_giay(0.3, 0.1, 2.0, (0.0, 1.2)) - 0.5).abs() < 1e-6, "tốc độ 2×");
    assert!((tien_giay(0.05, 0.1, -1.0, (0.0, 1.2)) - 1.15).abs() < 1e-5, "phát lùi gói về cuối");
    assert!((tien_giay(0.0, 10.0, 1.0, (0.0, 1.2)) - DT_TOI_DA).abs() < 1e-6, "dt lớn bị chặn");
    assert_eq!(tien_giay(0.3, f32::NAN, 1.0, (0.0, 1.2)), 0.3);
    assert_eq!(tien_giay(0.3, 0.1, 1.0, (0.0, 0.0)), 0.3, "vùng rỗng giữ nguyên");
    for k in 0..10_000 {
        let g = tien_giay(k as f32 * 0.37, 0.016, 1.0, (0.2, 0.9));
        assert!((0.2..0.9).contains(&g), "{g}");
    }
}

#[test]
fn space_phat_tien_giay_theo_khung_lap_va_khong_vao_lich_su() {
    let (mut u, tang) = app();
    let mut c = Chay::moi();
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }]);
    assert!(u.cho_tinh_xong(HAN));
    let dai = u.dai_clip();
    assert!(dai > 0.0);
    let buoc = u.lich_su.so_buoc_lui();
    c.khung(&mut u, Vec::new(), 0.0); // egui dựng bố cục
    c.khung(&mut u, space(), 0.0);
    assert!(u.dang_phat, "Space ở dòng thời gian phải bật phát");
    let dong0 = tang[TangId::Dong as usize].so_lan();
    // 90 khung × 1/60 s = 1,5 s → qua mốc cuối clip (1,2 s) một lần
    let mut lap = 0;
    let mut truoc = u.du_an.giay;
    for _ in 0..90 {
        c.khung(&mut u, Vec::new(), 1.0 / 60.0);
        assert!((0.0..dai).contains(&u.du_an.giay), "giờ {} ra ngoài [0, {dai})", u.du_an.giay);
        lap += (u.du_an.giay < truoc) as usize;
        truoc = u.du_an.giay;
    }
    assert_eq!(lap, 1, "đúng một lần lặp trong 1,5 s");
    assert!((u.du_an.giay - (1.5 - dai)).abs() < 1e-3, "giờ = 1,5 mod {dai}: {}", u.du_an.giay);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc, "phát không sinh bước hoàn tác");
    assert!(u.cho_tinh_xong(HAN));
    assert!(tang[TangId::Dong as usize].so_lan() > dong0, "tầng Dong phải tính lại theo giờ mới");
    assert_eq!(tang[TangId::Than as usize].so_lan(), 1, "phát không làm tầng Than tính lại");
    // tốc độ 2× (lệnh xem)
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDo(2.0)), Lenh::DatGiay(0.1)]);
    c.khung(&mut u, Vec::new(), 0.05);
    assert!((u.du_an.giay - 0.2).abs() < 1e-5, "{}", u.du_an.giay);
    // Space lần nữa → dừng; giờ đứng yên
    c.khung(&mut u, space(), 0.0);
    assert!(!u.dang_phat);
    let g = u.du_an.giay;
    for _ in 0..5 {
        c.khung(&mut u, Vec::new(), 1.0 / 60.0);
    }
    assert_eq!(u.du_an.giay, g);
    // DatGiay (kéo đầu đọc) vẫn là một bước hoàn tác
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1);
}

#[test]
fn phat_khi_khong_co_clip_tu_tat() {
    let (mut u, _t) = app();
    u.xu_ly(&[Lenh::Phat(true)]);
    let mut c = Chay::moi();
    c.khung(&mut u, Vec::new(), 1.0 / 60.0);
    assert!(!u.dang_phat);
    assert_eq!(u.du_an.giay, 0.0);
}

#[test]
fn chon_xuong_tu_cay_hien_gizmo_ngay_va_trung_khi_co_chuot() {
    let (mut u, _t) = app();
    let mut c = Chay::moi();
    c.khung(&mut u, Vec::new(), 0.0);
    assert!(u.canh.doan_gizmo.is_empty());
    // cây xương phát `ChonXuong` — chưa có sự kiện chuột nào trong vùng 3D
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(Some("leftLowerArm".into())))]);
    c.khung(&mut u, Vec::new(), 0.0);
    let gz = u.canh.doan_gizmo.clone();
    assert!(!gz.is_empty(), "gizmo phải hiện ngay khi chọn từ cây xương");
    let canh = u.canh.canh();
    assert_eq!(canh.doan.len(), u.canh.doan.len() + gz.len(), "cảnh gồm xương + gizmo");
    // cùng máy quay đó qua một sự kiện chuột (nút phải: máy quay xoay, app chỉ ghi máy) → gizmo y hệt
    let (may, vung) = u.nhin_du_phong();
    assert_eq!(vung[2..], [u.vung_3d.width().round() as u32, u.vung_3d.height().round() as u32]);
    let px = Vec2::new(vung[0] as f32 + 5.0, vung[1] as f32 + 5.0);
    let sk = SuKienChuot { loai: LoaiChuot::Nhan, nut: NutChuot::Phai, px, vung, may: may.clone() };
    let t = xuong_ve::chon::tia(&may, px, vung);
    assert!(!UngDung::chuot(&mut u, t, sk));
    c.khung(&mut u, Vec::new(), 0.0);
    assert_eq!(u.canh.doan_gizmo, gz, "máy dự phòng phải trùng máy của sự kiện chuột cùng thông số");
    // bỏ chọn → hết gizmo
    u.xu_ly(&[Lenh::Xem(LenhXem::ChonXuong(None))]);
    c.khung(&mut u, Vec::new(), 0.0);
    assert!(u.canh.doan_gizmo.is_empty());
}

#[test]
fn may_quay_du_phong_lay_tu_du_an_neu_co() {
    let (mut u, _t) = app();
    let mut c = Chay::moi();
    c.khung(&mut u, Vec::new(), 0.0);
    u.du_an.may_quay = Some([0.1, 1.2, 0.0, 0.5, 0.2, 3.0]);
    let (may, _) = u.nhin_du_phong();
    assert_eq!((may.tam.y, may.huong, may.nghieng, may.khoang_cach), (1.2, 0.5, 0.2, 3.0));
    u.du_an.may_quay = Some([f32::NAN; 6]);
    let (may, _) = u.nhin_du_phong();
    assert!(may.tam.is_finite() && may.khoang_cach.is_finite());
}
