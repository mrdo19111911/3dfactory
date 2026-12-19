//! Đường còn hở của vỏ app (không cửa sổ, tầng giả): Ctrl+S khi dự án chưa có tệp (lưu vào thư mục dự án mặc định,
//! tên tự sinh, không hộp thoại); `dung_app_tai` cài hook panic + nhật ký tệp + tự lưu + log trễ thật.
//! Mọi tệp ghi vào thư mục tạm hệ thống (để lại, không xoá).
use egui::{Event, Key, Modifiers};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_app::ung_dung_luu::{duong_tu_sinh, ten_du_an, DAU_TEN_DU_AN};
use xuong_app::{tep, tu_luu};
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

fn tam(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let p = std::env::temp_dir().join(format!("xuong_app_vo_{ten}_{}_{s}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ctrl_s() -> Event {
    let m = Modifiers { ctrl: true, command: true, ..Default::default() };
    Event::Key { key: Key::S, physical_key: None, pressed: true, repeat: false, modifiers: m }
}

/// Một khung UI + khung vẽ giả với các sự kiện cho trước.
fn khung(u: &mut UngDungXuong, ctx: &egui::Context, bv: &mut BoVeGia, sk: Vec<Event>) {
    ctx.run_pass(dau_vao(1280.0, 800.0, sk, 0.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
    let _ = u.khung(1.0 / 60.0, bv);
}

fn tep_du_an(tm: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(tm).map_or(Vec::new(), |r| r.filter_map(|e| e.ok()).map(|e| e.path()).collect());
    v.retain(|p| p.file_name().and_then(|t| t.to_str()).is_some_and(|t| t.starts_with(DAU_TEN_DU_AN) && t.ends_with(tep::DUOI)));
    v.sort();
    v
}

#[test]
fn ctrl_s_chua_co_tep_luu_ten_tu_sinh_roi_ghi_de_dung_tep_do() {
    let goc = tam("ctrl_s");
    let mut u = UngDungXuong::gia(0);
    u.thu_muc_du_an = Some(goc.join("du_an"));
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(0.4) }]);
    assert_eq!(u.duong_du_an, None);
    khung(&mut u, &ctx, &mut bv, vec![ctrl_s()]);
    let ds = tep_du_an(&goc.join("du_an"));
    assert_eq!(ds.len(), 1, "Ctrl+S lần đầu phải tạo đúng 1 tệp: {ds:?}");
    assert_eq!(u.duong_du_an.as_ref(), Some(&ds[0]));
    assert_eq!(tep::mo(&ds[0]).unwrap(), u.du_an, "tệp tự sinh mở ra phải == dự án");
    assert_eq!(u.nhat_ky.so_loi(), 0, "không lỗi: {:?}", u.nhat_ky.xem());
    // lần sau: ghi đè đúng tệp đó, không sinh tệp mới
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(-0.2) }]);
    khung(&mut u, &ctx, &mut bv, vec![ctrl_s()]);
    assert_eq!(tep_du_an(&goc.join("du_an")), ds);
    assert_eq!(tep::mo(&ds[0]).unwrap(), u.du_an);
}

#[test]
fn ten_tu_sinh_khong_de_tep_co_san_va_thu_muc_hong_vao_bang_loi() {
    let goc = tam("ten");
    assert_eq!(ten_du_an(42, 1), "du_an_000000000000042_001.xuong.json");
    std::fs::write(goc.join(ten_du_an(42, 1)), "của người dùng").unwrap();
    std::fs::write(goc.join(ten_du_an(42, 2)), "của người dùng").unwrap();
    assert_eq!(duong_tu_sinh(&goc, 42), Some(goc.join(ten_du_an(42, 3))));
    assert_eq!(std::fs::read_to_string(goc.join(ten_du_an(42, 1))).unwrap(), "của người dùng");
    // thư mục dự án là một TỆP → lỗi vào bảng lỗi, dự án + đường dẫn giữ nguyên, không panic
    let chan = goc.join("la_tep");
    std::fs::write(&chan, "x").unwrap();
    let mut u = UngDungXuong::gia(0);
    u.thu_muc_du_an = Some(chan);
    let truoc = u.du_an.clone();
    u.luu_nhanh();
    assert_eq!((u.du_an.clone(), u.duong_du_an.clone()), (truoc, None));
    assert_eq!(u.nhat_ky.so_loi(), 1, "{:?}", u.nhat_ky.xem());
}

#[test]
fn dung_app_tai_cai_hook_panic_nhat_ky_tu_luu_va_log_tre() {
    let goc = tam("dung_app");
    let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    let log = goc.join("xuong.log");
    assert_eq!(u.thu_muc_du_an.as_ref(), Some(&goc.join("du_an")));
    assert_eq!(u.tu_luu.as_ref().map(|t| t.thu_muc.clone()), Some(goc.join("tu_luu")));
    // hook panic thật: panic ở luồng khác → một dòng PANIC trong log của app
    let _ = std::thread::Builder::new().name("thu_hook".into()).spawn(|| panic!("panic thử hook app")).unwrap().join();
    let chu = std::fs::read_to_string(&log).unwrap();
    assert!(chu.lines().any(|d| d.contains("PANIC") && d.contains("thu_hook") && d.contains("panic thử hook app")), "{chu}");
    // nhật ký lỗi của app ghi nối vào cùng tệp
    u.nhat_ky.ghi(&LoiApp::ChuaCo("thử nhật ký"));
    assert!(std::fs::read_to_string(&log).unwrap().lines().any(|d| d.contains("LOI") && d.contains("thử nhật ký")));
    // tự lưu theo đồng hồ giả vào goc/tu_luu
    let dh = Instant::now();
    assert_eq!(u.buoc_tu_luu(dh), None);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_1".into()) }]);
    let p = u.buoc_tu_luu(dh + Duration::from_secs(61)).expect("đủ 60 s + dự án đổi → tự lưu");
    assert_eq!(tu_luu::tep_tu_luu(&goc.join("tu_luu")), vec![p]);
    // log trễ: lấy mẫu thật qua vài khung, rồi ghi theo chu kỳ 10 s (đồng hồ giả)
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    for i in 1..=3 {
        assert!(u.cho_tinh_xong(Duration::from_secs(5)));
        khung(&mut u, &ctx, &mut bv, Vec::new());
        u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "Tuổi".into(), cu: None, moi: Some(0.1 * i as f32) }]);
    }
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    khung(&mut u, &ctx, &mut bv, Vec::new());
    assert!(u.tre.tong_mau() > 0, "phải có mẫu trễ");
    let t0 = Instant::now();
    assert!(!u.buoc_log_tre(t0), "khung đầu đã bắt đầu tính giờ < 10 s trước");
    assert!(!u.buoc_log_tre(t0 + Duration::from_secs(5)), "chưa đủ 10 s");
    assert!(u.buoc_log_tre(t0 + Duration::from_secs(11)), "đủ 10 s + có mẫu mới → ghi");
    assert!(!u.buoc_log_tre(t0 + Duration::from_secs(30)), "không mẫu mới → không ghi");
    assert!(!u.ghi_log_tre(), "không mẫu mới → không ghi");
    let dong_tre = std::fs::read_to_string(&log).unwrap().lines().filter(|d| d.starts_with("tre: ")).count();
    assert_eq!(dong_tre, 1, "đúng 1 dòng tóm tắt trễ");
}
