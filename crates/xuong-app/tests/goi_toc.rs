//! Gói kiểu tóc lúc app đang chạy (`src/goi/toc.rs` + `ghep/toc_that.rs`): app dựng trong tiến trình (không cửa sổ),
//! thư mục gói tạm riêng mỗi test, nhịp gọi thẳng `nhip_goi` (không ngủ chờ). Thân giả + kho tóc thật cho danh sách và
//! lỗi; `#[ignore]`: thân Antonia thật để so lưới tóc (cần dữ liệu `D:\single-person-v4`).
use std::path::{Path, PathBuf};
use std::time::Duration;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;

const HAN: Duration = Duration::from_secs(600);

/// Mốc: (mã, tên) 5 kiểu sinh, đúng thứ tự (chép từ bảng `KIEU_SINH` cũ).
const MOC: [(&str, &str); 5] = [
    ("sinh_ngang_cam", "Ngắn ngang cằm"),
    ("sinh_mai_ngang", "Ngang vai, mái trước"),
    ("sinh_dai_thang", "Dài thẳng, rẽ ngôi"),
    ("sinh_dai_song", "Dài gợn sóng"),
    ("sinh_bui_cao", "Búi cao"),
];

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_goi_toc_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) -> PathBuf {
    let d = goc.join("toc").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    let tep = d.join("goi.toml");
    std::fs::write(&tep, nd).unwrap();
    tep
}

/// Gói thứ 6: như "Ngắn ngang cằm", `y_ngon` tuỳ chọn.
fn goi_thu(y_ngon: &str) -> String {
    format!("ten = \"Tóc thử\"\nthu_tu = 6\ny_ngon = {y_ngon}\nlech_ngon = 0.03\nphong = 0.014\ncup = 0.8\nngoi = 0.018\n")
}

/// App trên nguồn `n` (tóc thật), nối thư mục gói `goc`.
fn app_voi(mut n: NguonGhep, goc: &Path) -> UngDungXuong {
    n.toc = Box::new(KhoTocThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(Some(goc.to_path_buf()));
    u
}

fn ma_ten(u: &UngDungXuong) -> Vec<(String, String)> {
    u.xem.chon_toc.kieu.iter().map(|k| (k.id.clone(), k.ten.clone())).collect()
}

fn doi(u: &mut UngDungXuong, id: &str) {
    u.xu_ly(&[Lenh::ChonToc { cu: u.du_an.toc.clone(), moi: Some(id.into()) }]);
    u.cho_tinh_xong(HAN);
}

fn co_loi(u: &UngDungXuong, chu: &str) -> bool {
    u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains(chu))
}

#[test]
fn mac_dinh_trung_moc_them_goi_6() {
    let goc = thu_muc("them");
    let mut u = app_voi(NguonGhep::gia(), &goc);
    let ds = ma_ten(&u);
    assert_eq!(ds.len(), 7, "2 kiểu tệp + 5 kiểu sinh: {ds:?}");
    let sinh: Vec<(&str, &str)> = ds[2..].iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(sinh, MOC);
    assert!(u.xem.chon_toc.kieu.iter().all(|k| k.anh_nho.is_some()), "7 kiểu mặc định đều có ảnh nhỏ");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    u.nhip_goi(false);
    let k = u.xem.chon_toc.kieu.last().unwrap();
    assert_eq!((k.id.as_str(), k.ten.as_str()), ("sinh_thu", "Tóc thử"));
    assert!(k.anh_nho.is_none(), "kiểu chỉ có trên đĩa: không ảnh");
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn xoa_goi_dang_doi_bao_khong_co_kieu() {
    let goc = thu_muc("xoa");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    let mut u = app_voi(NguonGhep::gia(), &goc);
    doi(&mut u, "sinh_thu");
    assert!(!co_loi(&u, "không có kiểu tóc"), "kiểu có trong gói: không báo thiếu");
    std::fs::remove_dir_all(goc.join("toc").join("sinh_thu")).unwrap();
    u.nhip_goi(false);
    u.nhip_goi(false); // gói vắng hai nhịp liên tiếp mới tính là xoá
    assert_eq!(u.xem.chon_toc.kieu.len(), 7);
    u.cho_tinh_xong(HAN);
    assert!(co_loi(&u, "không có kiểu tóc \"sinh_thu\""), "{:?}", u.nhat_ky.xem().loi);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn goi_hong_hai_nhip_mot_dong_danh_sach_giu() {
    let goc = thu_muc("hong");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    let mut u = app_voi(NguonGhep::gia(), &goc);
    let truoc = ma_ten(&u);
    ghi(&goc, "sinh_thu", "ten = \"Tóc thử\"\ny_ngon = [hỏng");
    u.nhip_goi(false);
    assert_eq!(u.nhat_ky.so_loi(), 0, "hỏng một nhịp: chưa báo");
    u.nhip_goi(false);
    assert_eq!(u.nhat_ky.so_loi(), 1, "hỏng hai nhịp: đúng một dòng");
    assert!(co_loi(&u, "gói hỏng"));
    assert_eq!(ma_ten(&u), truoc, "gói hỏng: danh sách giữ bản đọc được gần nhất");
    std::fs::remove_dir_all(&goc).ok();
}

/// Đổi nguồn giữa chừng (`doi_nguon`): nguồn mới thấy ngay gói đĩa đã nạp.
#[test]
fn doi_nguon_van_thay_goi_dia() {
    let goc = thu_muc("doi_nguon");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    let mut u = app_voi(NguonGhep::gia(), &goc);
    assert_eq!(u.xem.chon_toc.kieu.len(), 8);
    let mut n = NguonGhep::gia();
    n.toc = Box::new(KhoTocThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    u.doi_nguon(n);
    assert_eq!(u.xem.chon_toc.kieu.last().map(|k| k.id.as_str()), Some("sinh_thu"));
    doi(&mut u, "sinh_thu");
    assert!(!co_loi(&u, "không có kiểu tóc"), "kho của nguồn mới có gói đĩa: {:?}", u.nhat_ky.xem().loi);
    std::fs::remove_dir_all(&goc).ok();
}

/// Thế hệ đồ thị: tăng khi (và chỉ khi) có tầng bị đánh dấu bẩn.
fn the_he(u: &UngDungXuong) -> u64 {
    u.do_thi.the_he()
}

/// Gói `sinh_thu` đang đội; mỗi lần sửa gói rồi `nhip_goi`: chỉ số liệu kiểu đang đội đổi mới làm tầng Toc bẩn.
#[test]
fn sua_goi_dang_doi_ban_toc_con_lai_khong() {
    let goc = thu_muc("ban");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    ghi(&goc, "sinh_khac", &goi_thu("0.01").replace("Tóc thử", "Tóc khác"));
    let mut u = app_voi(NguonGhep::gia(), &goc);
    doi(&mut u, "sinh_thu");
    let h0 = the_he(&u);
    ghi(&goc, "sinh_thu", &goi_thu("0.10"));
    u.nhip_goi(false);
    assert!(the_he(&u) > h0, "sửa y_ngon của kiểu đang đội: tầng Toc bẩn");
    assert!(u.do_thi.ban().contains(&TangId::Toc));
    u.cho_tinh_xong(HAN);
    let h1 = the_he(&u);
    ghi(&goc, "sinh_thu", &goi_thu("0.10").replace("Tóc thử", "Tóc đổi tên"));
    u.nhip_goi(false);
    ghi(&goc, "sinh_thu", &goi_thu("0.10").replace("thu_tu = 6", "thu_tu = 1"));
    u.nhip_goi(false);
    ghi(&goc, "sinh_khac", &goi_thu("0.05").replace("Tóc thử", "Tóc khác"));
    u.nhip_goi(false);
    assert_eq!(the_he(&u), h1, "đổi tên / thu_tu / sửa gói khác: tầng Toc không bẩn");
    assert!(!co_loi(&u, "gói hỏng"), "{:?}", u.nhat_ky.xem().loi); // (thân giả không có xương Head: lỗi tầng Toc là bình thường)
    std::fs::remove_dir_all(&goc).ok();
}

fn luoi_toc(u: &UngDungXuong) -> Vec<[f32; 3]> {
    let k = u.kho.get(&TangId::Toc).expect("có kết quả tầng tóc");
    k.luoi.iter().flat_map(|l| l.vi_tri.iter().map(|p| p.to_array())).collect()
}

/// Sửa `y_ngon` của kiểu đang đội → lưới tóc khác; gói hỏng → tóc giữ nguyên.
#[test]
#[ignore = "cần thân Antonia thật"]
fn sua_goi_dang_doi_doi_luoi_hong_thi_giu() {
    let goc_da = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc_da)).expect("nạp Antonia");
    let goc = thu_muc("sua");
    ghi(&goc, "sinh_thu", &goi_thu("-0.04"));
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(Some(goc.clone()));
    doi(&mut u, "sinh_thu");
    assert!(!u.nhat_ky.xem().loi.iter().any(|d| d.tang == Some(TangId::Toc)), "{:?}", u.nhat_ky.xem().loi);
    let l0 = luoi_toc(&u);
    assert!(!l0.is_empty());
    ghi(&goc, "sinh_thu", &goi_thu("0.10"));
    u.nhip_goi(false);
    u.cho_tinh_xong(HAN);
    let l1 = luoi_toc(&u);
    assert!(!l1.is_empty() && l1 != l0, "sửa y_ngon: lưới tóc phải khác");
    ghi(&goc, "sinh_thu", "ten = [hỏng");
    u.nhip_goi(false);
    u.nhip_goi(false);
    u.cho_tinh_xong(HAN);
    assert_eq!(luoi_toc(&u), l1, "gói hỏng: tóc giữ nguyên");
    std::fs::remove_dir_all(&goc).ok();
}
