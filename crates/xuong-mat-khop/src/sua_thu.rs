//! Test giả của `sua` trên đầu giả (`gia::ca_gia`).

use super::*;
use crate::gia::ca_gia;

#[test]
fn sua_bu_dung_phan_du() {
    let c = ca_gia();
    let nen = &c.vung.dau.nv.dinh;
    let mut dich = nen.clone();
    dich[100] += Vec3::new(0.001, 0.0, 0.0);
    let s = hinh_sua_tu_du(NutArkit::MouthPressLeft, &dich, nen, &c.khung, 1e-6);
    assert_eq!(s.hinh.chi_so, vec![100]);
    let mut out = nen.clone();
    ap_hinh_sua(&s, 1.0, &c.khung, &mut out);
    assert!(out[100].distance(dich[100]) < 1e-7);
}

/// Ca: "xương" dời đều 1 mm theo +y ở 40 đỉnh đầu; L3 dời 1,2 mm +y ở 30 đỉnh đầu + 0,004 mm ở đỉnh 50.
fn ca() -> (Vec<Vec3>, Hinh, Vec<Vec3>) {
    let nen = ca_gia().vung.dau.nv.dinh;
    let mut dat = nen.clone();
    dat.iter_mut().take(40).for_each(|p| p.y += 0.001);
    let mut chi_so: Vec<u32> = (0..30).collect();
    let mut delta = vec![Vec3::new(0.0, 0.0012, 0.0); 30];
    chi_so.push(50);
    delta.push(Vec3::new(4e-6, 0.0, 0.0));
    (nen, Hinh { ten: "x".into(), chi_so, delta }, dat)
}

#[test]
fn sua_tu_khop_bu_va_khong_dung_dinh_cung() {
    let c = ca_gia();
    let (nen, dich, dat) = ca();
    let mut chon = vec![true; nen.len()];
    chon[5] = false; // "răng": không nhận hình sửa
    let s = sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat, &c.khung, &chon, 0.0).unwrap();
    assert_eq!(s.ten, "mouthSmileLeft_sua");
    assert_eq!(s.kich, vec![(NutArkit::MouthSmileLeft, 1.0)]);
    assert!(!s.hinh.chi_so.contains(&5));
    let mut out = dat.clone();
    ap_hinh_sua(&s, 1.0, &c.khung, &mut out);
    let mut muc = nen.clone();
    dich.chi_so.iter().zip(&dich.delta).for_each(|(&i, d)| muc[i as usize] += *d);
    for i in 0..nen.len() {
        let e = out[i].distance(muc[i]);
        if i == 5 {
            assert_eq!(out[5], dat[5], "đỉnh không chọn phải giữ nguyên kết quả xương");
        } else {
            assert!(e < 1e-7, "đỉnh {i}: lệch {e}");
        }
    }
    // Đỉnh 30..40: xương kéo theo (rò) → hình sửa kéo về nền.
    assert!(s.hinh.chi_so.contains(&35));
}

#[test]
fn sua_tu_khop_bo_du_nho() {
    let c = ca_gia();
    let (nen, dich, dat) = ca();
    let chon = vec![true; nen.len()];
    // |dư| lớn nhất 1 mm (đỉnh 30..40); 1 % = 0,01 mm → bỏ đỉnh 50 (0,004 mm), giữ 0,2 mm (đỉnh 0..30).
    let s = sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat, &c.khung, &chon, 0.01).unwrap();
    assert!(!s.hinh.chi_so.contains(&50));
    assert_eq!(s.hinh.chi_so, (0..40).collect::<Vec<u32>>());
}

#[test]
fn sua_tu_khop_bao_loi() {
    let c = ca_gia();
    let (nen, mut dich, dat) = ca();
    let chon = vec![true; nen.len()];
    assert!(matches!(sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat[1..], &c.khung, &chon, 0.0), Err(LoiMat::KichThuoc { .. })));
    assert!(matches!(sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat, &c.khung, &chon[1..], 0.0), Err(LoiMat::KichThuoc { .. })));
    dich.chi_so[0] = nen.len() as u32;
    assert!(matches!(sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat, &c.khung, &chon, 0.0), Err(LoiMat::KichThuoc { .. })));
    dich.chi_so[0] = 0;
    dich.delta[0].x = f32::NAN;
    assert!(sua_tu_khop(NutArkit::MouthSmileLeft, &nen, &dich, &dat, &c.khung, &chon, 0.0).is_err());
}
