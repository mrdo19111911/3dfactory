//! Test phần đọc biến môi trường chụp (XEM-1.1) — hàm thuần, không mở cửa sổ, không đụng biến môi trường thật.
use std::collections::HashMap;
use std::path::PathBuf;
use xuong_xem::kieu::LenhCam;
use xuong_xem::ve::tat_dinh::*;

fn doc(cap: &[(&str, &str)]) -> (CauHinhChup, Vec<String>) {
    let bang: HashMap<String, String> = cap.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    CauHinhChup::doc_tu(|ten| bang.get(ten).cloned())
}

#[test]
fn khong_dat_bien_nao_la_mac_dinh() {
    let (c, cb) = doc(&[]);
    assert_eq!(c, CauHinhChup::default());
    assert!(cb.is_empty());
    assert_eq!(c.khung_cuoi(), None);
}

#[test]
fn dt_hai_dang() {
    assert_eq!(phan_tich_dt("1/60").unwrap(), 1.0 / 60.0);
    assert!((phan_tich_dt(" 0.016666667 ").unwrap() - 1.0 / 60.0).abs() < 1e-9);
    for sai in ["", "0", "-1", "1/0", "abc", "1/x", "nan", "inf"] {
        assert!(phan_tich_dt(sai).is_err(), "'{sai}' phải lỗi");
    }
}

#[test]
fn giay_goc_co() {
    assert_eq!(phan_tich_giay("0.25").unwrap(), 0.25);
    assert_eq!(phan_tich_giay("0").unwrap(), 0.0);
    assert!(phan_tich_giay("-0.1").is_err() && phan_tich_giay("x").is_err());
    assert_eq!(phan_tich_goc("truoc").unwrap(), LenhCam::Truoc);
    assert_eq!(phan_tich_goc(" BEN ").unwrap(), LenhCam::Ben);
    assert_eq!(phan_tich_goc("sau").unwrap(), LenhCam::Sau);
    assert_eq!(phan_tich_goc("Can_Mat").unwrap(), LenhCam::CanMat);
    assert!(phan_tich_goc("tren").is_err());
    assert_eq!(phan_tich_co("640x400").unwrap(), (640, 400));
    assert_eq!(phan_tich_co("640X400").unwrap(), (640, 400));
    assert_eq!(phan_tich_co("1920×1080").unwrap(), (1920, 1080));
    for sai in ["640", "640x", "x400", "0x400", "640x-1", "99999x10", "a x b"] {
        assert!(phan_tich_co(sai).is_err(), "'{sai}' phải lỗi");
    }
}

#[test]
fn thoat_sau_giay_hoac_khung() {
    assert_eq!(phan_tich_thoat_sau("0.5").unwrap(), ThoatSau::Giay(0.5));
    assert_eq!(phan_tich_thoat_sau("30k").unwrap(), ThoatSau::Khung(30));
    assert_eq!(phan_tich_thoat_sau("7K").unwrap(), ThoatSau::Khung(7));
    for sai in ["0k", "-1", "k", "1.5k", "abc"] {
        assert!(phan_tich_thoat_sau(sai).is_err(), "'{sai}' phải lỗi");
    }
}

#[test]
fn co_bat_tat() {
    for bat in ["1", "true", "co", "yes"] {
        assert!(phan_tich_co_bat(bat));
    }
    for tat in ["", "0", "false", "khong", "OFF"] {
        assert!(!phan_tich_co_bat(tat));
    }
}

#[test]
fn doc_du_bo_chup_tat_dinh() {
    let (c, cb) = doc(&[
        ("XUONG_XEM_DT", "1/60"),
        ("XUONG_XEM_GIAY", "0.25"),
        ("XUONG_XEM_GOC", "ben"),
        ("XUONG_XEM_CO", "640x400"),
        ("XUONG_XEM_AN_BANG", "1"),
        ("XUONG_XEM_AN_CUA_SO", "1"),
        ("XUONG_XEM_CHUP", "a.bmp"),
        ("XUONG_XEM_THOAT_SAU", "0.25"),
        ("XUONG_XEM_KHONG_VSYNC", ""),
    ]);
    assert!(cb.is_empty(), "{cb:?}");
    assert_eq!(c.dt, Some(1.0 / 60.0));
    assert_eq!(c.giay, Some(0.25));
    assert_eq!(c.goc, Some(LenhCam::Ben));
    assert_eq!(c.co, Some((640, 400)));
    assert!(c.an_bang && c.an_cua_so && c.khong_vsync);
    assert_eq!(c.chup, Some(PathBuf::from("a.bmp")));
    assert_eq!(c.khung_cuoi(), Some(15), "0,25 s với dt 1/60 = 15 khung");
}

#[test]
fn khung_cuoi_theo_so_khung_khong_can_dt() {
    let (c, _) = doc(&[("XUONG_XEM_THOAT_SAU", "10k")]);
    assert_eq!(c.khung_cuoi(), Some(10));
    let (c, _) = doc(&[("XUONG_XEM_THOAT_SAU", "1.5")]);
    assert_eq!(c.khung_cuoi(), None, "giây thật, không có DT → không quy ra khung");
    let (c, _) = doc(&[("XUONG_XEM_THOAT_SAU", "0"), ("XUONG_XEM_DT", "0.1")]);
    assert_eq!(c.khung_cuoi(), Some(1), "ít nhất một khung");
}

#[test]
fn sai_cu_phap_thi_canh_bao_va_bo_qua() {
    let (c, cb) = doc(&[
        ("XUONG_XEM_DT", "nhanh"),
        ("XUONG_XEM_GIAY", "-3"),
        ("XUONG_XEM_GOC", "tren"),
        ("XUONG_XEM_CO", "to"),
        ("XUONG_XEM_THOAT_SAU", "mai"),
        ("XUONG_XEM_CHUP", ""),
        ("XUONG_XEM_AN_BANG", "0"),
    ]);
    assert_eq!(c, CauHinhChup::default());
    assert_eq!(cb.len(), 5, "{cb:?}");
    for (dong, ten) in cb.iter().zip(["XUONG_XEM_DT", "XUONG_XEM_GIAY", "XUONG_XEM_GOC", "XUONG_XEM_CO", "XUONG_XEM_THOAT_SAU"]) {
        assert!(dong.contains(ten) && dong.contains("CẢNH BÁO"), "{dong}");
    }
}
