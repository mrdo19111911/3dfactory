//! Xuất GLB có đồ lót rồi mở lại: đồ lót phải là lưới riêng đúng màu vải (không gộp vào thân vẽ màu da).
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LuoiVe, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{Da, Vec3};

const HAN: Duration = Duration::from_secs(300);
const MAU: [f32; 3] = [0.1, 0.2, 0.7];

#[test]
fn mo_lai_giu_mau_do_lot() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả"), None);
    u.thu_muc_xuat = Some(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_do_lot"));
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let than = u.nhan_vat_hien_tai().unwrap().clone();
    let lot = LuoiVe {
        vi_tri: [Vec3::ZERO, Vec3::X, Vec3::Y].map(|p| p * 0.1 + Vec3::new(0.0, 1.0, 0.2)).to_vec(),
        phap: vec![Vec3::Z; 3],
        tam: vec![[0, 1, 2]],
        ..Default::default()
    };
    let k = u.kho.entry(TangId::Vai).or_default();
    k.luoi = vec![lot];
    k.du_lieu.da_luoi = Some(Arc::new(vec![Some(Da { con_tro: vec![0, 1, 2, 3], xuong: vec![0; 3], trong_so: vec![1.0; 3] })]));
    k.du_lieu.mau_ao = vec![None];
    k.du_lieu.do_lot = Some(MAU);
    let tep = u.xuat_dang(DangXuat::Glb).unwrap();

    let nguon = xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &xuong_app::ghep::goc_du_an()).expect("mở lại");
    let mut m = UngDungXuong::moi_ghep(nguon, None);
    assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
    let vai = &m.kho[&TangId::Vai];
    assert_eq!(vai.du_lieu.do_lot, Some(MAU), "màu vải của tệp, không phải màu da");
    assert_eq!((vai.luoi.len(), vai.luoi[0].tam.len()), (1, 1), "đồ lót là một lưới riêng");
    let da = &m.kho[&TangId::GanDa].luoi[0];
    assert_eq!(da.tam.len(), than.tam.len(), "thân không còn tam giác đồ lót");
}

/// Antonia thật: xuất rồi mở lại; in số tam giác thân / đồ lót và màu (đo bằng số, không chụp).
/// Chạy: `cargo test --offline --profile thu -p xuong-app --test glb_do_lot -- --ignored --nocapture`.
#[test]
#[ignore = "cần Antonia thật"]
fn antonia_that_mo_lai() {
    let goc = xuong_app::ghep::goc_du_an();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.thu_muc_xuat = Some(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_do_lot_that"));
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let (than, lot) = (u.nhan_vat_hien_tai().unwrap().tam.len(), u.kho[&TangId::Vai].luoi[0].tam.len());
    let mau_app = u.kho[&TangId::Vai].du_lieu.do_lot;
    let tep = u.xuat_dang(DangXuat::Glb).unwrap();
    let nguon = xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc).expect("mở lại");
    let mut m = UngDungXuong::moi_ghep(nguon, None);
    assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
    let vai = &m.kho[&TangId::Vai];
    println!("app: thân {than} tam giác, đồ lót {lot}, màu {mau_app:?}");
    println!("mở lại: thân vẽ {} tam giác, {} lưới vải, đồ lót {} tam giác, màu {:?}", m.kho[&TangId::GanDa].luoi[0].tam.len(), vai.luoi.len(), vai.luoi.first().map_or(0, |l| l.tam.len()), vai.du_lieu.do_lot);
}

/// Như trên rồi mặc Bộ công sở lên thân mở từ GLB: đồ lót bị áo che còn bao nhiêu tam giác.
#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn mo_lai_mac_cong_so() {
    let goc = xuong_app::ghep::goc_du_an();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.thu_muc_xuat = Some(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_do_lot_cs"));
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let tep = u.xuat_dang(DangXuat::Glb).unwrap();
    let mut m = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_glb::nguon_tu_glb(&tep, &goc).expect("mở lại"), None);
    assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
    m.xu_ly(&[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    assert!(m.cho_tinh_xong(HAN), "{:?}", m.nhat_ky.xem());
    let vai = &m.kho[&TangId::Vai];
    println!("công sở: {} lưới vải, đồ lót {} tam giác (trước khi mặc 6824), khong_mac {:?}", vai.luoi.len(), vai.luoi.first().map_or(0, |l| l.tam.len()), vai.du_lieu.khong_mac);
}
