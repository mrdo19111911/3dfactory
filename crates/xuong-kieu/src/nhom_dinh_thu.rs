//! Test của `nhom_dinh` (NhomTrongSo, KhopRigify) — gồm đúng ca của `xuong-mat/src/tam.rs` để MAT thay được
//! bằng `pub use` mà không đổi hành vi.

use super::*;
use glam::Vec3;

#[test]
fn nhom_va_khop_nhu_mat_tam() {
    let mut g = NhomTrongSo::rong();
    g.them("DEF-jaw", &[1, 2], &[1.0, 0.5]);
    g.them("DEF-tongue", &[3], &[1.0]);
    assert_eq!(g.so_nhom(), 2);
    assert_eq!(g.nhom("DEF-tongue").unwrap().0, &[3]);
    assert_eq!(g.nhom("DEF-jaw").unwrap(), (&[1u32, 2][..], &[1.0f32, 0.5][..]));
    assert!(g.nhom("khong").is_none());
    assert_eq!(g.con_tro, vec![0, 2, 3]);
    assert_eq!(g.kiem(4), Ok(()));
    let mut k = KhopRigify::default();
    k.them("joint_eye.L_head", KhopDinh::co_dinh(Vec3::X));
    assert_eq!(k.tim("joint_eye.L_head").unwrap().lech, Vec3::X);
    assert!(k.tim("joint_eye.L_tail").is_none());
    assert_eq!(k.kiem(0), Ok(()));
}

#[test]
fn default_va_rong_deu_0_nhom() {
    let mut g = NhomTrongSo::default();
    assert_eq!((g.so_nhom(), g.kiem(0)), (0, Ok(())));
    assert!(g.nhom("x").is_none());
    g.them("a", &[0], &[1.0]);
    assert_eq!((g.con_tro.clone(), g.kiem(1)), (vec![0, 1], Ok(())));
    assert_eq!(NhomTrongSo::rong().kiem(0), Ok(()));
}

#[test]
fn kiem_bat_sai() {
    let mut g = NhomTrongSo::rong();
    g.them("a", &[2, 1], &[1.0, 1.0]);
    assert!(g.kiem(5).is_err(), "đỉnh không tăng dần");
    let mut g = NhomTrongSo::rong();
    g.them("a", &[1, 1], &[1.0, 1.0]);
    assert!(g.kiem(5).is_err(), "đỉnh lặp");
    let mut g = NhomTrongSo::rong();
    g.them("a", &[1, 7], &[1.0, 1.0]);
    assert!(matches!(g.kiem(5), Err(LoiKieu::ChiSoNgoai { chi_so: 7, .. })));
    let mut g = NhomTrongSo::rong();
    g.them("a", &[1], &[f32::NAN]);
    assert!(matches!(g.kiem(5), Err(LoiKieu::KhongHuuHan(_))));
    let mut g = NhomTrongSo::rong();
    g.them("a", &[1, 2], &[1.0]);
    assert!(matches!(g.kiem(5), Err(LoiKieu::KichThuoc { .. })));
    let mut g = NhomTrongSo::rong();
    g.them("a", &[1], &[1.0]);
    g.con_tro.push(1);
    assert!(g.kiem(5).is_err(), "con_tro thừa");
    let mut k = KhopRigify::default();
    k.them("joint_x_head", KhopDinh { chi_so: vec![9], trong_so: vec![1.0], lech: Vec3::ZERO });
    assert!(k.kiem(5).is_err());
    k.ten.push("thua".into());
    assert!(matches!(k.kiem(10), Err(LoiKieu::KichThuoc { .. })));
}
