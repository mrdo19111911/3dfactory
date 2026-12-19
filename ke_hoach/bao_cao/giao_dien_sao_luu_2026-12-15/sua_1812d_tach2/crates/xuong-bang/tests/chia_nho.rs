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
fn trang_thai_ba_truong_hop() {
    let n = Some(NguongTach::default());
    let x = |t: TachXem| XemGocNhin { tach: t, ..gia::goc_nhin() };
    assert_eq!(dong_trang_thai(&x(TachXem::default())), "chưa tách");
    assert_eq!(dong_trang_thai(&x(TachXem { ap: None, so_vuot: Some(66_772), so_tam: (0, 0) })), "sẽ tách 66.772 tam giác");
    assert_eq!(dong_trang_thai(&x(TachXem { ap: n, so_vuot: Some(5), so_tam: (70_000, 1_234_567) })), "sẽ tách 5 tam giác");
    assert_eq!(dong_trang_thai(&x(TachXem { ap: n, so_vuot: None, so_tam: (70_000, 1_234_567) })), "đã tách: 70.000 → 1.234.567 tam giác");
    assert_eq!(dong_trang_thai(&x(TachXem { ap: n, so_vuot: None, so_tam: (0, 0) })), "đang tách…");
}

#[test]
fn nut_tach_khong_tran_khi_hep() {
    for rong in [1280.0, 480.0, 240.0] {
        let mut p = Phien::moi(rong, 800.0);
        let mut b = BangGocNhin::default();
        let xem = XemGocNhin { tach: TachXem { ap: Some(NguongTach::default()), so_vuot: None, so_tam: (1, 2) }, ..gia::goc_nhin() };
        p.khung(&mut b, &xem, vec![]);
        p.khung(&mut b, &xem, vec![]);
        let o = b.vi_tri.lay("Tách tam giác").expect("thiếu nút");
        assert!(o.left() >= -0.5 && o.right() <= rong + 0.5, "rộng {rong}: nút tràn {o:?}");
    }
}
