//! Test tác giả — nút "Xuất GLB…/Xuất VRM…" và xuất người có xương phụ (ghi luật `ghi_chu["xuong_phu"]`):
//! - xuất VRM người 174-xương-kiểu-phụ từ app → Ok, tệp đọc lại được (kiem-vrm 0 lỗi); bản glb cũng đọc lại được;
//! - thiếu ghi chú luật → lỗi có kiểu hiện ra (nhật ký), KHÔNG ra tệp (kể cả tệp tạm);
//! - đường dẫn do app chọn: không ghi đè tệp có sẵn, tên không trùng, cạnh tệp dự án nếu có;
//! - tầng thượng nguồn đang lỗi → `xuat_tep` Err nêu tầng, không xuất nhân vật cũ.
mod tac_gia_nut;

use std::sync::atomic::Ordering;
use std::time::Duration;
use tac_gia_nut::*;
use xuong_app::kieu::{Lenh, LenhXem, LoiApp, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;

fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte)
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .map(|l| format!("{l:?}"))
        .collect()
}

#[test]
fn xuat_vrm_nguoi_xuong_phu_tu_nut_ok_doc_lai_duoc() {
    let thu = thu_muc("phu_ok");
    let nv = nguoi_phu();
    let mut u = app_voi(nv.clone(), thu.clone());
    let p = u.xuat_dang(DangXuat::Vrm).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.parent().unwrap(), thu);
    assert!(p.extension().is_some_and(|e| e == "vrm"), "{p:?}");
    let byte = std::fs::read(&p).expect("tệp vrm phải có");
    assert!(!byte.is_empty());
    let loi = loi_vrm(&byte);
    assert!(loi.is_empty(), "kiem-vrm: {loi:?}");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
    println!("TG xuat_vrm_phu {} byte, {} xương, kiem-vrm lỗi {}", byte.len(), nv.khung.so_xuong(), loi.len());
    // glb của cùng người cũng đọc lại được
    let g = u.xuat_dang(DangXuat::Glb).unwrap_or_else(|e| panic!("{e}"));
    let doc = xuong_glb::kieu::doc_tep(&g).expect("đọc lại GLB");
    assert_eq!(doc.nhan_vat.khung.so_xuong(), nv.khung.so_xuong());
}

#[test]
fn thieu_ghi_chu_xuong_phu_loi_hien_ra_khong_ra_tep() {
    let thu = thu_muc("phu_thieu");
    let mut nv = nguoi_phu();
    nv.ghi_chu.remove("xuong_phu");
    let mut u = app_voi(nv, thu.clone());
    let e = u.xuat_dang(DangXuat::Vrm).expect_err("thiếu ghi chú phải bị chặn");
    let LoiApp::Tep { noi_dung, .. } = &e else { panic!("{e:?}") };
    assert!(noi_dung.contains("xuong_phu"), "lỗi phải nêu ghi chú xuong_phu: {noi_dung}");
    assert_eq!(dem_tep(&thu), 0, "không được ra tệp (kể cả tệp tạm)");
    assert!(u.nhat_ky.so_loi() >= 1 && u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains("xuong_phu")), "{:?}", u.nhat_ky.xem());
    assert!(u.thong_bao_xuat.is_none());
    // glb không cần luật xương phụ → vẫn xuất được từ cùng app
    assert!(u.xuat_dang(DangXuat::Glb).is_ok());
}

#[test]
fn nut_xuat_khong_ghi_de_ten_khong_trung_va_bao_ket_qua() {
    let thu = thu_muc("khong_de");
    let mut u = app_voi(xuong_vrm::gia::nhan_vat_a(), thu.clone());
    let ten = u.nhan_vat_hien_tai().unwrap().ten.clone();
    let goc = xuong_app::ung_dung_xuat::ten_goc_sach(&ten);
    let cu = if goc == "xuong" { thu.join("xuong.glb") } else { thu.join(format!("{goc}.glb")) };
    std::fs::write(&cu, b"CU-KHONG-DUOC-DE").unwrap();
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert_eq!(std::fs::read(&cu).unwrap(), b"CU-KHONG-DUOC-DE", "tệp có sẵn bị ghi đè");
    assert_eq!(dem_tep(&thu), 2, "phải ra đúng một tệp mới");
    let tb = u.thong_bao_xuat.clone().expect("thành công phải có thông báo");
    assert!(tb.contains("đã xuất") && tb.contains(".glb"), "{tb}");
    u.dong_bo_xem();
    assert!(u.xem.thong_tin.trang_thai.contains("đã xuất"), "{}", u.xem.thong_tin.trang_thai);
    // lần nữa: tên khác nữa
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert_eq!(dem_tep(&thu), 3);
    // thư mục xuất không tạo được → lỗi trên bảng lỗi, không panic
    let chan = thu.join("la_tep.txt");
    std::fs::write(&chan, "x").unwrap();
    u.thu_muc_xuat = Some(chan.join("con"));
    let truoc = u.nhat_ky.so_loi();
    assert!(u.xuat_dang(DangXuat::Vrm).is_err());
    assert!(u.nhat_ky.so_loi() > truoc && u.thong_bao_xuat.is_none());
}

#[test]
fn xuat_canh_tep_du_an_theo_ten_du_an() {
    let thu = thu_muc("canh_du_an");
    let mut u = app_voi(xuong_vrm::gia::nhan_vat_a(), thu.join("khong_dung"));
    let da = thu.join("co_gai.xuong.json");
    u.luu(&da).unwrap();
    let p = u.xuat_dang(DangXuat::Vrm).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p, thu.join("co_gai.vrm"), "cạnh tệp dự án, tên theo dự án");
    let p2 = u.xuat_dang(DangXuat::Vrm).unwrap();
    assert_eq!(p2, thu.join("co_gai_2.vrm"));
    assert!(!thu.join("khong_dung").exists(), "có tệp dự án thì không dùng thu_muc_xuat");
}

#[test]
fn tang_thuong_nguon_loi_thi_xuat_tep_err_nen_tang() {
    let thu = thu_muc("tang_loi");
    let (may, hong) = MayHong::moi(xuong_vrm::gia::nhan_vat_a());
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(may), "máy hỏng được"), None);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    let tot = thu.join("tot.glb");
    assert!(u.xuat_tep(&tot).is_ok(), "chưa lỗi thì xuất được");
    hong.store(true, Ordering::SeqCst);
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "x".into(), cu: None, moi: Some(0.5) }]);
    let _ = u.cho_tinh_xong(Duration::from_secs(30));
    assert!(u.nhat_ky.xem().loi.iter().any(|d| d.tang == Some(TangId::Xuong)), "Xuong phải báo lỗi: {:?}", u.nhat_ky.xem());
    assert!(u.nhan_vat_hien_tai().is_some(), "kho còn nhân vật CŨ (đúng chỗ lỗi cũ)");
    let moi = thu.join("cu.glb");
    let e = u.xuat_tep(&moi).expect_err("tầng Xuong lỗi mà vẫn xuất nhân vật cũ");
    assert!(e.to_string().contains("Xuong"), "lỗi phải nêu tầng: {e}");
    assert!(!moi.exists() && u.nhat_ky.so_loi() >= 2);
    // sửa → dự án đổi lại → xuất được
    hong.store(false, Ordering::SeqCst);
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "x".into(), cu: Some(0.5), moi: Some(0.25) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
    assert!(u.xuat_tep(&moi).is_ok(), "{:?}", u.nhat_ky.xem());
}
