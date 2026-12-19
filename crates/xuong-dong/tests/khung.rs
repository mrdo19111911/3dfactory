//! Test khói DONG-0.2: gọi các hàm thân giả, không panic.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia, DongTacGia};
use xuong_dong::kieu::*;

#[test]
fn khung_gia_va_bo_sinh_gia_chay() {
    let k = khung_gia(0, true, &[]);
    assert_eq!(k.so_xuong(), 53);
    let k2 = khung_gia(1, false, &[TenVrm::LeftToes, TenVrm::RightShoulder]);
    assert_eq!(k2.so_xuong(), 53 - 30 - 2);
    let ra = DongTacGia.sinh(&k, &ThamSo::moi(30.0).dat("so_khung", 12.0)).unwrap();
    assert_eq!(ra.cd.so_khung, 12);
    assert!(DongTacGia.sinh(&k, &ThamSo::moi(30.0).dat("so_khung", 0.0)).is_err());
    let cd = chuyen_dong_nghi_gia(&k, 4, 30.0);
    assert_eq!(cd.xoay.len(), 4 * 53);
}

#[test]
fn ham_gia_khong_panic() {
    let k = khung_gia(0, true, &[]);
    let mut cd = chuyen_dong_nghi_gia(&k, 2, 30.0);
    let i = bat(&k, TenVrm::LeftUpperArm).unwrap();
    xoay_the_gioi(&k, &mut cd, 0, i, Q::IDENTITY);
    let _ = delta_cha(&k, &cd, 1, i);
    assert_eq!(the_gioi_d(&k, &cd, 0).len(), k.so_xuong());
    let _ = truc_ban_le(&k, 0, 1, 2, TRUOC);
    let _ = diem_de(&k, Ben::Trai).unwrap();
    assert!(kiem_chuyen_dong(&k, &cd, &bang_gioi_han()).is_empty());
    assert_eq!(theo_ben(Ben::Phai, TenVrm::LeftHand), TenVrm::RightHand);
    assert!(LoiDong::ThieuXuong(vec![TenVrm::Hips]).to_string().contains("hips"));
}
