//! Gói bộ đồ lúc app đang chạy (`src/goi/bo_do.rs` + `ghep/vai_that.rs`): danh sách = mọi gói `do/` (không lọc theo
//! tệp may sẵn, K8). Thân giả + kho đồ thật cho danh sách; `#[ignore]`: thân Antonia + `do_mac` thật cho luật nhận thân.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xuong_app::ghep::vai_that::KhoVaiThat;
use std::time::Duration;
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::{KhoVai, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};
use xuong_nguon::{doc_ncm, kieu::MayHinh};

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_goi_do_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) {
    let d = goc.join("do").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("goi.toml"), nd).unwrap();
}

fn app_voi(goc: &Path) -> UngDungXuong {
    let mut n = NguonGhep::gia();
    n.vai = Box::new(KhoVaiThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(Some(goc.to_path_buf()));
    u
}

fn ma_ten(u: &UngDungXuong) -> Vec<(String, String)> {
    u.xem.chon_do.mon.iter().map(|m| (m.id.clone(), m.ten.clone())).collect()
}

fn cap(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

const HAN: Duration = Duration::from_secs(600);

fn mac(u: &mut UngDungXuong, id: &str) {
    u.xu_ly(&[Lenh::MacDo { id: id.into(), mac: true }]);
    u.cho_tinh_xong(HAN);
}

/// Xoá gói trên đĩa rồi dò hai nhịp (đúng với cả luật xoá cũ lẫn luật "vắng hai nhịp").
fn xoa_goi(u: &mut UngDungXuong, goc: &Path, ma: &str) {
    std::fs::remove_dir_all(goc.join("do").join(ma)).unwrap();
    u.nhip_goi(false);
    u.nhip_goi(false);
}

fn co_loi(u: &UngDungXuong, chu: &str) -> bool {
    u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains(chu))
}

/// Bộ đang mặc: xoá gói → Vai bẩn; thêm lại → Vai bẩn lần nữa; gói khác / đổi tên / thu_tu → không bẩn.
#[test]
fn bo_dang_mac_xoa_them_lai_ban_vai() {
    let goc = thu_muc("ban");
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\nthu_tu = 3\n");
    let mut u = app_voi(&goc);
    u.cho_tinh_xong(HAN);
    // thân giả + kho giả không mặc nổi (tầng Vai tự bỏ chọn món không mặc được): đặt thẳng "đang mặc" vào dự án
    u.du_an.do_mac.insert("vay_thu".into());
    let h0 = u.do_thi.the_he();
    xoa_goi(&mut u, &goc, "vay_thu");
    assert!(u.do_thi.the_he() > h0 && u.do_thi.ban().contains(&TangId::Vai), "xoá gói bộ đang mặc: Vai bẩn");
    u.cho_tinh_xong(HAN);
    assert!(co_loi(&u, "không có món đồ \"vay_thu\""), "{:?}", u.nhat_ky.xem().loi);
    let h1 = u.do_thi.the_he();
    u.nhat_ky.xoa(); // lỗi cũ không lẫn vào lần tính lại sau
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\nthu_tu = 3\n");
    u.nhip_goi(false);
    assert!(u.do_thi.the_he() > h1 && u.do_thi.ban().contains(&TangId::Vai), "thêm lại gói: Vai bẩn lần nữa");
    u.cho_tinh_xong(HAN);
    assert!(!co_loi(&u, "không có món đồ \"vay_thu\""), "hết lỗi thiếu món: {:?}", u.nhat_ky.xem().loi);
    u.du_an.do_mac.insert("vay_thu".into()); // tầng Vai vừa bỏ chọn (mặc không nổi): đặt lại
    let h2 = u.do_thi.the_he();
    ghi(&goc, "vay_khac", "ten = \"Váy khác\"\n");
    u.nhip_goi(false);
    ghi(&goc, "vay_thu", "ten = \"Váy đổi tên\"\nthu_tu = 3\n");
    u.nhip_goi(false);
    ghi(&goc, "vay_thu", "ten = \"Váy đổi tên\"\nthu_tu = 9\n");
    u.nhip_goi(false);
    assert_eq!(u.do_thi.the_he(), h2, "gói khác / đổi tên / đổi thu_tu: Vai không bẩn");
    assert!(ma_ten(&u).contains(&("vay_thu".into(), "Váy đổi tên".into())));
    std::fs::remove_dir_all(&goc).ok();
}

/// Bộ KHÔNG mặc: xoá gói không đụng tầng Vai.
#[test]
fn bo_khong_mac_xoa_goi_khong_ban_vai() {
    let goc = thu_muc("khong_mac");
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\n");
    let mut u = app_voi(&goc);
    u.cho_tinh_xong(HAN);
    let h = u.do_thi.the_he();
    xoa_goi(&mut u, &goc, "vay_thu");
    assert_eq!(u.do_thi.the_he(), h);
    assert_eq!(ma_ten(&u).len(), 2);
    std::fs::remove_dir_all(&goc).ok();
}

/// Đổi nguồn khi có gói đồ trên đĩa: danh sách đồ của nguồn mới có gói đó.
#[test]
fn doi_nguon_van_thay_goi_do_dia() {
    let goc = thu_muc("doi_nguon");
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\nthu_tu = 3\n");
    let mut u = app_voi(&goc);
    assert_eq!(ma_ten(&u).len(), 3);
    let mut n = NguonGhep::gia();
    n.vai = Box::new(KhoVaiThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    u.doi_nguon(n);
    assert_eq!(ma_ten(&u).last(), Some(&("vay_thu".to_string(), "Váy thử".to_string())));
    mac(&mut u, "vay_thu");
    assert!(!co_loi(&u, "không có món đồ"), "kho của nguồn mới có gói đĩa: {:?}", u.nhat_ky.xem().loi);
    std::fs::remove_dir_all(&goc).ok();
}

/// Trọn kịch bản trên thân Antonia thật: mặc → xoá gói → tính lại (báo thiếu) → thêm lại → áo có lưới, hết lỗi.
#[test]
#[ignore = "cần thân Antonia + quan_ao thật"]
fn mac_xoa_goi_them_lai_ao_tro_ve() {
    let goc_da = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc_da)).expect("nạp Antonia");
    let goc = thu_muc("that");
    ghi(&goc, "kimono", "ten = \"Kimono thử\"\nthu_tu = 3\n");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(Some(goc.clone()));
    mac(&mut u, "kimono");
    let co_luoi = |u: &UngDungXuong| u.kho.get(&TangId::Vai).is_some_and(|k| k.luoi.iter().any(|l| !l.vi_tri.is_empty()));
    assert!(co_luoi(&u), "mặc xong có lưới: {:?}", u.nhat_ky.xem().loi);
    xoa_goi(&mut u, &goc, "kimono");
    u.cho_tinh_xong(HAN);
    assert!(co_loi(&u, "không có món đồ \"kimono\""), "{:?}", u.nhat_ky.xem().loi);
    u.nhat_ky.xoa();
    ghi(&goc, "kimono", "ten = \"Kimono thử\"\nthu_tu = 3\n");
    u.nhip_goi(false);
    u.cho_tinh_xong(HAN);
    assert!(!co_loi(&u, "không có món đồ"), "{:?}", u.nhat_ky.xem().loi);
    assert!(co_luoi(&u), "áo mặc lại có lưới");
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn mac_dinh_trung_moc_them_goi_3() {
    let goc = thu_muc("them");
    let mut u = app_voi(&goc);
    let moc = [("do_chien", "Đồ chiến"), ("bo_cong_so", "Bộ công sở")];
    assert_eq!(ma_ten(&u), cap(&moc));
    assert_eq!(KhoVaiThat::moi(PathBuf::new()).danh_muc().len(), 2, "kho đứng riêng: 2 gói nhúng");
    ghi(&goc, "vay_thu", "ten = \"Váy thử\"\nthu_tu = 3\n");
    u.nhip_goi(false);
    assert_eq!(ma_ten(&u), cap(&[moc[0], moc[1], ("vay_thu", "Váy thử")]), "không lọc theo tệp may sẵn");
    assert_eq!(u.nhat_ky.so_loi(), 0);
    std::fs::remove_dir_all(&goc).ok();
}

/// K8: danh sách có một bộ thiếu tệp may sẵn → không nhận thân GLB (`than_antonia` = None); 2 bộ mặc định vẫn mặc được.
#[test]
#[ignore = "cần thân Antonia + quan_ao + do_mac thật"]
fn bo_thieu_tep_may_thi_khong_nhan_than() {
    let goc = xuong_app::ghep::goc_du_an();
    let nv = doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc)).expect("npz");
    let a = MayHinh::moi(Arc::new(nv)).dung_nhan_vat(&TuyChonDung::default()).expect("dựng");
    let mut k = KhoVaiThat::tu_tep(goc.clone());
    let ds = k.goi().expect("kho thật theo gói");
    ds.write().unwrap().push(("vay_thu".into(), "Váy thử".into()));
    assert!(k.than_antonia(&a).is_none(), "thiếu tệp may sẵn của vay_thu: không nhận thân");
    for id in ["do_chien", "bo_cong_so"] {
        let l = k.mac(id, &a, &a.dinh, false).unwrap_or_else(|e| panic!("mặc {id}: {e}"));
        assert!(!l.vi_tri.is_empty(), "{id}: lưới rỗng");
    }
    let mut k2 = KhoVaiThat::tu_tep(goc);
    assert!(k2.than_antonia(&a).is_some(), "chỉ 2 bộ mặc định (đủ tệp): nhận thân");
}
