//! Test KIỂM ĐỘC LẬP DONG-6.3 (phần b, tách từ `kiem_6_3.rs` để mỗi file ≤ 300 dòng; nội dung ca giữ nguyên):
//! tên giống một phần, trùng tên, rỗng/unicode, tra lẻ.

use xuong_dong_nhap::kieu::TenVrm::{self, *};
use xuong_dong_nhap::ten_xuong::{anh_xa_ten, chuan_hoa_ten, tra_ten};

fn mot(ten: &[&str]) -> (std::collections::BTreeMap<TenVrm, usize>, Vec<String>) {
    anh_xa_ten(&ten.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn ten_giong_mot_phan() {
    let (m, la) = mot(&["LeftHandIndex1", "LeftHand"]);
    assert_eq!((m.get(&LeftHand), m.get(&LeftIndexProximal)), (Some(&1), Some(&0)));
    assert!(la.is_empty());
    let (m, _) = mot(&["Spine1", "Spine"]);
    assert_eq!((m.get(&Spine), m.get(&Chest)), (Some(&1), Some(&0)));
    let (m, _) = mot(&["LeftForeArm", "LeftArm"]);
    assert_eq!((m.get(&LeftUpperArm), m.get(&LeftLowerArm)), (Some(&1), Some(&0)));
    let (m, la) = mot(&["LeftToe_End", "LeftToeBase"]);
    assert_eq!((m.get(&LeftToes), la), (Some(&1), vec!["LeftToe_End".to_string()]));
    // Đoạn xoắn đứng TRƯỚC xương chính vẫn không chiếm chỗ.
    let (m, la) = mot(&["DEF-upper_arm.L.001", "DEF-forearm.R.001", "DEF-upper_arm.L", "DEF-forearm.R"]);
    assert_eq!((m.get(&LeftUpperArm), m.get(&RightLowerArm)), (Some(&2), Some(&3)));
    assert_eq!(la.len(), 2);
    // Trùng tên: lần đầu thắng, lần sau vào danh sách lạ.
    let (m, la) = mot(&["LeftArm", "LeftArm"]);
    assert_eq!((m.get(&LeftUpperArm), la), (Some(&0), vec!["LeftArm".to_string()]));
}

#[test]
fn rong_unicode_va_tra_le() {
    let (m, la) = mot(&[]);
    assert!(m.is_empty() && la.is_empty());
    let la_ten = ["", "腰", "Ñandú", "левая_рука", "J_Bip_L_Händ", "éfemur", "l", "Left", "R_", "🦴", "DEF-", "mixamorig:"];
    let (m, la) = mot(&la_ten);
    assert!(m.is_empty(), "tên lạ/unicode bị nhận: {m:?}");
    assert_eq!(la, la_ten.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    for t in la_ten {
        assert_eq!(tra_ten(t), None, "{t}");
        let _ = chuan_hoa_ten(t);
    }
    assert_eq!(tra_ten("MIXAMORIG:RIGHTFOREARM"), Some(RightLowerArm));
    assert_eq!(tra_ten("def-UPPER_ARM.r"), Some(RightUpperArm));
    assert_eq!(tra_ten("j_bip_r_hand"), Some(RightHand));
    assert_eq!(tra_ten("DEF-thigh.R.001"), None);
    assert_eq!(chuan_hoa_ten("mixamorig:RightUpLeg"), chuan_hoa_ten("RIGHTUPLEG"));
}

