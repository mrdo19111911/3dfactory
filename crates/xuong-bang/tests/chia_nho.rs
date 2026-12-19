//! Phần còn hợp lệ của test "chia nhỏ" cũ: số có dấu chấm ngăn nghìn, dòng trạng thái, nút Tách không tràn cửa sổ hẹp.
//! (Popup Tách: xem `tach.rs`.)
mod chung;
use chung::Phien;
use xuong_bang::chia_nho::{dong_trang_thai, so_cham};
use xuong_bang::gia;
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;
use xuong_bang::kieu_xem::TachXem;

#[test]
fn so_cham_ngan_nghin() {
    assert_eq!([0, 999, 1000, 70_000, 1_234_567].map(so_cham), ["0", "999", "1.000", "70.000", "1.234.567"]);
}

#[test]
fn trang_thai_cac_ca() {
    let (ap, mac) = (Some(NguongTach { canh_mm: 12.0, goc_do: 30.0 }), NguongTach::default());
    let x = |t: TachXem| XemGocNhin { tach: t, ..gia::goc_nhin() };
    let t = TachXem::default();
    // popup mở, nháp = ap
    let nhap_ap = ap.unwrap();
    assert_eq!(dong_trang_thai(&x(TachXem { ap, so_tam: (70_000, 1_234_567), ..t }), nhap_ap), "đã tách: 70.000 → 1.234.567 tam giác");
    assert_eq!(
        dong_trang_thai(&x(TachXem { ap, so_tam: (70_000, 1_500_000), cham_tran: true, ..t }), nhap_ap),
        "đã tách: 70.000 → 1.500.000 tam giác (có lưới chạm trần 1,5 triệu)"
    );
    assert_eq!(dong_trang_thai(&x(TachXem { ap, ..t }), nhap_ap), "đang tách…");
    // nháp khác ap: có số → xem trước; chưa có số → đang đo
    assert_eq!(dong_trang_thai(&x(TachXem { so_vuot: Some(66_772), ..t }), mac), "sẽ tách 66.772 tam giác");
    assert_eq!(dong_trang_thai(&x(TachXem { ap, so_vuot: Some(5), so_tam: (7, 9), ..t }), mac), "sẽ tách 5 tam giác");
    assert_eq!(dong_trang_thai(&x(t), mac), "đang đo…");
    assert_eq!(dong_trang_thai(&x(TachXem { ap, so_tam: (7, 9), ..t }), mac), "đang đo…");
}

#[test]
fn nut_tach_khong_tran_khi_hep() {
    for rong in [1280.0, 480.0, 240.0] {
        let mut p = Phien::moi(rong, 800.0);
        let mut b = BangGocNhin::default();
        let xem = XemGocNhin { tach: TachXem { ap: Some(NguongTach::default()), so_vuot: None, so_tam: (1, 2), cham_tran: false }, ..gia::goc_nhin() };
        p.khung(&mut b, &xem, vec![]);
        p.khung(&mut b, &xem, vec![]);
        let o = b.vi_tri.lay("Tách tam giác").expect("thiếu nút");
        assert!(o.left() >= -0.5 && o.right() <= rong + 0.5, "rộng {rong}: nút tràn {o:?}");
    }
}
