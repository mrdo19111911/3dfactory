//! Test tác giả — các sửa nhẹ và cài đặt trên bảng:
//! - `do_mac` toàn món lạ → lưới vải của dự án trước bị GỠ khỏi cảnh (không giữ áo cũ), có ghi chú, tầng Vai không "lỗi";
//! - `cai_dat` dạng mảng (`[]`, `["dqs", true]`) bị từ chối `LoiApp::DinhDang`, đối tượng vẫn mở được;
//! - trạng thái hai cài đặt trên bảng (`xem.cai_dat`) đúng sau lệnh, hoàn tác, làm lại, mở tệp.
mod gd_7_chung;

use gd_7_chung::Khung;
use std::path::PathBuf;
use xuong_app::kieu::{CachGanDa, DuAn, Lenh, LoiApp, TangId};
use xuong_app::tep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::XemCaiDat;

fn thu_muc(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xuong_tg_cd_{}_{ten}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn mo_do_mac(u: &mut UngDungXuong, k: &mut Khung, thu: &std::path::Path, ten: &str, ids: &[&str]) {
    let d = DuAn { do_mac: ids.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    let f = thu.join(format!("{ten}.xuong.json"));
    tep::luu(&d, &f).unwrap();
    u.mo(&f).unwrap();
    k.on_dinh(u);
}

#[test]
fn toan_mon_la_go_luoi_vai_cu_khoi_canh() {
    let thu = thu_muc("vai");
    let (mut u, mut k) = (UngDungXuong::moi(None), Khung::moi());
    k.on_dinh(&mut u);
    mo_do_mac(&mut u, &mut k, &thu, "tot", &["tay_ao_gia"]);
    assert_eq!(u.kho[&TangId::Vai].luoi.len(), 1);
    let (vat_co_ao, loi0) = (u.canh.vat.len(), u.nhat_ky.so_loi());
    mo_do_mac(&mut u, &mut k, &thu, "toan_la", &["la_a", "la_b"]);
    let vai = &u.kho[&TangId::Vai];
    assert!(vai.luoi.is_empty(), "toàn món lạ mà vẫn còn {} lưới vải của dự án trước", vai.luoi.len());
    assert_eq!(u.canh.vat.len(), vat_co_ao - 1, "áo cũ phải bị gỡ khỏi cảnh, thân còn");
    assert!(!u.canh.vat.is_empty(), "thân phải còn");
    assert!(u.nhat_ky.so_loi() > loi0, "phải có ghi chú món lạ");
    let ghi: String = u.nhat_ky.xem().loi.iter().map(|d| d.noi_dung.clone()).collect::<Vec<_>>().join(" | ");
    assert!(ghi.contains("la_a") && ghi.contains("la_b"), "{ghi}");
    assert!(!u.do_thi.ban().contains(&TangId::Vai), "tầng Vai không được kẹt bẩn/lỗi");
    println!("TG toan_mon_la: lưới vải {} → 0, vật cảnh {vat_co_ao} → {}", 1, u.canh.vat.len());
}

fn json_voi_cai_dat(cd: serde_json::Value) -> String {
    let mut v: serde_json::Value = serde_json::from_str(&tep::sang_json(&DuAn::default()).unwrap()).unwrap();
    v.as_object_mut().unwrap().insert("cai_dat".into(), cd);
    v.to_string()
}

#[test]
fn cai_dat_chi_nhan_doi_tuong() {
    use serde_json::json;
    for xau in [json!([]), json!(["dqs", true]), json!([{"cach_gan": "dqs"}]), json!("dqs"), json!(7), json!(true), json!(null)] {
        match tep::tu_json(&json_voi_cai_dat(xau.clone())) {
            Err(LoiApp::DinhDang(s)) => println!("TG cai_dat {xau} → từ chối: {s}"),
            r => panic!("cai_dat = {xau} phải bị từ chối DinhDang, được {:?}", r.map(|d| d.cai_dat)),
        }
    }
    let d = tep::tu_json(&json_voi_cai_dat(json!({"cach_gan": "dqs", "mo_phong_vai": true}))).expect("đối tượng hợp lệ");
    assert_eq!((d.cai_dat.cach_gan, d.cai_dat.mo_phong_vai), (CachGanDa::Dqs, true));
    assert_eq!(tep::tu_json(&json_voi_cai_dat(json!({}))).unwrap().cai_dat, Default::default());
    // vắng khối cai_dat vẫn mở được (tệp cũ)
    let mut v: serde_json::Value = serde_json::from_str(&tep::sang_json(&DuAn::default()).unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("cai_dat");
    assert!(tep::tu_json(&v.to_string()).is_ok());
}

#[test]
fn cai_dat_tren_bang_dung_sau_lenh_hoan_tac_va_mo_tep() {
    let thu = thu_muc("xem");
    let (mut u, mut k) = (UngDungXuong::moi(None), Khung::moi());
    k.on_dinh(&mut u);
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Lbs, mo_phong_vai: false });
    u.xu_ly(&[Lenh::DatCachGanDa(CachGanDa::Dqs), Lenh::BatMoPhongVai(true)]);
    k.chay(&mut u); // `giao_dien` đồng bộ xem
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: true });
    assert!(u.hoan_tac());
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: false }, "hoàn tác 1 lệnh");
    assert!(u.hoan_tac());
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat::default());
    assert!(u.lam_lai());
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat.cach_gan, CachGanDa::Dqs, "làm lại");
    // mở tệp có cài đặt khác
    let mut d = DuAn::default();
    d.cai_dat.cach_gan = CachGanDa::Cor;
    d.cai_dat.mo_phong_vai = true;
    let f = thu.join("cd.xuong.json");
    tep::luu(&d, &f).unwrap();
    u.mo(&f).unwrap();
    u.dong_bo_xem();
    assert_eq!(u.xem.cai_dat, XemCaiDat { cach_gan: CachGanDa::Cor, mo_phong_vai: true }, "mở tệp");
    assert!(u.cho_tinh_xong(gd_7_chung::HAN));
}
