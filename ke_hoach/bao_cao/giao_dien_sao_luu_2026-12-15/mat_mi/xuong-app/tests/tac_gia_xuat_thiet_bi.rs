//! Test tác giả — sửa lỗi đợt 9 của nút Xuất:
//! - tên trùng tên thiết bị Windows (CON, PRN, AUX, NUL, COM1–9, LPT1–9, mọi kiểu hoa/thường) được đổi (thêm `_`),
//!   `ghi_tep` từ chối ghi vào tên thiết bị (kể cả có đuôi `AUX.glb`);
//! - nút Xuất với tên thiết bị ra tệp thật, nhanh (không treo);
//! - xuất NỀN (`xuat_nen.bat`): giao diện không chờ, bấm lần hai khi đang xuất → báo "đang xuất" và không chạy chồng,
//!   xong → `thong_bao_xuat`; lỗi → bảng lỗi; tắt `bat` thì nút chạy đồng bộ như cũ.
mod tac_gia_nut;

use std::time::{Duration, Instant};
use tac_gia_nut::*;
use xuong_app::ghep::xuat::{ghi_tep, la_ten_goc_thiet_bi, la_ten_thiet_bi};
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::ung_dung_xuat::ten_goc_sach;
use xuong_bang::kieu::DangXuat;

#[test]
fn ten_thiet_bi_duoc_doi_va_ten_thuong_giu_nguyen() {
    for t in ["CON", "prn", "Aux", "NUL", "COM1", "com9", "LPT1", "lpt9", "AUX.glb", "COM¹"] {
        assert!(la_ten_goc_thiet_bi(t), "{t} phải là thiết bị");
    }
    for t in ["AUX_", "COM0", "COM10", "LPT", "CONSOLE", "nguoi", "xuong", "AU", "COM", ""] {
        assert!(!la_ten_goc_thiet_bi(t), "{t} không phải thiết bị");
    }
    for (vao, ra) in [("AUX", "AUX_"), ("com1", "com1_"), ("Lpt9", "Lpt9_"), ("nul", "nul_"), ("AUX.glb", "AUX_glb"), ("Người đẹp", "Người_đẹp"), ("", "xuong"), ("COM10", "COM10")] {
        let kq = ten_goc_sach(vao);
        assert_eq!(kq, ra, "ten_goc_sach({vao:?})");
        assert!(!la_ten_goc_thiet_bi(&kq));
    }
}

#[test]
fn ghi_tep_tu_choi_ten_thiet_bi() {
    let t = thu_muc("ghi_tb");
    for ten in ["AUX", "aux.glb", "COM1.vrm", "NUL.glb"] {
        let p = t.join(ten);
        assert!(la_ten_thiet_bi(&p));
        let t0 = Instant::now();
        let e = ghi_tep(&p, b"x", true).expect_err("phải từ chối tên thiết bị");
        assert!(e.contains("thiết bị") && t0.elapsed() < Duration::from_secs(2), "{ten}: {e}");
    }
    assert!(dem_tep(&t) == 0, "không được ra tệp nào");
    assert!(!la_ten_thiet_bi(&t.join("nguoi.glb")));
    ghi_tep(&t.join("nguoi.glb"), b"ok", true).unwrap();
}

#[test]
fn nut_xuat_ten_thiet_bi_ra_tep_that_nhanh() {
    for ten in ["AUX", "con", "LPT1"] {
        let t = thu_muc("nut_tb");
        let mut nv = xuong_vrm::gia::nhan_vat_a();
        nv.ten = ten.to_string();
        let mut u = app_voi(nv, t.clone());
        let t0 = Instant::now();
        let p = u.xuat_dang(DangXuat::Glb).unwrap_or_else(|e| panic!("{ten}: {e}"));
        assert!(t0.elapsed() < Duration::from_secs(5) && p.is_file(), "{ten}: {p:?}");
        assert_eq!(p.file_name().unwrap().to_string_lossy(), format!("{ten}_.glb"));
    }
}

#[test]
fn xuat_nen_khong_cho_khong_chong_va_bao_ket_qua() {
    let t = thu_muc("nen");
    let mut u = app_voi(xuong_vrm::gia::nhan_vat_a(), t.clone());
    u.xuat_nen.bat = true;
    let ten = xuong_app::ung_dung_xuat::ten_goc_sach(&u.nhan_vat_hien_tai().unwrap().ten);
    let t0 = Instant::now();
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert!(u.dang_xuat_nen() && u.thong_bao_xuat.as_deref().is_some_and(|s| s.contains("đang xuất")));
    // bấm nữa khi đang xuất: báo đang xuất, không bắt đầu lượt thứ hai
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
    assert!(u.thong_bao_xuat.as_deref().is_some_and(|s| s.contains("đang xuất")), "{:?}", u.thong_bao_xuat);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)), "xuất nền không xong");
    let _ = t0;
    let tb = u.thong_bao_xuat.clone().expect("xong phải có thông báo");
    assert!(tb.starts_with("đã xuất") && tb.contains(&format!("{ten}.glb")), "{tb}");
    assert!(t.join(format!("{ten}.glb")).is_file() && !t.join(format!("{ten}.vrm")).exists(), "{:?}", dem_tep(&t));
    assert!(!u.dang_xuat_nen());
    // xong rồi bấm lại được (tên mới, không đè)
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
    assert!(t.join(format!("{ten}_2.glb")).is_file());
}

#[test]
fn xuat_nen_loi_vao_bang_loi_va_tat_thi_dong_bo() {
    let t = thu_muc("nen_loi");
    let la_tep = t.join("la_tep.txt");
    std::fs::write(&la_tep, "x").unwrap();
    let mut u = app_voi(xuong_vrm::gia::nhan_vat_a(), la_tep.join("con"));
    u.xuat_nen.bat = true;
    let truoc = u.nhat_ky.so_loi();
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
    assert!(u.nhat_ky.so_loi() > truoc && u.thong_bao_xuat.is_none() && !u.dang_xuat_nen());
    // tắt xuất nền: đồng bộ, xong ngay sau xu_ly
    u.xuat_nen.bat = false;
    u.thu_muc_xuat = Some(t.join("ra"));
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert!(!u.dang_xuat_nen() && u.thong_bao_xuat.is_some() && dem_tep(&t.join("ra")) == 1);
}
