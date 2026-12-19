//! Thư viện mẫu THẬT trong app (nối GD-5.1), không cửa sổ: thư mục mẫu trong thư mục tạm hệ thống → quét lúc nạp,
//! danh mục + ảnh nhỏ (PNG giải mã bằng xuong-anh) vào bảng; mẫu/ảnh hỏng → bảng lỗi; áp mẫu = 1 bước hoàn tác.
//! Tệp thử để lại trong thư mục tạm (không xoá file nào).
use std::fs;
use std::path::PathBuf;
use xuong_app::kieu::*;
use xuong_bang::kieu::AnhRgba8;
use xuong_app::thu_vien;
use xuong_app::thu_vien_anh::duong_anh;
use xuong_app::ung_dung::{doi_so, UngDungXuong};
use xuong_app::ung_dung_thu_vien::{chon_thu_muc, giai_ma_png};

fn thu_muc_tam(ten: &str) -> PathBuf {
    let ns = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("xuong_app_{ten}_{}_{ns}", std::process::id()))
}

/// Thư viện: 1 mẫu thân có ảnh PNG, 1 mẫu tóc có ảnh hỏng, 1 mẫu mặt hỏng. Trả (gốc, id thân, id tóc, ảnh thân).
fn dung_thu_vien() -> (PathBuf, String, String, AnhRgba8) {
    let goc = thu_muc_tam("thu_vien");
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), 0.7);
    let than = thu_vien::luu_mau(&goc, "than", "Cao", &d).unwrap();
    let anh = xuong_anh::gia::ban_co(8, 6, 2);
    fs::write(duong_anh(&than), xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
    let mut d2 = DuAn::default();
    d2.toc = Some("toc_3".into());
    let toc = thu_vien::luu_mau(&goc, "toc", "Toc 3", &d2).unwrap();
    fs::write(duong_anh(&toc), b"khong phai png").unwrap();
    fs::create_dir_all(goc.join("mat")).unwrap();
    fs::write(goc.join("mat").join("hong.json"), "{ không phải json").unwrap();
    (goc, than.id, toc.id, anh)
}

#[test]
fn nap_thu_vien_that_kem_anh_nho() {
    let (goc, id_than, id_toc, anh) = dung_thu_vien();
    let mut u = UngDungXuong::gia(0);
    assert_eq!(u.nap_thu_vien(&goc), 2, "2 mẫu tốt, mẫu hỏng bị bỏ");
    assert_eq!(u.goc_thu_vien.as_deref(), Some(goc.as_path()));
    let mau = &u.xem.thu_vien.mau;
    assert_eq!(mau.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec![id_than.as_str(), id_toc.as_str()]);
    assert_eq!(mau[0].anh_nho.as_ref(), Some(&anh), "ảnh nhỏ giải mã bằng xuong-anh phải trùng từng byte");
    assert_eq!(mau[1].anh_nho, None, "ảnh hỏng → không ảnh");
    let loi = u.nhat_ky.xem().loi;
    assert!(loi.iter().any(|l| l.noi_dung.contains("hong.json")), "mẫu hỏng phải vào bảng lỗi: {loi:?}");
    assert!(loi.iter().any(|l| l.noi_dung.contains("ảnh nhỏ")), "ảnh hỏng phải vào bảng lỗi: {loi:?}");
    assert_eq!(u.kho_anh_nho.so_lan_giai_ma, 2);
}

#[test]
fn ap_mau_mot_buoc_hoan_tac() {
    let (goc, id_than, id_toc, _) = dung_thu_vien();
    let mut u = UngDungXuong::gia(0);
    u.nap_thu_vien(&goc);
    let truoc = u.du_an.clone();
    assert!(u.ap_mau(&id_than));
    assert_eq!(u.lich_su.so_buoc_lui(), 1);
    assert_eq!(u.du_an.than.get("Chiều cao"), Some(&0.7));
    assert!(!u.ap_mau("khong/co"));
    // bảng phát ApMau (như bảng Thư viện dựng từ `xem`) → cũng đúng 1 bước
    u.dong_bo_xem();
    let m = u.xem.thu_vien.mau.iter().find(|m| m.id == id_toc).unwrap().clone();
    let cu = xuong_bang::thu_vien::cu_cho(&u.xem.thu_vien.hien_tai, &m.noi_dung);
    u.xu_ly(&[Lenh::ApMau { cu: Box::new(cu), moi: Box::new(m.noi_dung) }]);
    assert_eq!(u.lich_su.so_buoc_lui(), 2);
    assert_eq!(u.du_an.toc.as_deref(), Some("toc_3"));
    assert!(u.hoan_tac() && u.hoan_tac());
    assert_eq!(u.du_an, truoc, "hoàn tác 2 lần về đúng ban đầu");
}

#[test]
fn chon_thu_muc_doi_so_thang_bien_moi_truong() {
    let a = PathBuf::from("a");
    assert_eq!(chon_thu_muc(Some(&a), Some("b".into())), Some(a.clone()));
    assert_eq!(chon_thu_muc(None, Some("b".into())), Some(PathBuf::from("b")));
    assert_eq!(chon_thu_muc(None, Some("".into())), None, "biến rỗng = không có");
    assert_eq!(chon_thu_muc(None, None), None);
    let d = doi_so(&["--thu-vien".into(), "mau".into(), "--gia".into()]);
    assert_eq!((d.thu_vien, d.gia), (Some(PathBuf::from("mau")), true));
    assert!(giai_ma_png(b"rac").is_err());
}

#[test]
fn thu_muc_khong_co_bao_loi_giu_danh_muc() {
    let mut u = UngDungXuong::gia(0);
    let cu = u.xem.thu_vien.mau.clone();
    assert_eq!(u.nap_thu_vien(&thu_muc_tam("khong_co")), 0);
    assert_eq!(u.xem.thu_vien.mau, cu, "danh mục bảng giữ nguyên");
    assert_eq!(u.nhat_ky.so_loi(), 1);
}
