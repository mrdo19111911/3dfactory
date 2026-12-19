//! Tham số gói tự vẽ phía app (chặng C1, `src/goi/tham_so.rs`): 8 gói mặc định có khai `[[tham_so]]`; giá trị chỉnh
//! trong `DuAn.tham_so` áp lên tóc (`DsGoi`) và đèn (`canh.anh_sang`) qua `nhip_tham_so`, đi qua hoàn tác / làm lại,
//! đổi gói đèn, nạp nóng (kẹp theo khoảng mới; gói bỏ `[[tham_so]]` → bỏ qua ghi đè). App dựng trong tiến trình,
//! không cửa sổ; thân giả + kho tóc thật như `goi_toc.rs`.
use std::path::{Path, PathBuf};
use xuong_app::ghep::toc_that::KhoTocThat;
use xuong_app::kieu::{DuAn, Lenh, TangId};
use xuong_app::kieu_ghep::{doc_ds, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_goi::Kho;
use xuong_toc::sinh_kieu::KieuSinh;

const DEN: [(&str, &[&str]); 3] = [
    ("deu", &["moi_truong"]),
    ("mot_den", &["moi_truong", "den.0.cuong_do", "den.0.bong"]),
    ("hai_den", &["moi_truong", "den.0.cuong_do", "den.0.bong", "den.1.cuong_do"]),
];
const TOC: [(&str, &[&str]); 5] = [
    ("sinh_ngang_cam", &["y_ngon", "phong", "so_lon"]),
    ("sinh_mai_ngang", &["y_ngon", "phong", "so_lon", "mai"]),
    ("sinh_dai_thang", &["y_ngon", "phong", "so_lon"]),
    ("sinh_dai_song", &["y_ngon", "phong", "so_lon", "song.0"]),
    ("sinh_bui_cao", &["y_ngon", "phong", "so_lon"]),
];

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_tham_so_goi_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ghi(goc: &Path, ma: &str, nd: &str) {
    let d = goc.join("toc").join(ma);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("goi.toml"), nd).unwrap();
}

/// App thân giả + kho tóc thật (danh sách kiểu theo gói), thư mục gói `goc` (None = chỉ gói nhúng).
fn app_toc(goc: Option<&Path>) -> UngDungXuong {
    let mut n = NguonGhep::gia();
    n.toc = Box::new(KhoTocThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.dat_goc_goi(goc.map(Path::to_path_buf));
    u
}

fn kieu(u: &UngDungXuong, ma: &str) -> KieuSinh {
    let ds = u.goi.toc.ds.as_ref().expect("nguồn theo gói");
    let v = doc_ds(ds);
    v.iter().find(|(m, _)| m == ma).map(|(_, g)| g.kieu.clone()).expect(ma)
}

fn dat(u: &mut UngDungXuong, khoa: &str, moi: Option<f32>) {
    u.xu_ly(&[Lenh::DatThamSo { khoa: khoa.into(), cu: u.du_an.tham_so.get(khoa).copied(), moi }]);
    u.nhip_tham_so();
}

fn doi_toc(u: &mut UngDungXuong, id: &str) {
    u.xu_ly(&[Lenh::ChonToc { cu: u.du_an.toc.clone(), moi: Some(id.into()) }]);
    u.nhip_tham_so();
}

fn loi_tham_so(u: &UngDungXuong) -> bool {
    u.nhat_ky.xem().loi.iter().any(|d| d.noi_dung.contains("tham số") || d.noi_dung.contains("gói hỏng"))
}

#[test]
fn tam_goi_mac_dinh_co_tham_so() {
    use xuong_app::goi::{anh_sang, toc};
    let (kd, loi) = Kho::mo(anh_sang::LOAI, &anh_sang::MAC_DINH, None, anh_sang::doc);
    assert!(loi.is_empty(), "{loi:?}");
    let (kt, loi) = Kho::mo(toc::LOAI, &toc::MAC_DINH, None, toc::doc);
    assert!(loi.is_empty(), "{loi:?}");
    let khoa = |ds: &[xuong_goi::ThamSo]| ds.iter().map(|t| t.khoa.clone()).collect::<Vec<_>>();
    for (ma, ds) in DEN {
        assert_eq!(khoa(kd.tham_so(ma)), ds, "anh_sang/{ma}");
    }
    for (ma, ds) in TOC {
        assert_eq!(khoa(kt.tham_so(ma)), ds, "toc/{ma}");
    }
}

#[test]
fn khong_ghi_de_xem_co_danh_sach_none() {
    let mut u = app_toc(None);
    u.nhip_tham_so();
    assert!(u.xem.chon_toc.tham_so.is_empty(), "chưa đội kiểu sinh nào");
    assert_eq!(u.xem.goc_nhin.tham_so.len(), 1, "deu: một tham số");
    doi_toc(&mut u, "sinh_dai_song");
    let ds = &u.xem.chon_toc.tham_so;
    assert_eq!(ds.iter().map(|t| t.khoa.as_str()).collect::<Vec<_>>(), ["toc/sinh_dai_song/y_ngon", "toc/sinh_dai_song/phong", "toc/sinh_dai_song/so_lon", "toc/sinh_dai_song/song.0"]);
    assert!(ds.iter().chain(&u.xem.goc_nhin.tham_so).all(|t| t.gia_tri.is_none()));
    assert_eq!(ds[1].mac_dinh, 0.018);
    assert!(!loi_tham_so(&u));
}

#[test]
fn chinh_toc_hoan_tac_lam_lai() {
    let mut u = app_toc(None);
    doi_toc(&mut u, "sinh_dai_song");
    let goc = format!("{:?}", kieu(&u, "sinh_dai_song"));
    let h0 = u.do_thi.the_he();
    dat(&mut u, "toc/sinh_dai_song/phong", Some(0.03));
    u.nhip_goi(false);
    assert_eq!(kieu(&u, "sinh_dai_song").phong, 0.03);
    assert!(u.do_thi.the_he() > h0 && u.do_thi.ban().contains(&TangId::Toc), "tầng Tóc bẩn");
    assert_eq!(u.xem.chon_toc.tham_so[1].gia_tri, Some(0.03));
    dat(&mut u, "toc/sinh_dai_song/so_lon", Some(2000.0));
    assert_eq!(kieu(&u, "sinh_dai_song").so_lon, 600, "kẹp vào max");
    assert_eq!(u.xem.chon_toc.tham_so[2].gia_tri, Some(600.0));
    assert!(u.hoan_tac());
    u.nhip_tham_so();
    assert!(u.hoan_tac());
    u.nhip_tham_so();
    assert_eq!(format!("{:?}", kieu(&u, "sinh_dai_song")), goc, "hoàn tác: trùng bản gốc");
    assert!(u.xem.chon_toc.tham_so.iter().all(|t| t.gia_tri.is_none()));
    assert!(u.lam_lai());
    u.nhip_tham_so();
    assert_eq!(kieu(&u, "sinh_dai_song").phong, 0.03);
    assert!(!loi_tham_so(&u), "{:?}", u.nhat_ky.xem().loi);
}

#[test]
fn chinh_den_hoan_tac_doi_goi() {
    let mut u = UngDungXuong::gia(0);
    u.chon_anh_sang("mot_den");
    u.nhip_tham_so();
    let cu = u.canh.anh_sang.clone();
    dat(&mut u, "anh_sang/mot_den/den.0.cuong_do", Some(2.5));
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 2.5);
    assert_eq!(u.xem.goc_nhin.tham_so[1].gia_tri, Some(2.5));
    dat(&mut u, "anh_sang/mot_den/den.0.bong", Some(0.0));
    assert!(!u.canh.anh_sang.den[0].bong);
    assert!(u.hoan_tac() && u.hoan_tac());
    u.nhip_tham_so();
    assert_eq!(u.canh.anh_sang, cu, "hoàn tác: về đèn cũ");
    assert!(u.lam_lai());
    u.nhip_tham_so();
    u.chon_anh_sang("hai_den");
    u.nhip_tham_so();
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 1.0);
    assert_eq!(u.xem.goc_nhin.tham_so.len(), 4);
    u.chon_anh_sang("mot_den");
    u.nhip_tham_so();
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 2.5, "quay lại: giá trị chỉnh vẫn áp");
    assert!(!loi_tham_so(&u));
}

#[test]
fn khoa_goi_khac_hay_khong_khai_khong_anh_huong() {
    let mut u = app_toc(None);
    doi_toc(&mut u, "sinh_dai_song");
    u.chon_anh_sang("mot_den");
    u.nhip_tham_so();
    let (den, toc) = (u.canh.anh_sang.clone(), format!("{:?}", kieu(&u, "sinh_dai_song")));
    for k in ["anh_sang/hai_den/den.0.cuong_do", "anh_sang/mot_den/khong_co", "toc/sinh_dai_song/khong_co", "toc/khong_co/phong", "la/x/y"] {
        dat(&mut u, k, Some(0.5));
    }
    u.nhip_goi(false);
    assert_eq!(u.canh.anh_sang, den);
    assert_eq!(format!("{:?}", kieu(&u, "sinh_dai_song")), toc);
    assert!(u.xem.chon_toc.tham_so.iter().chain(&u.xem.goc_nhin.tham_so).all(|t| t.gia_tri.is_none()));
    assert!(!loi_tham_so(&u), "{:?}", u.nhat_ky.xem().loi);
}

#[test]
fn json_du_an() {
    let mut d = DuAn::default();
    let s = serde_json::to_string(&d).unwrap();
    assert!(!s.contains("tham_so"), "không chỉnh gì: không có trường tham_so");
    d.tham_so.insert("toc/sinh_dai_song/phong".into(), 0.03);
    d.tham_so.insert("anh_sang/mot_den/den.0.bong".into(), 0.0);
    let s = serde_json::to_string(&d).unwrap();
    let doc: DuAn = serde_json::from_str(&s).unwrap();
    assert_eq!(doc.tham_so, d.tham_so);
    assert_eq!(doc, d);
}

const GOI_THU: &str = "ten = \"Tóc thử\"\nthu_tu = 6\nphong = 0.014\n";

#[test]
fn nap_nong_keo_lai_va_bo_tham_so() {
    let goc = thu_muc("nap_nong");
    ghi(&goc, "sinh_thu", &format!("{GOI_THU}[[tham_so]]\nkhoa = \"phong\"\nten = \"Độ phồng\"\nmin = 0.0\nmax = 0.05\n"));
    let mut u = app_toc(Some(&goc));
    doi_toc(&mut u, "sinh_thu");
    dat(&mut u, "toc/sinh_thu/phong", Some(0.04));
    assert_eq!(kieu(&u, "sinh_thu").phong, 0.04);
    ghi(&goc, "sinh_thu", &format!("{GOI_THU}[[tham_so]]\nkhoa = \"phong\"\nten = \"Độ phồng\"\nmin = 0.0\nmax = 0.025\n"));
    u.nhip_goi(false);
    u.nhip_tham_so();
    assert_eq!(kieu(&u, "sinh_thu").phong, 0.025, "khoảng mới: giá trị chỉnh bị kẹp");
    assert_eq!(u.xem.chon_toc.tham_so[0].gia_tri, Some(0.025));
    ghi(&goc, "sinh_thu", GOI_THU);
    u.nhip_goi(false);
    u.nhip_tham_so();
    assert_eq!(kieu(&u, "sinh_thu").phong, 0.014, "bỏ [[tham_so]]: về giá trị trong tệp");
    assert!(u.xem.chon_toc.tham_so.is_empty());
    assert!(!loi_tham_so(&u), "{:?}", u.nhat_ky.xem().loi);
    std::fs::remove_dir_all(&goc).ok();
}

fn du_an(toc: &str, tham_so: &[(&str, f32)]) -> DuAn {
    DuAn { toc: Some(toc.into()), tham_so: tham_so.iter().map(|(k, v)| (k.to_string(), *v)).collect(), ..DuAn::default() }
}

/// Nguồn giả + kho tóc thật, mang dự án `du_an(toc, tham_so)`.
fn nguon(toc: &str, tham_so: &[(&str, f32)]) -> NguonGhep {
    let mut n = NguonGhep::gia();
    n.toc = Box::new(KhoTocThat::moi(PathBuf::from(r"Z:\khong\ton\tai")));
    n.du_an = du_an(toc, tham_so);
    n
}

#[test]
fn doi_nguon_va_mo_du_an_giu_thanh_ap_ghi_de_moi() {
    let mut u = app_toc(None);
    doi_toc(&mut u, "sinh_dai_song");
    u.chon_anh_sang("mot_den");
    u.nhip_tham_so();
    let (toc_goc, den_goc) = (format!("{:?}", kieu(&u, "sinh_dai_song")), u.canh.anh_sang.clone());
    dat(&mut u, "toc/sinh_dai_song/phong", Some(0.04));
    dat(&mut u, "anh_sang/mot_den/den.0.cuong_do", Some(2.5));
    // nguồn mới, cùng kiểu tóc, không ghi đè: ngay sau doi_nguon (chưa nhịp nào) thanh đủ, ghi đè cũ không áp
    u.doi_nguon(nguon("sinh_dai_song", &[]));
    assert_eq!((u.xem.chon_toc.tham_so.len(), u.xem.goc_nhin.tham_so.len()), (4, 3));
    assert!(u.xem.chon_toc.tham_so.iter().chain(&u.xem.goc_nhin.tham_so).all(|t| t.gia_tri.is_none()));
    assert_eq!(format!("{:?}", kieu(&u, "sinh_dai_song")), toc_goc, "ghi đè tóc của dự án cũ không áp");
    assert_eq!(u.canh.anh_sang, den_goc, "ghi đè đèn của dự án cũ không áp");
    // nguồn mới có ghi đè: áp ngay, trước việc đầu tiên gửi thợ
    u.doi_nguon(nguon("sinh_dai_song", &[("toc/sinh_dai_song/phong", 0.03), ("anh_sang/mot_den/den.0.cuong_do", 2.0)]));
    assert_eq!(kieu(&u, "sinh_dai_song").phong, 0.03);
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 2.0);
    assert_eq!((u.xem.chon_toc.tham_so[1].gia_tri, u.xem.goc_nhin.tham_so[1].gia_tri), (Some(0.03), Some(2.0)));
    // mở dự án (tệp) khác rồi mở lại chính nó: thanh còn đủ, giá trị theo dự án đang mở
    let goc = thu_muc("mo_du_an");
    let (a, b) = (goc.join("a.xuong.json"), goc.join("b.xuong.json"));
    xuong_app::tep::luu(&du_an("sinh_dai_song", &[("toc/sinh_dai_song/phong", 0.02)]), &a).unwrap();
    xuong_app::tep::luu(&du_an("sinh_dai_song", &[]), &b).unwrap();
    for (tep, phong) in [(&a, Some(0.02)), (&b, None), (&b, None), (&a, Some(0.02))] {
        u.mo(tep).unwrap();
        u.nhip_tham_so();
        assert_eq!(u.xem.chon_toc.tham_so.len(), 4, "{tep:?}");
        assert_eq!(u.xem.chon_toc.tham_so[1].gia_tri, phong, "{tep:?}");
        match phong {
            Some(p) => assert_eq!(kieu(&u, "sinh_dai_song").phong, p),
            None => assert_eq!(format!("{:?}", kieu(&u, "sinh_dai_song")), toc_goc),
        }
    }
    assert!(!loi_tham_so(&u), "{:?}", u.nhat_ky.xem().loi);
    std::fs::remove_dir_all(&goc).ok();
}

#[test]
fn keo_den_khong_ap_lai_toc_va_nguoc_lai() {
    let mut u = app_toc(None);
    doi_toc(&mut u, "sinh_dai_song");
    u.chon_anh_sang("mot_den");
    dat(&mut u, "toc/sinh_dai_song/phong", Some(0.03));
    // dấu quan sát: một mục lạ trong danh sách gói tóc dùng chung; áp lại tóc (`chep`) thay cả danh sách ⇒ dấu mất
    let ds = u.goi.toc.ds.clone().expect("nguồn theo gói");
    let (n, mau) = (ds.read().unwrap().len(), ds.read().unwrap()[0].1.clone());
    ds.write().unwrap().push(("dau_quan_sat".into(), mau));
    for v in [1.0, 1.5, 2.0] {
        dat(&mut u, "anh_sang/mot_den/den.0.cuong_do", Some(v));
    }
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 2.0);
    assert_eq!(ds.read().unwrap().len(), n + 1, "kéo thanh đèn: không áp lại tóc");
    // kéo thanh tóc: áp lại tóc (dấu mất), không áp lại đèn (giá trị đặt tay còn nguyên)
    u.canh.anh_sang.den[0].cuong_do = 9.0;
    dat(&mut u, "toc/sinh_dai_song/phong", Some(0.04));
    assert_eq!(ds.read().unwrap().len(), n, "kéo thanh tóc: có áp lại tóc");
    assert_eq!(kieu(&u, "sinh_dai_song").phong, 0.04);
    assert_eq!(u.canh.anh_sang.den[0].cuong_do, 9.0, "kéo thanh tóc: không áp lại đèn");
}

#[test]
fn kho_lay_trung_ham_doc_tung_bit() {
    use xuong_app::goi::{anh_sang, toc};
    let kd = Kho::tu_noi_dung(&anh_sang::MAC_DINH, anh_sang::doc);
    for (ma, nd) in anh_sang::MAC_DINH {
        let (a, b) = (kd.lay(ma).unwrap(), anh_sang::doc(ma, nd).unwrap());
        assert_eq!(a, &b, "anh_sang/{ma}");
        let bit = |g: &anh_sang::GoiDen| {
            let mut v = vec![g.moi_truong.to_bits()];
            g.den.iter().for_each(|d| v.extend(d.huong.iter().chain([&d.cuong_do]).map(|x| x.to_bits())));
            v
        };
        assert_eq!(bit(a), bit(&b), "anh_sang/{ma}");
    }
    let kt = Kho::tu_noi_dung(&toc::MAC_DINH, toc::doc);
    for (ma, nd) in toc::MAC_DINH {
        let (a, b) = (kt.lay(ma).unwrap(), toc::doc(ma, nd).unwrap());
        assert_eq!(a, &b, "toc/{ma}");
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "toc/{ma}: Debug in f32 dạng khứ hồi ⇒ trùng bit");
    }
}
