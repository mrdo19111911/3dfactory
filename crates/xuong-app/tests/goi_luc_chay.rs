//! Gói đèn đổi lúc app đang chạy (`src/goi/mod.rs`): app dựng trong tiến trình (tầng giả, không cửa sổ), thư mục gói
//! tạm riêng mỗi test. Nhịp điều khiển bằng `buoc_goi(bay_gio giả)`, không ngủ 0,5 giây thật.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;

/// Thư mục gói tạm mới (xoá bản cũ do chính test này để lại).
fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_goi_luc_chay_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) -> PathBuf {
    let d = goc.join("anh_sang").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    let tep = d.join("goi.toml");
    std::fs::write(&tep, nd).unwrap();
    tep
}

fn goi_den(ten: &str, cuong_do: &str) -> String {
    format!("ten = \"{ten}\"\nthu_tu = 4\nmoi_truong = 0.5\n[[den]]\nhuong = [0.0, -1.0, 0.0]\ncuong_do = {cuong_do}\nbong = true\n")
}

fn app(goc: &Path) -> UngDungXuong {
    let mut u = UngDungXuong::gia(0);
    u.dat_goc_goi(Some(goc.to_path_buf()));
    u
}

fn ten(u: &UngDungXuong) -> Vec<String> {
    u.xem.goc_nhin.ds_anh_sang.iter().map(|(_, t)| t.clone()).collect()
}

#[test]
fn sua_goi_dang_chon_doi_den_theo_nhip() {
    let goc = thu_muc("sua");
    ghi(&goc, "toi", &goi_den("Tối", "1.0"));
    let mut u = app(&goc);
    u.chon_anh_sang("toi");
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.0);
    let t0 = Instant::now();
    u.buoc_goi(t0); // nhịp đầu: dò ngay
    ghi(&goc, "toi", &goi_den("Tối", "2.25"));
    u.buoc_goi(t0 + Duration::from_millis(100));
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.0, "chưa đủ 0,5 s: chưa dò");
    u.buoc_goi(t0 + Duration::from_millis(600));
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 2.25, "gói đang chọn đổi → đèn tính lại ngay");
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn them_goi_thu_tu_danh_sach_4_ten() {
    let goc = thu_muc("them");
    let mut u = app(&goc);
    assert_eq!(ten(&u), ["Đều", "1 đèn", "2 đèn"]);
    ghi(&goc, "toi", &goi_den("Tối", "1.0"));
    u.nhip_goi(false);
    assert_eq!(ten(&u), ["Đều", "1 đèn", "2 đèn", "Tối"]);
    assert_eq!(u.xem.goc_nhin.anh_sang, "deu", "thêm gói không đổi gói đang chọn");
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn xoa_goi_dang_chon_ve_deu() {
    let goc = thu_muc("xoa");
    ghi(&goc, "toi", &goi_den("Tối", "1.0"));
    let mut u = app(&goc);
    u.chon_anh_sang("toi");
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi");
    std::fs::remove_dir_all(goc.join("anh_sang").join("toi")).unwrap();
    u.nhip_goi(false);
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi", "vắng một nhịp: chưa tính là xoá");
    u.nhip_goi(false);
    assert_eq!(u.xem.goc_nhin.anh_sang, "deu");
    assert_eq!(ten(&u), ["Đều", "1 đèn", "2 đèn"]);
    assert!(u.canh.anh_sang.den.is_empty() && u.canh.anh_sang.moi_truong == 1.0, "đèn của cảnh về Đều");
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn tep_hong_mot_nhip_im_hai_nhip_mot_dong() {
    let goc = thu_muc("hong");
    ghi(&goc, "toi", &goi_den("Tối", "1.0"));
    let mut u = app(&goc);
    u.chon_anh_sang("toi");
    let tep = ghi(&goc, "toi", "ten = \"Tối\"\nmoi_truong = ");
    u.nhip_goi(false);
    assert_eq!(u.nhat_ky.so_loi(), 0, "hỏng một nhịp (có thể đang ghi dở): chưa báo");
    u.nhip_goi(false);
    u.nhip_goi(false);
    assert_eq!(u.nhat_ky.so_loi(), 1, "hỏng hai nhịp: đúng một dòng");
    let dong = &u.nhat_ky.xem().loi[0].noi_dung;
    assert!(dong.contains(&tep.display().to_string()), "dòng lỗi có đường dẫn tệp: {dong}");
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.0, "giữ bản tốt gần nhất");
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi");
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn khong_thu_muc_goi_chi_goi_nhung() {
    let mut u = UngDungXuong::gia(0);
    u.nhip_goi(false);
    assert_eq!(ten(&u), ["Đều", "1 đèn", "2 đèn"]);
    assert_eq!(u.xem.goc_nhin.anh_sang, "deu");
    assert!(u.goi.goc.is_none());
    assert_eq!(u.nhat_ky.so_loi(), 0, "không dòng lỗi");
}

#[test]
fn hai_goi_trung_ten_hien_kem_ma() {
    let goc = thu_muc("trung_ten");
    ghi(&goc, "toi_a", &goi_den("Tối", "1.0"));
    ghi(&goc, "toi_b", &goi_den("Tối", "2.0"));
    let u = app(&goc);
    let t = ten(&u);
    assert_eq!(&t[..3], ["Đều", "1 đèn", "2 đèn"], "tên không trùng giữ nguyên");
    assert_eq!(&t[3..], ["Tối (toi_a)", "Tối (toi_b)"], "tên trùng: hai dòng khác nhau, đều chứa mã");
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn tep_vang_mot_nhip_roi_co_lai_giu_lua_chon() {
    let goc = thu_muc("vang");
    let tep = ghi(&goc, "toi", &goi_den("Tối", "1.5"));
    let mut u = app(&goc);
    u.chon_anh_sang("toi");
    std::fs::remove_file(&tep).unwrap(); // trình soạn thảo lưu kiểu "xoá rồi tạo lại"
    u.nhip_goi(false);
    ghi(&goc, "toi", &goi_den("Tối", "1.5"));
    u.nhip_goi(false);
    u.nhip_goi(false);
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi", "lựa chọn giữ nguyên");
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.5);
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn doi_nguon_giu_den_dang_chon_va_bang_mau() {
    let goc = thu_muc("doi_nguon");
    ghi(&goc, "toi", &goi_den("Tối", "1.5"));
    let mat = goc.join("mau").join("mat");
    std::fs::create_dir_all(&mat).unwrap();
    std::fs::write(mat.join("goi.toml"), "[[mau]]\nten = \"Đĩa\"\nrgb = [0.3, 0.3, 0.3]\n").unwrap();
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    u.dat_goc_goi(Some(goc.clone()));
    u.chon_anh_sang("toi");
    u.doi_nguon(NguonGhep::gia());
    assert_eq!(u.xem.goc_nhin.anh_sang, "toi");
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.5);
    assert!(ten(&u).iter().any(|t| t == "Tối"), "{:?}", ten(&u));
    u.dong_bo_xem();
    let o: Vec<&str> = u.xem.tao_than.bang_mau.mat.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(o, ["Đĩa"], "bảng màu từ gói đĩa còn nguyên");
    std::fs::remove_dir_all(&goc).ok();
}
