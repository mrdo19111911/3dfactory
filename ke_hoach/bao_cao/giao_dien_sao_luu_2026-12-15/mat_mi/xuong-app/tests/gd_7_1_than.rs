//! GD-7.1 (test tác giả) — tầng thân + khung qua trait lõi `MayHinhNguoi` (dữ liệu GIẢ: `MayNguoiGia` của lõi,
//! KHÔNG nạp người thật) + `canh.rs`: lệnh → tầng bẩn → tính lại nền → cảnh đổi; hoàn tác/làm lại; thanh không đổi
//! xương không làm bẩn Xuong. Phần "người thật ≤ 3 s + ảnh chuẩn `app_mac_dinh.png`" chờ chạy với `--nguon`.
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeSet;
use xuong_app::ghep::than::{TangThan, TangXuong};
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::{doi_so, UngDungXuong};
use xuong_kieu::kieu::gia::MayNguoiGia;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};

fn dat(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

#[test]
fn tang_than_xuong_doc_lap() {
    let may: xuong_app::ghep::than::MayChung =
        std::sync::Arc::new(std::sync::Mutex::new(Box::new(MayNguoiGia::moi()) as Box<dyn MayHinhNguoi + Send>));
    let (mut than, mut xuong) = (TangThan { may: may.clone() }, TangXuong { may, tuy_chon: TuyChonDung::default() });
    let mut d = DuAn::default();
    let a = than.tinh(&d, &[]).unwrap();
    let x0 = a.du_lieu.dinh_nghi.as_ref().unwrap().iter().map(|p| p.x).fold(f32::MIN, f32::max);
    d.than.insert("dai_tay".into(), 1.2);
    d.cai_dat.cach_gan = CachGanDa::Cor; // cài đặt tầng khác: Than bỏ qua
    let b = than.tinh(&d, &[]).unwrap();
    let x1 = b.du_lieu.dinh_nghi.as_ref().unwrap().iter().map(|p| p.x).fold(f32::MIN, f32::max);
    assert!((x1 / x0 - 1.2).abs() < 1e-3, "dai_tay 1,2 phải dãn trục x: {x0} → {x1}");
    let k = xuong.tinh(&d, &[&b]).unwrap();
    let nv = k.du_lieu.nhan_vat.as_ref().unwrap();
    assert_eq!((nv.khung.so_xuong(), k.doan.len(), k.ten_doan.len()), (4, 4, 4));
    assert!(nv.da.is_some() && nv.dinh.len() == 300);
}

#[test]
fn app_mo_mac_dinh_ra_canh_than() {
    let mut k = Khung::moi();
    let mut u = UngDungXuong::moi(None);
    let ten: Vec<_> = u.xem.tao_than.thanh.iter().map(|t| t.ten.as_str()).collect();
    assert_eq!(ten, ["dai_tay", "phinh"], "danh mục thanh lấy từ MayHinhNguoi");
    k.on_dinh(&mut u);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
    assert_eq!(u.canh.vat.len(), 1, "cảnh = lưới thân đã gắn da (chưa tóc/vải)");
    assert_eq!(vi_tri(&u, TangId::GanDa).len(), 300);
    assert_eq!(u.xem.cay_xuong.xuong.len(), 4, "cây xương lấy từ khung tầng Xuong");
    assert_eq!(u.canh.doan.len(), 4, "đoạn xương từ tầng Dong");
    let (lo, hi) = u.canh.hop;
    assert!(hi.x > lo.x && (hi.x - 0.65).abs() < 0.01, "hộp bao {lo:?}..{hi:?}");
}

#[test]
fn keo_thanh_doi_xuong_va_khong_doi_xuong() {
    let mut k = Khung::moi();
    let mut u = UngDungXuong::moi(None);
    assert_eq!(u.thanh_khong_doi_xuong, BTreeSet::from(["phinh".to_string()]));
    k.on_dinh(&mut u);
    let p0 = vi_tri(&u, TangId::GanDa);
    // "phinh" không đổi xương → Than, Da, Mat?, GanDa, Ve; KHÔNG Xuong/Dong
    u.xu_ly(&[dat("phinh", 1.0)]);
    let ban: BTreeSet<_> = u.do_thi.ban().into_iter().collect();
    assert!(!ban.contains(&TangId::Xuong) && !ban.contains(&TangId::Dong), "{ban:?}");
    assert!(ban.contains(&TangId::Than) && ban.contains(&TangId::GanDa), "{ban:?}");
    k.on_dinh(&mut u);
    let p1 = vi_tri(&u, TangId::GanDa);
    assert!(lech(&p0, &p1) > 0.01, "phinh phải phồng lưới");
    // "dai_tay" đổi xương → mọi tầng
    u.xu_ly(&[dat("dai_tay", 1.1)]);
    assert!(u.do_thi.la_ban(TangId::Xuong) && u.do_thi.la_ban(TangId::Dong));
    k.on_dinh(&mut u);
    let p2 = vi_tri(&u, TangId::GanDa);
    assert!(lech(&p1, &p2) > 0.03);
    // hoàn tác 2 → lưới về đúng ban đầu; làm lại → như p2
    assert!(u.hoan_tac() && u.hoan_tac());
    k.on_dinh(&mut u);
    assert!(lech(&p0, &vi_tri(&u, TangId::GanDa)) < 1e-6);
    assert!(u.lam_lai() && u.lam_lai());
    k.on_dinh(&mut u);
    assert!(lech(&p2, &vi_tri(&u, TangId::GanDa)) < 1e-6);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn nguon_hong_khong_sap_va_doi_so() {
    assert_eq!(doi_so(&["--nguon".into(), "a.npz".into()]).nguon, Some("a.npz".into()));
    let mut u = UngDungXuong::moi_tu_nguon(std::path::Path::new("khong_co_tep_nay.npz"), None);
    assert!(u.nhat_ky.so_loi() >= 1, "nạp nguồn hỏng phải báo lỗi");
    let mut k = Khung::moi();
    k.on_dinh(&mut u); // vẫn chạy bằng nguồn giả
    assert_eq!(vi_tri(&u, TangId::GanDa).len(), 300);
    let _ = NguonGhep::gia();
}
