//! XUAT-2.13: bảng tên VRM 1.0 ↔ Unity Humanoid — đủ 55, đôi một khác, khứ hồi 2 chiều, tên lạ → None.

use std::collections::HashSet;
use xuong_kieu::kieu::TenVrm;
use xuong_xuat::doi_ten::{ten_unity, tu_unity};

#[test]
fn du_55_dich_doi_mot_khac_nhau() {
    let dich: Vec<&str> = TenVrm::TAT_CA.iter().map(|&t| ten_unity(t)).collect();
    assert_eq!(dich.len(), 55);
    assert!(dich.iter().all(|u| !u.is_empty() && u.trim() == *u));
    let khac: HashSet<&str> = dich.iter().copied().collect();
    assert_eq!(khac.len(), 55, "có tên Unity bị trùng");
}

#[test]
fn khu_hoi_hai_chieu() {
    for t in TenVrm::TAT_CA {
        assert_eq!(tu_unity(ten_unity(t)), Some(t), "{t:?}");
    }
    // Chiều Unity → VRM → Unity.
    for t in TenVrm::TAT_CA {
        let u = ten_unity(t);
        assert_eq!(tu_unity(u).map(ten_unity), Some(u));
    }
}

#[test]
fn mau_ten_chuan() {
    assert_eq!(ten_unity(TenVrm::Hips), "Hips");
    assert_eq!(ten_unity(TenVrm::UpperChest), "UpperChest");
    assert_eq!(ten_unity(TenVrm::LeftUpperArm), "LeftUpperArm");
    assert_eq!(ten_unity(TenVrm::RightToes), "RightToes");
    assert_eq!(ten_unity(TenVrm::LeftIndexIntermediate), "Left Index Intermediate");
    assert_eq!(ten_unity(TenVrm::RightLittleDistal), "Right Little Distal");
    // Ngón cái: Metacarpal/Proximal/Distal ↔ Proximal/Intermediate/Distal.
    assert_eq!(ten_unity(TenVrm::LeftThumbMetacarpal), "Left Thumb Proximal");
    assert_eq!(ten_unity(TenVrm::LeftThumbProximal), "Left Thumb Intermediate");
    assert_eq!(ten_unity(TenVrm::RightThumbDistal), "Right Thumb Distal");
}

#[test]
fn ten_la_tra_none() {
    for la in ["", "  ", "hips", "leftUpperArm", "LeftThumbProximal", "Left  Thumb Proximal", "Tail", "HIPS"] {
        assert_eq!(tu_unity(la), None, "{la:?}");
    }
}

#[test]
fn bo_khoang_trang_hai_dau() {
    assert_eq!(tu_unity("  Hips "), Some(TenVrm::Hips));
    assert_eq!(tu_unity("\tLeft Thumb Proximal\n"), Some(TenVrm::LeftThumbMetacarpal));
}
