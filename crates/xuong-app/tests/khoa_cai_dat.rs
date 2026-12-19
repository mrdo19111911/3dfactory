//! Test tác giả: cài đặt tầng có kiểu (`DuAn::cai_dat`, `Lenh::DatCachGanDa` / `BatMoPhongVai`).
//! Khứ hồi lưu/mở, giá trị lạ bị từ chối có kiểu, `ApMau` giữ cài đặt, di trú tệp cũ (`@da.cach_gan`/`@vai.mo_phong`),
//! đặt trùng không tạo bước, tập tầng bẩn, tên thanh `@…` không còn nghĩa đặc biệt.
mod gd_7_chung;

use gd_7_chung::Khung;
use std::collections::BTreeSet;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{cach_gan_cua, mo_phong_cua, CachGan};
use xuong_app::lenh;
use xuong_app::lich_su::LichSu;
use xuong_app::tep;
use xuong_app::ung_dung::UngDungXuong;

fn json_voi(them: &str) -> String {
    format!(
        r#"{{"phien_ban":1,"than":{{{}}},"mat":{{}},"do_mac":[],"giay":0.0,"xoay_tay":{{}},"nut_gat_tay":{{}}{}}}"#,
        them.split('|').next().unwrap_or(""),
        them.split('|').nth(1).map(|s| format!(",{s}")).unwrap_or_default()
    )
}

#[test]
fn khu_hoi_luu_mo_giu_cai_dat() {
    let mut d = DuAn::default();
    d.cai_dat = CaiDatTang { cach_gan: CachGanDa::Dqs, mo_phong_vai: true };
    let s = tep::sang_json(&d).unwrap();
    assert!(s.contains("\"dqs\""), "{s}");
    assert_eq!(tep::tu_json(&s).unwrap(), d);
    for c in [CachGanDa::Lbs, CachGanDa::Cor] {
        d.cai_dat.cach_gan = c;
        assert_eq!(tep::tu_json(&tep::sang_json(&d).unwrap()).unwrap(), d);
    }
}

#[test]
fn tep_cu_khong_co_truong_van_mo_duoc() {
    let d = tep::tu_json(&json_voi("")).unwrap();
    assert_eq!(d.cai_dat, CaiDatTang::default());
    assert_eq!(cach_gan_cua(&d), CachGan::Lbs);
    assert!(!mo_phong_cua(&d));
}

#[test]
fn gia_tri_la_bi_tu_choi_co_kieu() {
    for xau in [r#""cai_dat":{"cach_gan":"xyz"}"#, r#""cai_dat":{"cach_gan":2}"#, r#""cai_dat":{"mo_phong_vai":"co"}"#] {
        let e = tep::tu_json(&json_voi(&format!("|{xau}"))).unwrap_err();
        assert!(matches!(e, LoiApp::DinhDang(_)), "{xau}: {e:?}");
    }
    let e = tep::tu_json(&json_voi("|\"cai_dat\":{\"cach_gan\":\"xyz\"}")).unwrap_err();
    assert!(e.to_string().contains("xyz"), "{e}");
}

#[test]
fn di_tru_khoa_cu_mot_chieu() {
    let d = tep::tu_json(&json_voi(r#""@da.cach_gan":2.0,"@vai.mo_phong":1.0,"Eo":0.5"#)).unwrap();
    assert_eq!(d.cai_dat, CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true });
    assert_eq!(d.than.keys().collect::<Vec<_>>(), ["Eo"], "khoá cũ phải rời bảng than");
    // ô mới trong tệp thắng khoá cũ
    let d = tep::tu_json(&json_voi("\"@da.cach_gan\":1.0|\"cai_dat\":{\"cach_gan\":\"lbs\"}")).unwrap();
    assert_eq!(d.cai_dat.cach_gan, CachGanDa::Lbs);
    // không hợp lệ → lỗi có kiểu, không im lặng về LBS
    for kho in [r#""@da.cach_gan":7.0"#, r#""@da.cach_gan":1.4"#, r#""@vai.mo_phong":2.0"#, r#""@vai.mo_phong":-1.0"#] {
        let e = tep::tu_json(&json_voi(kho)).unwrap_err();
        assert!(matches!(e, LoiApp::DinhDang(_)), "{kho}: {e:?}");
    }
}

#[test]
fn dat_trung_khong_tao_buoc_va_hoan_tac() {
    let (mut d, mut ls) = (DuAn::default(), LichSu::moi());
    ls.thuc_hien(&mut d, &Lenh::DatCachGanDa(CachGanDa::Lbs));
    ls.thuc_hien(&mut d, &Lenh::BatMoPhongVai(false));
    assert_eq!(ls.so_buoc_lui(), 0);
    ls.thuc_hien(&mut d, &Lenh::DatCachGanDa(CachGanDa::Cor));
    ls.thuc_hien(&mut d, &Lenh::DatCachGanDa(CachGanDa::Cor));
    ls.thuc_hien(&mut d, &Lenh::BatMoPhongVai(true));
    assert_eq!(ls.so_buoc_lui(), 2);
    assert!(ls.hoan_tac(&mut d) && ls.hoan_tac(&mut d));
    assert_eq!(d, DuAn::default());
    assert!(ls.lam_lai(&mut d) && ls.lam_lai(&mut d));
    assert_eq!(d.cai_dat, CaiDatTang { cach_gan: CachGanDa::Cor, mo_phong_vai: true });
}

#[test]
fn ap_mau_khong_dung_cai_dat() {
    let mut d = DuAn::default();
    d.cai_dat = CaiDatTang { cach_gan: CachGanDa::Dqs, mo_phong_vai: true };
    let mau = DuAnTomTat { than: Some([("Eo".to_string(), 0.3)].into()), mat: Some(Default::default()), toc: Some(None), do_mac: Some(BTreeSet::new()), clip: Some(None) };
    let cu = d.tom_tat(&mau);
    lenh::ap(&mut d, &Lenh::ApMau { cu: Box::new(cu), moi: Box::new(mau) });
    assert_eq!(d.cai_dat, CaiDatTang { cach_gan: CachGanDa::Dqs, mo_phong_vai: true });
    assert_eq!(d.than["Eo"], 0.3);
}

#[test]
fn ten_thanh_at_khong_con_nghia_dac_biet() {
    let mut d = DuAn::default();
    for tang in [TangId::Da, TangId::Vai] {
        let l = Lenh::DatThanh { tang, ten: "@da.cach_gan".into(), cu: None, moi: Some(2.0) };
        lenh::ap(&mut d, &l);
    }
    assert_eq!(d, DuAn::default(), "tên @… ở tầng Da/Vai = thanh lạ, không đổi gì");
    lenh::ap(&mut d, &Lenh::DatThanh { tang: TangId::Than, ten: "@da.cach_gan".into(), cu: None, moi: Some(2.0) });
    assert_eq!(d.cai_dat, CaiDatTang::default(), "ở tầng Than chỉ là một thanh thân thường");
    assert_eq!(d.than["@da.cach_gan"], 2.0);
}

#[test]
fn tap_tang_ban_dung() {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u.xu_ly(&[Lenh::DatCachGanDa(CachGanDa::Dqs)]);
    let ban: BTreeSet<_> = u.do_thi.ban().into_iter().collect();
    assert_eq!(ban, BTreeSet::from([TangId::Da, TangId::Vai, TangId::GanDa, TangId::Ve]));
}
