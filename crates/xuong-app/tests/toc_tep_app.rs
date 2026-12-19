//! Danh mục tóc tệp (G-3'') trên app dựng trong test, với danh mục TẠM trỏ vào 2 GLB MakeHuman thật (chép sang gốc tạm):
//! bảng Tóc đúng thứ tự, `an` có hiệu lực, dựng được tóc danh mục, kiểu bị ẩn vẫn dựng khi dự án dùng, tệp thiếu ⇒ lỗi
//! một dòng, id trùng mã gói ⇒ bỏ khối + một dòng lỗi, kho chưa được đưa danh mục ⇒ "không có kiểu tóc", đổi nguồn ⇒
//! bảng đúng ngay (kho mới nhận danh mục khi nối). Thiếu dữ liệu thật: bỏ qua (in lý do).
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::ghep::toc_tep;
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::ung_dung::UngDungXuong;

const HAN: Duration = Duration::from_secs(600);
const GLB: &str = "xuong/ngoai/makehuman_toc/glb";

fn chep(goc: &Path, ten: &str) {
    let dich = goc.join(GLB).join(ten);
    std::fs::create_dir_all(dich.parent().unwrap()).unwrap();
    std::fs::copy(xuong_app::ghep::goc_du_an().join(GLB).join(ten), dich).unwrap();
}

fn danh_muc() -> String {
    let khoi = |id: &str, ten: &str, tep: &str, anh: bool| {
        let anh = if anh { format!("anh = \"{GLB}/{tep}.png\"\n") } else { String::new() };
        format!("[[toc]]\nid = \"{id}\"\nten = \"{ten}\"\ntep = \"{GLB}/{tep}.glb\"\n{anh}\n")
    };
    format!(
        "an = [\"sinh_dai_thang\", \"mh_an\"]\n\n{}{}{}{}{}",
        khoi("mh_long01", "Dài thẳng", "mh_long01", true),
        khoi("mh_toigo_blunt_bob", "Ngang vai", "mh_toigo_blunt_bob", false),
        khoi("mh_mat", "Mất tệp", "mh_khong_co_that", false),
        khoi("mh_an", "Bị ẩn", "mh_long01", false),
        khoi("sinh_ngang_cam", "Trùng gói", "mh_long01", false),
    )
}

fn doi(u: &mut UngDungXuong, id: &str) -> f64 {
    let t0 = Instant::now();
    u.xu_ly(&[Lenh::ChonToc { cu: u.du_an.toc.clone(), moi: Some(id.into()) }]);
    u.cho_tinh_xong(HAN);
    t0.elapsed().as_secs_f64() * 1e3
}

/// Lỗi tầng Toc trong nhật ký, từ dòng `tu` (nhật ký giữ mọi lỗi cũ).
fn loi_toc(u: &UngDungXuong, tu: usize) -> Vec<String> {
    u.nhat_ky.xem().loi[tu..].iter().filter(|d| d.tang == Some(TangId::Toc)).map(|d| d.noi_dung.clone()).collect()
}

fn so_dinh_toc(u: &UngDungXuong) -> usize {
    u.kho.get(&TangId::Toc).map_or(0, |k| k.luoi.iter().map(|l| l.vi_tri.len()).sum())
}

#[test]
fn danh_muc_tam_len_bang_va_dung_duoc_toc() {
    let that = xuong_app::ghep::goc_du_an();
    let npz = xuong_nguon::doc_ncm::tep_mac_dinh(&that);
    let thieu = ["mh_long01.glb", "mh_long01.png", "mh_toigo_blunt_bob.glb"].iter().any(|t| !that.join(GLB).join(t).is_file());
    if thieu || !npz.is_file() || std::env::var_os(toc_tep::BIEN).is_some() {
        eprintln!("bỏ qua: thiếu Antonia / GLB MakeHuman thật, hoặc đang đặt {}", toc_tep::BIEN);
        return;
    }
    let goc: PathBuf = std::env::temp_dir().join(format!("xuong_toc_tep_app_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&goc);
    ["mh_long01.glb", "mh_long01.png", "mh_toigo_blunt_bob.glb"].iter().for_each(|t| chep(&goc, t));
    let dm = goc.join(toc_tep::DUONG_MAC_DINH);
    std::fs::create_dir_all(dm.parent().unwrap()).unwrap();
    std::fs::write(&dm, danh_muc()).unwrap();

    let nguon = || {
        let mut n = xuong_app::ghep::nguon_tu_tep(&npz).expect("nạp Antonia");
        n.toc = Box::new(KhoTocThat::moi(goc.clone()));
        n
    };
    let mut u = UngDungXuong::moi_ghep(nguon(), None);
    assert_eq!(u.xem.chon_toc.kieu.len(), 7, "chưa đặt danh mục: bảng như cũ");
    doi(&mut u, "mh_long01");
    assert!(loi_toc(&u, 0).iter().any(|d| d.contains("không có kiểu tóc \"mh_long01\"")), "kho chưa được đưa danh mục: {:?}", loi_toc(&u, 0));
    let (b, e) = toc_tep::doc_tep(&dm);
    assert_eq!((b.toc.len(), e), (5, None));
    let truoc = u.nhat_ky.xem().loi.len();
    xuong_app::goi::toc::dat_tep(&mut u, b);
    let trung: Vec<_> = u.nhat_ky.xem().loi[truoc..].iter().map(|d| d.noi_dung.clone()).collect();
    assert!(trung.len() == 1 && trung[0].contains("\"sinh_ngang_cam\"") && trung[0].contains("trùng"), "{trung:?}");

    let ids: Vec<&str> = u.xem.chon_toc.kieu.iter().map(|k| k.id.as_str()).collect();
    let mong = ["white_hair_arraged_to_one_side_with_bones", "voluminous_long_ponytail_with_bones", "mh_long01", "mh_toigo_blunt_bob", "mh_mat", "sinh_ngang_cam", "sinh_mai_ngang", "sinh_dai_song", "sinh_bui_cao"];
    assert_eq!(ids, mong, "2 cũ → danh mục → gói, bỏ mã trong `an`");
    assert_eq!(u.xem.chon_toc.kieu[2].ten, "Dài thẳng");
    assert!(u.xem.chon_toc.kieu[2].anh_nho.as_ref().is_some_and(|a| a.rong == 128), "ảnh nhỏ 128×128 của mh_long01");
    assert!(u.xem.chon_toc.kieu[3].anh_nho.is_none());
    assert_ne!(u.xem.chon_toc.kieu[5].ten, "Trùng gói", "id trùng: gói thắng");

    // đổi nguồn: kho mới nhận danh mục ngay khi nối → bảng đúng, không chờ nhịp gói; không báo trùng lại
    let truoc = u.nhat_ky.xem().loi.len();
    u.doi_nguon(nguon());
    assert_eq!(u.xem.chon_toc.kieu.iter().map(|k| k.id.as_str()).collect::<Vec<_>>(), mong);
    assert_eq!(u.nhat_ky.xem().loi.len(), truoc);
    u.cho_tinh_xong(HAN);
    let moc = u.nhat_ky.xem().loi.len();

    for id in ["mh_long01", "mh_toigo_blunt_bob", "sinh_dai_thang", "mh_an"] {
        let ms = doi(&mut u, id);
        println!("{id}: {ms:.0} ms, {} đỉnh", so_dinh_toc(&u));
        assert!(loi_toc(&u, moc).is_empty(), "{id}: {:?}", loi_toc(&u, moc));
        assert!(so_dinh_toc(&u) > 1000, "{id}: phải có tóc");
    }
    doi(&mut u, "mh_mat");
    let l = loi_toc(&u, moc);
    println!("mh_mat: {l:?}");
    assert!(l.iter().any(|d| d.contains("mh_mat") && d.contains("mh_khong_co_that.glb") && !d.contains('\n')), "{l:?}");
    std::fs::remove_dir_all(&goc).ok();
}
