//! Test cho 7 mẫu giả (XUAT-4.1).

use super::*;
use crate::doc_acc::{doc_f64, doc_u32};
use crate::kieu::{kiem, Nhom, TAT_CA};
use std::collections::BTreeSet;

#[test]
fn tu_byte_doc_duoc_7_mau() {
    let ds = mau();
    assert_eq!(ds.len(), 7);
    for m in &ds {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap_or_else(|e| panic!("{}: {:?}", m.ten, e));
        assert_eq!(tl.bin.len(), crate::gia_bin::DAI_BIN, "{}", m.ten);
    }
}

#[test]
fn gltf_crate_doc_ok_mau_dung() {
    let g = gltf::Gltf::from_slice(&mau_dung()).expect("crate gltf đọc được mẫu đúng");
    assert_eq!(g.nodes().count(), 18);
    assert_eq!(g.skins().next().unwrap().joints().count(), 2);
    let p = g.meshes().next().unwrap().primitives().next().unwrap();
    assert_eq!(p.morph_targets().count(), 1);
    assert!(g.extensions_used().any(|e| e == "VRMC_vrm"));
}

#[test]
fn kiem_mau_dung_0_loi() {
    let tl = TaiLieu::tu_byte(&mau_dung()).unwrap();
    assert_eq!(kiem(&tl), vec![]);
}

#[test]
fn mau_hong_dung_ma() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let co: BTreeSet<MaLoi> = kiem(&tl).iter().map(|l| l.ma).collect();
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().collect();
        assert_eq!(co, can, "mẫu {}", m.ten);
    }
}

#[test]
fn mau_hong_phu_5_nhom_moi_mau_mot_ma() {
    let ds = mau();
    let mut nhom = BTreeSet::new();
    for m in &ds[1..] {
        assert_eq!(m.ky_vong.len(), 1, "{}", m.ten);
        assert_ne!(m.byte, ds[0].byte, "{}", m.ten);
        nhom.insert(format!("{:?}", m.ky_vong[0].nhom()));
    }
    assert_eq!(nhom.len(), 5);
    assert!(ds[0].ky_vong.is_empty());
}

#[test]
fn byte_tay_tu_nhat_quan() {
    // Tự kiểm byte viết tay bằng doc_acc (không chờ quy tắc): da đúng, chỉ số khớp < 2, morph đọc được.
    let tl = tai_lieu_dung();
    let w = doc_f64(&tl, 2).unwrap();
    for d in w.chunks(4) { assert!((d.iter().sum::<f64>() - 1.0).abs() < 1e-6); }
    assert!(doc_u32(&tl, 1).unwrap().iter().all(|&j| j < 2));
    assert_eq!(doc_u32(&tl, 5).unwrap(), vec![0, 1, 2]);
    assert_eq!(doc_f64(&tl, 4).unwrap()[29], -1.6f32 as f64);
    // Mẫu hỏng: tổng 0,9 ở đỉnh 1; accessor chỉ số vượt bufferView.
    let ds = mau();
    let hong = TaiLieu::tu_byte(&ds[1].byte).unwrap();
    let s1: f64 = doc_f64(&hong, 2).unwrap()[4..8].iter().sum();
    assert!((s1 - 0.9).abs() < 1e-6);
    let vuot = TaiLieu::tu_byte(&ds[2].byte).unwrap();
    assert_eq!(doc_f64(&vuot, 5).unwrap_err().ma, MaLoi::GltfAccessorNgoaiBuffer);
}

#[test]
fn tu_the_t_nhin_z() {
    // Tay trái ở +X, tay phải ở −X, không xoay; 15 xương bắt buộc đều được ánh xạ ở mẫu đúng.
    let j = json_dung();
    let x = |i: usize| j["nodes"][i]["translation"][0].as_f64().unwrap();
    assert!(x(3) > 0.0 && x(6) < 0.0);
    let hb = &j["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"];
    for ten in crate::qt_humanoid::XUONG_BAT_BUOC { assert!(hb[ten]["node"].is_u64(), "{ten}"); }
}

#[test]
fn ma_loi_khong_trung_dung_tien_to() {
    let chuoi: BTreeSet<&str> = TAT_CA.iter().map(|m| m.ma()).collect();
    assert_eq!(chuoi.len(), TAT_CA.len());
    assert_eq!(TAT_CA.len(), 44, "thêm biến thể MaLoi thì thêm vào TAT_CA");
    for m in TAT_CA {
        let tien_to = match m.nhom() {
            Nhom::Gltf => "GLTF_", Nhom::Humanoid => "HUM_", Nhom::Meta => "META_",
            Nhom::BieuCam => "BC_", Nhom::LoXo => "LX_",
        };
        assert!(m.ma().starts_with(tien_to) && !m.mo_ta().is_empty());
    }
}
