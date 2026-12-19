//! Test đơn vị của `chuyen_dong`.

use super::*;

#[test]
fn nghi_toan_don_vi() {
    let k = BoKhung::rong();
    let cd = ChuyenDong::nghi(&k, 4, 30.0, "nghi");
    assert_eq!(cd.xoay.len(), 0);
    assert_eq!(cd.so_khung, 4);
    let h = HoatAnh { fps: 30.0, so_khung: 60, ..Default::default() };
    assert_eq!(h.dai_giay(), 2.0);
}

fn khung2() -> BoKhung {
    use crate::khung::{LopXuong, Xuong};
    let x = |ten: &str, cha| Xuong { ten: ten.into(), cha, nghi: glam::Mat4::IDENTITY, dai: 0.1, lop: LopXuong::Chinh };
    BoKhung::moi(vec![x("goc", None), x("con", Some(0))], vec![]).unwrap()
}

#[test]
fn nghi_la_dong_nhat_va_hop_le() {
    let k = khung2();
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "nghi");
    assert_eq!((cd.xoay.len(), cd.tinh_tien.len(), cd.o(2, 1)), (6, 6, 5));
    assert!(cd.xoay.iter().all(|&q| q == Quat::IDENTITY) && cd.tinh_tien.iter().all(|&t| t == Vec3::ZERO));
    assert!(cd.lap && cd.meta.is_empty());
    cd.meta.insert("nguon".into(), "\"thu\"".into());
    assert_eq!(cd.kiem(&k), Ok(()));
}

#[test]
fn bat_sai_fb() {
    let k = khung2();
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "x");
    cd.xoay.pop();
    assert!(matches!(cd.kiem(&k), Err(LoiKieu::KichThuoc { can: 6, co: 5, .. })));
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "x");
    cd.tinh_tien.push(Vec3::ZERO);
    assert!(matches!(cd.kiem(&k), Err(LoiKieu::KichThuoc { can: 6, co: 7, .. })));
    let cd = ChuyenDong::nghi(&BoKhung::rong(), 3, 30.0, "x");
    assert!(matches!(cd.kiem(&k), Err(LoiKieu::KichThuoc { can: 2, co: 0, .. })));
}

#[test]
fn bat_hinh_sai_do_dai() {
    let k = khung2();
    let mut cd = ChuyenDong::nghi(&k, 3, 30.0, "x");
    cd.hinh.push(("phinh".into(), vec![0.0; 3]));
    assert_eq!(cd.kiem(&k), Ok(()));
    cd.hinh.push(("xep".into(), vec![0.0; 2]));
    assert!(matches!(cd.kiem(&k), Err(LoiKieu::KichThuoc { can: 3, co: 2, .. })));
}

#[test]
fn bat_fps_nan_quat_khong_don_vi() {
    let k = khung2();
    let mut cd = ChuyenDong::nghi(&k, 2, 0.0, "x");
    assert!(cd.kiem(&k).is_err());
    cd.fps = 24.0;
    cd.tinh_tien[1].x = f32::NAN;
    assert!(matches!(cd.kiem(&k), Err(LoiKieu::KhongHuuHan(_))));
    cd.tinh_tien[1].x = 0.0;
    cd.xoay[3] = Quat::from_xyzw(0.0, 0.0, 0.0, 1.01);
    assert!(cd.kiem(&k).is_err());
    cd.xoay[3] = Quat::from_xyzw(0.0, 0.0, 0.0, 1.0005);
    assert_eq!(cd.kiem(&k), Ok(()));
}

/// Đợt 1 (yêu cầu DONG #1): `ChuyenDong`, `TuThe` có Serialize/Deserialize khi bật feature `serde`.
#[cfg(feature = "serde")]
#[test]
fn co_serde() {
    fn can<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    can::<ChuyenDong>();
    can::<TuThe>();
}
