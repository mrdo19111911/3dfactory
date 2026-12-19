//! Test `lop`: tổng xương, dựng lớp trên cầu giả với bảng rút gọn.

use super::*;
use crate::bang_duong::dung_duong;
use crate::cay::kiem_cay;
use crate::kieu::{DacTaDuong, KhopDinh, SO_XUONG_RIGIFY, Vec3};
use xuong_mat_hinh::gia::cau;

#[test]
fn tong_trong_dich() {
    let t = tong_xuong(&bang_lop());
    assert_eq!(t, 94);
    assert!((150..=200).contains(&(SO_XUONG_RIGIFY + t)));
    assert!(((170 - 20)..=(170 + 20)).contains(&(SO_XUONG_RIGIFY + t)));
}

#[test]
fn dung_lop_tren_cau_gia() {
    let (dinh, tam) = cau(Vec3::ZERO, 0.08, 32, 64);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let v = |i: u32, j: u32| 1 + (i - 1) * 64 + j;
    let moc: Vec<(String, u32)> =
        [("a_t", v(10, 4)), ("b_t", v(14, 12)), ("a_p", v(10, 60)), ("b_p", v(14, 52))].iter().map(|(t, i)| (t.to_string(), *i)).collect();
    let duong: Vec<_> = [("x.L", "_t"), ("x.R", "_p")]
        .iter()
        .map(|(ten, d)| {
            let dt = DacTaDuong { ten: ten.to_string(), moc: vec![format!("a{d}"), format!("b{d}")], kin: false };
            dung_duong(&be, &dt, &moc).unwrap()
        })
        .collect();
    let gia = |ten: &str| XuongMat { ten: ten.into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(Vec3::ZERO), duoi: KhopDinh::co_dinh(Vec3::Y) };
    let rigify = vec![gia("eye.L"), gia("jaw")];
    let bang = [DongLop { vung: "v", hang: "h", so_xuong: 3, duong: "x", hai_ben: true, cach: CachRai::Trong, cha: ChaLop::Ham }];
    let bo = dung_lop(&be, &duong, &rigify, &bang).unwrap();
    assert_eq!((bo.xuong.len(), bo.so_rigify, bo.tren_duong.len()), (8, 2, 6));
    assert_eq!(bo.xuong[2].ten, "v.h.L.00");
    assert_eq!(bo.xuong[7].ten, "v.h.R.02");
    assert!(bo.xuong[2..].iter().all(|x| x.cha == 1));
    kiem_cay(&bo.xuong).unwrap();
    assert_eq!(bo.tren_duong[3].duong, "x.R");
    // Thiếu jaw / thiếu đường → lỗi.
    assert!(dung_lop(&be, &duong, &rigify[..1], &bang).is_err());
    assert!(dung_lop(&be, &duong[..1], &rigify, &bang).is_err());
}
