//! Test đơn vị của `luoi` (LOI-1.5).

use super::*;
use crate::khung::{LopXuong, Xuong};
use glam::Mat4;

/// Lưới 4 đỉnh, 2 tam giác, 2 xương, da hợp lệ, một nút gạt.
fn mau() -> NhanVat {
    let x = |ten: &str, cha| Xuong { ten: ten.into(), cha, nghi: Mat4::IDENTITY, dai: 0.1, lop: LopXuong::Chinh };
    let khung = BoKhung::moi(vec![x("goc", None), x("con", Some(0))], vec![]).unwrap();
    NhanVat {
        ten: "mau".into(),
        dinh: vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::ONE],
        tam: vec![[0, 1, 2], [1, 3, 2]],
        uv: Some(vec![Vec2::ZERO; 4]),
        phap: Some(vec![Vec3::Z; 4]),
        nhom: vec![
            NhomLuoi { tam: 0..1, vat_lieu: 0, loai: LoaiBe::Da },
            NhomLuoi { tam: 1..2, vat_lieu: 1, loai: LoaiBe::Toc },
        ],
        khung,
        da: Some(Da { con_tro: vec![0, 1, 2, 4, 5], xuong: vec![0, 1, 0, 1, 1], trong_so: vec![1.0, 1.0, 0.5, 0.5, 1.0] }),
        hinh: vec![Hinh { ten: "phinh".into(), chi_so: vec![1, 3], delta: vec![Vec3::Z; 2] }],
        ghi_chu: BTreeMap::new(),
    }
}

#[test]
fn nhom_mac_dinh_phu_het() {
    let nv = NhanVat { tam: vec![[0, 1, 2]; 5], hinh: vec![Hinh { ten: "phinh".into(), ..Default::default() }], ..Default::default() };
    let n = nv.nhom_hieu_luc();
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].tam, 0..5);
    assert_eq!(nv.vi_tri_hinh("phinh"), Some(0));
}

#[test]
fn mau_hop_le() {
    assert_eq!(mau().kiem(), Ok(()));
    assert_eq!(NhanVat::default().kiem(), Ok(()));
}

#[test]
fn bat_tam_tro_ngoai() {
    let mut nv = mau();
    nv.tam[1][2] = 4;
    assert!(matches!(nv.kiem(), Err(LoiKieu::ChiSoNgoai { chi_so: 4, gioi_han: 4, .. })));
}

#[test]
fn bat_da_khac_so_dinh() {
    let mut nv = mau();
    nv.dinh.pop();
    nv.uv = None;
    nv.phap = None;
    nv.tam = vec![[0, 1, 2]];
    nv.nhom.clear();
    nv.hinh.clear();
    assert!(matches!(nv.kiem(), Err(LoiKieu::KichThuoc { can: 4, co: 5, .. })));
}

#[test]
fn bat_da_tro_xuong_khong_co() {
    let mut nv = mau();
    nv.da.as_mut().unwrap().xuong[4] = 2;
    assert!(matches!(nv.kiem(), Err(LoiKieu::ChiSoNgoai { chi_so: 2, gioi_han: 2, .. })));
}

#[test]
fn bat_hinh_khong_tang_va_ngoai() {
    let mut nv = mau();
    nv.hinh[0].chi_so = vec![3, 1];
    assert!(matches!(nv.kiem(), Err(LoiKieu::KhongTang(_))));
    nv.hinh[0].chi_so = vec![1, 1];
    assert!(matches!(nv.kiem(), Err(LoiKieu::KhongTang(_))));
    nv.hinh[0].chi_so = vec![1, 7];
    assert!(matches!(nv.kiem(), Err(LoiKieu::ChiSoNgoai { chi_so: 7, .. })));
    nv.hinh[0].chi_so = vec![1];
    assert!(matches!(nv.kiem(), Err(LoiKieu::KichThuoc { .. })));
}

#[test]
fn bat_uv_phap_sai_do_dai() {
    let mut nv = mau();
    nv.uv = Some(vec![Vec2::ZERO; 3]);
    assert!(matches!(nv.kiem(), Err(LoiKieu::KichThuoc { can: 4, co: 3, .. })));
    let mut nv = mau();
    nv.phap = Some(vec![Vec3::Z; 5]);
    assert!(matches!(nv.kiem(), Err(LoiKieu::KichThuoc { can: 4, co: 5, .. })));
}

#[test]
fn bat_nhom_chong_hoac_vuot() {
    let mut nv = mau();
    nv.nhom[1].tam = 0..2;
    assert!(nv.kiem().is_err());
    let mut nv = mau();
    nv.nhom[1].tam = 1..3;
    assert!(matches!(nv.kiem(), Err(LoiKieu::ChiSoNgoai { chi_so: 3, .. })));
}

#[test]
fn bat_nan() {
    let mut nv = mau();
    nv.dinh[2].y = f32::NAN;
    assert!(matches!(nv.kiem(), Err(LoiKieu::KhongHuuHan(_))));
}
