//! G3: `loi_de_hieu` (lời thường theo loại lỗi), `xem_de_dung` đi từ "đang tính" sang "Sẵn sàng" với nguồn giả.
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;
use xuong_app::gia_ghep::KhoVaiGia;
use xuong_app::kieu::{Lenh, LoiApp, LuoiVe};
use xuong_app::kieu_ghep::{KhoVai, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_trang_thai::{loi_de_hieu, VIEC};
use xuong_bang::kieu::{DongLoi, MonDoXem, TangId};
use xuong_kieu::kieu::{NhanVat, Vec3};

fn d(tang: Option<TangId>, s: &str) -> DongLoi {
    DongLoi { tang, noi_dung: s.into(), lan: 1 }
}

#[test]
fn loi_de_hieu_nhieu_loai() {
    let l = |tang, s: &str| loi_de_hieu(&d(tang, s));
    assert_eq!(l(Some(TangId::Vai), "tầng Vai lỗi: không có món đồ \"x\""), "Không tìm thấy bộ quần áo này");
    assert!(l(Some(TangId::Vai), "tầng Vai lỗi: lưới rách").starts_with("Không mặc được bộ đồ này: lưới rách"));
    assert_eq!(l(Some(TangId::Vai), &format!("tầng Vai lỗi: {CHE}")), CHE, "kho vải đã nói đủ câu: không thêm chữ");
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

const CHE: &str = "Bộ Đồ giả không vừa thân này nên không mặc.";

/// Kho vải giả mà món nào cũng bị từ chối; đếm số lần mặc thử.
struct KhoTuChoi(Arc<AtomicU32>);

impl KhoVai for KhoTuChoi {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        KhoVaiGia.danh_muc()
    }
    fn mac(&mut self, _: &str, _: &NhanVat, _: &[Vec3], _: bool) -> Result<LuoiVe, String> {
        self.0.fetch_add(1, SeqCst);
        Err(CHE.into())
    }
}

#[test]
fn mon_bi_tu_choi_bao_mot_lan_roi_bo_chon() {
    let lan = Arc::new(AtomicU32::new(0));
    let mut u = UngDungXuong::moi_ghep(NguonGhep { vai: Box::new(KhoTuChoi(lan.clone())), ..NguonGhep::gia() }, None);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    let id = KhoVaiGia.danh_muc()[0].id.clone();
    u.xu_ly(&[Lenh::MacDo { id: id.clone(), mac: true }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    assert!(u.du_an.do_mac.is_empty(), "món không mặc được phải bỏ chọn");
    u.dong_bo_xem();
    assert!(u.xem.chon_do.mon.iter().all(|m| !m.dang_mac), "nút món phải tắt");
    assert_eq!(u.xem_de_dung().loi_moi.unwrap().lines().next(), Some(CHE));
    // thân bị đánh dấu tính lại (như lúc luồng nền dựng xong mặt): không mặc thử lại, không báo thêm
    u.do_thi.danh_dau_tang(TangId::Than);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    let loi = u.nhat_ky.xem().loi;
    assert_eq!((lan.load(SeqCst), loi.len(), loi[0].lan), (1, 1, 1), "{loi:?}");
}
