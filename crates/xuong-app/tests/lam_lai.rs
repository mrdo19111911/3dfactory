//! Nút "Làm lại" = Ctrl+Y: đổi thanh → Hoàn tác → Làm lại cho lại đúng giá trị; hết bước thì không đổi gì.
mod gd_7_chung;

use gd_7_chung::*;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;

#[test]
fn nut_lam_lai_cho_lai_dung_gia_tri_va_het_buoc_thi_khong_lam_gi() {
    let mut u = UngDungXuong::gia(0);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u.dong_bo_xem();
    assert_eq!(u.xem.thong_tin.so_buoc_toi, 0);
    u.xu_ly(&[Lenh::Xem(LenhXem::LamLai)]);
    let goc = u.du_an.clone();
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "dai_tay".into(), cu: None, moi: Some(1.1) }]);
    let sau = u.du_an.clone();
    assert_ne!(sau, goc);
    u.xu_ly(&[Lenh::Xem(LenhXem::HoanTac)]);
    u.dong_bo_xem();
    assert_eq!((u.du_an.clone(), u.xem.thong_tin.so_buoc_toi), (goc, 1));
    u.xu_ly(&[Lenh::Xem(LenhXem::LamLai)]);
    u.dong_bo_xem();
    assert_eq!((u.du_an.clone(), u.xem.thong_tin.so_buoc_toi), (sau.clone(), 0), "Làm lại cho lại đúng giá trị");
    u.xu_ly(&[Lenh::Xem(LenhXem::LamLai)]);
    assert_eq!(u.du_an, sau, "hết bước: bấm không làm gì");
}
