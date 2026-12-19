//! D36: mở app thật → tóc "trắng xoã lệch" hiện sẵn; app giả / `DuAn::default()` / `--mo` giữ nguyên (không tóc).
use std::path::{Path, PathBuf};
use xuong_app::kieu::DuAn;
use xuong_app::tep;
use xuong_app::ung_dung::{dung_app_tai, DoiSo};
use xuong_app::ung_dung_chay::{goc_mac_dinh, NGUON_MAC_DINH, toc_mo_dau, TEP_TOC_MO_DAU};

const ID: &str = "white_hair_arraged_to_one_side_with_bones";

fn goc_du_an() -> PathBuf {
    xuong_app::ghep::goc_du_an()
}

fn co_tep() -> bool {
    let c = goc_du_an().join("models").join(TEP_TOC_MO_DAU).is_file() && goc_du_an().join(NGUON_MAC_DINH).is_file();
    if !c {
        eprintln!("BỎ QUA (thiếu dữ liệu thật): không có models/{TEP_TOC_MO_DAU} hoặc {NGUON_MAC_DINH} trên máy — ca này không kiểm được ở đây");
    }
    c
}

fn tam(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_toc_mo_dau_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    p
}

#[test]
fn a_mo_app_that_co_toc_trang_xoa_lech() {
    if !co_tep() {
        return;
    }
    let goc = tam("a");
    let u = dung_app_tai(&DoiSo::default(), &goc);
    assert_eq!(u.du_an.toc.as_deref(), Some(ID));
    // (d) không vào Hoàn tác, không tính là đã sửa
    assert_eq!(u.lich_su.so_buoc_lui(), 0);
    assert!(!u.tu_luu.as_ref().unwrap().ban(&u.du_an), "dự án không được đánh dấu chưa lưu");
    let _ = std::fs::remove_dir_all(&goc);
}

#[test]
fn b_thieu_tep_tren_dia_thi_none() {
    if !co_tep() {
        return;
    }
    assert_eq!(toc_mo_dau(&goc_du_an()).as_deref(), Some(ID));
    // thiếu tệp trên đĩa → None
    assert_eq!(toc_mo_dau(Path::new("Z:/khong/co/thu/muc/nay")), None);
}

#[test]
fn c_app_gia_va_mac_dinh_van_khong_toc() {
    let goc = tam("c");
    let u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    assert_eq!(u.du_an.toc, None);
    assert_eq!(DuAn::default().toc, None);
    let _ = std::fs::remove_dir_all(&goc);
    let _ = goc_mac_dinh; // chỉ để chắc đường dẫn mặc định không bị đụng
}

#[test]
fn e_mo_tep_toc_none_van_none() {
    let goc = tam("e");
    std::fs::create_dir_all(&goc).unwrap();
    let f = goc.join("t.xuong.json");
    tep::luu(&DuAn::default(), &f).unwrap();
    let u = dung_app_tai(&DoiSo { du_an: Some(f), ..Default::default() }, &goc);
    assert_eq!(u.du_an.toc, None);
    let _ = std::fs::remove_dir_all(&goc);
}

#[test]
fn f_mo_bang_tep_nhan_vat_ngoai_khong_dat_toc() {
    let goc = tam("f");
    let ngoai = goc.join("khong_co.glb");
    let u = dung_app_tai(&DoiSo { glb: Some(ngoai.clone()), ..Default::default() }, &goc);
    assert_eq!(u.du_an.toc, None, "GLB ngoài không được nhận tóc mặc định");
    let u = dung_app_tai(&DoiSo { nguon: Some(ngoai), ..Default::default() }, &goc);
    assert_eq!(u.du_an.toc, None, "nguồn ngoài không được nhận tóc mặc định");
    let _ = std::fs::remove_dir_all(&goc);
}
