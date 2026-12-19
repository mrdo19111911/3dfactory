//! G3: `loi_de_hieu` (lời thường theo loại lỗi), `xem_de_dung` đi từ "đang tính" sang "Sẵn sàng" với nguồn giả.
use std::time::Duration;
use xuong_app::kieu::LoiApp;
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_trang_thai::{loi_de_hieu, VIEC};
use xuong_bang::kieu::{DongLoi, TangId};

fn d(tang: Option<TangId>, s: &str) -> DongLoi {
    DongLoi { tang, noi_dung: s.into(), lan: 1 }
}

#[test]
fn loi_de_hieu_nhieu_loai() {
    let l = |tang, s: &str| loi_de_hieu(&d(tang, s));
    assert_eq!(l(Some(TangId::Vai), "tầng Vai lỗi: không có món đồ \"x\""), "Không tìm thấy bộ quần áo này");
    assert!(l(Some(TangId::Vai), "tầng Vai lỗi: lưới rách").starts_with("Không mặc được bộ đồ này: lưới rách"));
    assert_eq!(l(Some(TangId::Toc), "tầng Toc lỗi: không có kiểu tóc \"a\""), "Không tìm thấy kiểu tóc này");
    assert!(l(Some(TangId::Toc), "tầng Toc lỗi: rỗng").starts_with("Không đội được tóc"));
    assert!(l(Some(TangId::Than), "tầng Than lỗi: NaN").starts_with("Lỗi khi dựng dáng người: NaN"));
    assert!(l(Some(TangId::Dong), "tầng Dong bị sập (panic): boom").starts_with("Có lỗi bất ngờ khi tạo dáng"));
    assert!(l(None, "lỗi tệp a.glb: không đọc được").starts_with("Không mở/ghi được tệp: a.glb"));
    assert!(l(None, "sai định dạng: thiếu khoá").starts_with("Tệp không đúng định dạng: thiếu khoá"));
    assert_eq!(l(None, "đã huỷ vì có thay đổi mới hơn"), "Đã huỷ vì có thay đổi mới hơn");
    assert_eq!(l(None, "lời lạ"), "lời lạ");
    assert_eq!(VIEC[TangId::Vai as usize], "Đang mặc áo");
}

#[test]
fn dang_tinh_roi_san_sang() {
    let mut u = UngDungXuong::gia(150);
    let x = u.xem_de_dung();
    assert!(x.dang_tinh, "vừa gửi: đang tính");
    assert!(x.trang_thai.starts_with("Đang ") && x.trang_thai.ends_with('…') || x.trang_thai.contains(" s"), "{}", x.trang_thai);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    let x = u.xem_de_dung();
    assert!(!x.dang_tinh);
    assert_eq!(x.trang_thai, "Sẵn sàng");
}

#[test]
fn loi_moi_co_loi_de_hieu_va_chi_tiet() {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    assert_eq!(u.xem_de_dung().loi_moi, None);
    u.nhat_ky.ghi(&LoiApp::Tang { tang: TangId::Vai, noi_dung: "không có món đồ \"z\"".into() });
    let m = u.xem_de_dung().loi_moi.unwrap();
    assert!(m.starts_with("Không tìm thấy bộ quần áo này\n") && m.contains("tầng Vai lỗi"), "{m}");
}
