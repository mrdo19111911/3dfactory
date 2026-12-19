//! Test khói DONG-0.2 cho `xuong-dong-tac`: mọi động tác đăng ký chạy trên khung giả, không panic.

use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

#[test]
fn moi_dong_tac_chay_tren_khung_gia() {
    let ds = danh_sach();
    assert_eq!(ds.len(), 7);
    for (ca, k) in cac_khung_gia() {
        for bs in &ds {
            let ra = bs.sinh(&k, &ThamSo::moi(30.0));
            assert!(ra.is_ok(), "{ca}/{}: {:?}", bs.ten(), ra.err());
            assert_eq!(ra.unwrap().cd.so_xuong, k.so_xuong());
        }
    }
}

#[test]
fn tham_so_ngoai_khoang_bao_loi() {
    let k = &cac_khung_gia()[0].1;
    let ts = ThamSo::moi(30.0).dat("toc_do", 99.0);
    assert!(matches!(DiBo.sinh(k, &ts), Err(LoiDong::ThamSoSai(_))));
    assert!(di_bo(k, &ThamSoDiBo::default()).is_ok());
    assert!(tho(k, 4.0, 30.0).is_ok());
}
