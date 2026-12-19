//! Test DONG-6.3: bảng tên xương nguồn → TenVrm cho 4 bộ tên mẫu + tên VRM chuẩn.

use std::collections::BTreeSet;
use xuong_dong_nhap::kieu::*;
use xuong_dong_nhap::kieu::TenVrm::*;

/// Một bộ tên mẫu: danh sách tên, ánh xạ mong đợi (TenVrm, tên), tên phải "không nhận ra".
struct Bo {
    ten: Vec<String>,
    mong: Vec<(TenVrm, String)>,
    la: Vec<String>,
}

/// Dựng bộ: `giua` là tên xương giữa; `ben` là mẫu có dấu `@` (thay bằng `t` cho trái, `p` cho phải).
/// `None` = tên phải nằm trong danh sách không nhận ra. Bên phải mong đợi = `doi_ben()` của bên trái.
fn dung(giua: &[(&str, Option<TenVrm>)], ben: &[(&str, Option<TenVrm>)], t: &str, p: &str) -> Bo {
    let mut bo = Bo { ten: vec![], mong: vec![], la: vec![] };
    let mut them = |s: String, v: Option<TenVrm>| {
        match v {
            Some(v) => bo.mong.push((v, s.clone())),
            None => bo.la.push(s.clone()),
        }
        bo.ten.push(s);
    };
    for (s, v) in giua {
        them(s.to_string(), *v);
    }
    for (thay, phai) in [(t, false), (p, true)] {
        for (s, v) in ben {
            them(s.replace('@', thay), v.map(|v| if phai { v.doi_ben() } else { v }));
        }
    }
    bo
}

/// Kiểm một bộ: đúng chỉ số, đủ bắt buộc, trái/phải không lẫn, tên lạ đúng chỗ, chỉ số không trùng.
fn kiem(bo: &Bo) {
    let (map, la) = anh_xa_ten(&bo.ten);
    let chi_so = |s: &str| bo.ten.iter().position(|x| x == s).unwrap();
    for (v, s) in &bo.mong {
        assert_eq!(map.get(v), Some(&chi_so(s)), "{v:?} phải trỏ tới {s}");
    }
    assert_eq!(map.len(), bo.mong.len(), "thừa ánh xạ: {map:?}");
    for v in TenVrm::BAT_BUOC {
        assert!(map.contains_key(&v), "thiếu xương bắt buộc {v:?}");
    }
    for (v, i) in &map {
        if v.doi_ben() != *v {
            assert_ne!(map.get(&v.doi_ben()), Some(i), "{v:?} lẫn bên");
        }
    }
    for s in &bo.la {
        assert!(la.contains(s), "{s} phải là không nhận ra");
    }
    assert_eq!(la.len(), bo.la.len(), "danh sách không nhận ra: {la:?}");
    let duy_nhat: BTreeSet<usize> = map.values().copied().collect();
    assert_eq!(duy_nhat.len(), map.len());
}

/// Mẫu ngón: `tien` + tên ngón + số đốt; đốt 4 (đầu mút) phải không nhận ra nếu `co4`.
fn ngon(tien: &str, ten_ngon: [&str; 5], co4: bool) -> Vec<(String, Option<TenVrm>)> {
    let mut r = vec![];
    for (f, n) in ten_ngon.iter().enumerate() {
        for j in 0..if co4 { 4 } else { 3 } {
            let v = (j < 3).then(|| TenVrm::TAT_CA[LeftThumbMetacarpal.chi_so() + 3 * f + j]);
            r.push((format!("{tien}{n}{}", j + 1), v));
        }
    }
    r
}

fn gop<'a>(a: &'a [(&'a str, Option<TenVrm>)], b: &'a [(String, Option<TenVrm>)]) -> Vec<(&'a str, Option<TenVrm>)> {
    a.iter().copied().chain(b.iter().map(|(s, v)| (s.as_str(), *v))).collect()
}

#[test]
fn bo_mixamo() {
    let giua = [("mixamorig:Hips", Some(Hips)), ("mixamorig:Spine", Some(Spine)), ("mixamorig:Spine1", Some(Chest)),
        ("mixamorig:Spine2", Some(UpperChest)), ("mixamorig:Neck", Some(Neck)), ("mixamorig:Head", Some(Head)),
        ("mixamorig:HeadTop_End", None), ("End Site", None), ("mixamorig:LeftHandIK", None), ("Hair_01", None)];
    let ben = [("mixamorig:@Shoulder", Some(LeftShoulder)), ("mixamorig:@Arm", Some(LeftUpperArm)),
        ("mixamorig:@ForeArm", Some(LeftLowerArm)), ("mixamorig:@Hand", Some(LeftHand)),
        ("mixamorig:@UpLeg", Some(LeftUpperLeg)), ("mixamorig:@Leg", Some(LeftLowerLeg)),
        ("mixamorig:@Foot", Some(LeftFoot)), ("mixamorig:@ToeBase", Some(LeftToes)), ("mixamorig:@Toe_End", None)];
    let ng = ngon("mixamorig:@Hand", ["Thumb", "Index", "Middle", "Ring", "Pinky"], true);
    kiem(&dung(&giua, &gop(&ben, &ng), "Left", "Right"));
}

#[test]
fn bo_cmu_asf() {
    let giua = [("hip", Some(Hips)), ("lowerback", Some(Spine)), ("upperback", Some(Chest)),
        ("thorax", Some(UpperChest)), ("lowerneck", Some(Neck)), ("upperneck", None), ("head", Some(Head)),
        ("End Site", None)];
    let ben = [("@hipjoint", None), ("@femur", Some(LeftUpperLeg)), ("@tibia", Some(LeftLowerLeg)),
        ("@foot", Some(LeftFoot)), ("@toes", Some(LeftToes)), ("@clavicle", Some(LeftShoulder)),
        ("@humerus", Some(LeftUpperArm)), ("@radius", Some(LeftLowerArm)), ("@wrist", Some(LeftHand)),
        ("@hand", None), ("@fingers", None), ("@thumb", None)];
    kiem(&dung(&giua, &ben, "l", "r"));
}

#[test]
fn bo_cmu_motionbuilder() {
    let giua = [("Hips", Some(Hips)), ("LowerBack", Some(Spine)), ("Spine", Some(Chest)),
        ("Spine1", Some(UpperChest)), ("Neck", Some(Neck)), ("Neck1", None), ("Head", Some(Head))];
    let ben = [("@HipJoint", None), ("@UpLeg", Some(LeftUpperLeg)), ("@Leg", Some(LeftLowerLeg)),
        ("@Foot", Some(LeftFoot)), ("@ToeBase", Some(LeftToes)), ("@Shoulder", Some(LeftShoulder)),
        ("@Arm", Some(LeftUpperArm)), ("@ForeArm", Some(LeftLowerArm)), ("@Hand", Some(LeftHand)),
        ("@FingerBase", None), ("@HandIndex1", Some(LeftIndexProximal)), ("@Thumb", None)];
    // CMU cgspeed dùng "LHipJoint"/"LThumb" (chữ cái) lẫn "LeftUpLeg" (chữ đủ): thử dạng chữ đủ.
    kiem(&dung(&giua, &ben, "Left", "Right"));
}

#[test]
fn bo_rigify() {
    let giua = [("root", None), ("DEF-spine", Some(Hips)), ("DEF-spine.001", Some(Spine)),
        ("DEF-spine.002", Some(Chest)), ("DEF-spine.003", Some(UpperChest)), ("DEF-spine.004", Some(Neck)),
        ("DEF-spine.005", None), ("DEF-spine.006", Some(Head)), ("MCH-torso", None), ("ORG-spine", None),
        ("DEF-jaw", Some(Jaw))];
    let ben = [("DEF-pelvis.@", None), ("DEF-thigh.@", Some(LeftUpperLeg)), ("DEF-thigh.@.001", None),
        ("DEF-shin.@", Some(LeftLowerLeg)), ("DEF-shin.@.001", None), ("DEF-foot.@", Some(LeftFoot)),
        ("DEF-toe.@", Some(LeftToes)), ("DEF-shoulder.@", Some(LeftShoulder)),
        ("DEF-upper_arm.@", Some(LeftUpperArm)), ("DEF-upper_arm.@.001", None),
        ("DEF-forearm.@", Some(LeftLowerArm)), ("DEF-forearm.@.001", None), ("DEF-hand.@", Some(LeftHand)),
        ("DEF-palm.01.@", None), ("DEF-breast.@", None), ("hand_ik.@", None)];
    let mut ng = vec![];
    for (f, n) in ["thumb", "f_index", "f_middle", "f_ring", "f_pinky"].iter().enumerate() {
        for j in 0..3 {
            let v = TenVrm::TAT_CA[LeftThumbMetacarpal.chi_so() + 3 * f + j];
            ng.push((format!("DEF-{n}.0{}.@", j + 1), Some(v)));
        }
    }
    kiem(&dung(&giua, &gop(&ben, &ng), "L", "R"));
}

#[test]
fn bo_vroid() {
    let giua = [("Root", None), ("J_Bip_C_Hips", Some(Hips)), ("J_Bip_C_Spine", Some(Spine)),
        ("J_Bip_C_Chest", Some(Chest)), ("J_Bip_C_UpperChest", Some(UpperChest)), ("J_Bip_C_Neck", Some(Neck)),
        ("J_Bip_C_Head", Some(Head)), ("J_Sec_Hair1_01", None), ("J_Sec_Hair2_01", None)];
    let ben = [("J_Adj_@_FaceEye", Some(LeftEye)), ("J_Bip_@_Shoulder", Some(LeftShoulder)),
        ("J_Bip_@_UpperArm", Some(LeftUpperArm)), ("J_Bip_@_LowerArm", Some(LeftLowerArm)),
        ("J_Bip_@_Hand", Some(LeftHand)), ("J_Bip_@_UpperLeg", Some(LeftUpperLeg)),
        ("J_Bip_@_LowerLeg", Some(LeftLowerLeg)), ("J_Bip_@_Foot", Some(LeftFoot)),
        ("J_Bip_@_ToeBase", Some(LeftToes)), ("J_Sec_@_Bust1", None), ("J_Bip_@_ToeBase_end", None)];
    let ng = ngon("J_Bip_@_", ["Thumb", "Index", "Middle", "Ring", "Little"], false);
    kiem(&dung(&giua, &gop(&ben, &ng), "L", "R"));
}

#[test]
fn ten_vrm_chuan_khu_hoi_du_55() {
    for v in TenVrm::TAT_CA {
        assert_eq!(tra_ten(v.ten()), Some(v), "{}", v.ten());
    }
    let ten: Vec<String> = TenVrm::TAT_CA.iter().map(|v| v.ten().to_string()).collect();
    let (map, la) = anh_xa_ten(&ten);
    assert!(la.is_empty(), "{la:?}");
    assert_eq!(map.len(), 55);
    for (i, v) in TenVrm::TAT_CA.iter().enumerate() {
        assert_eq!(map[v], i);
    }
}

#[test]
fn chuan_hoa_moi_dang_ben() {
    for (vao, ra) in [("LeftUpLeg", "leftupleg"), ("upperarm_L", "leftupperarm"), ("UpperArm.R", "rightupperarm"),
        ("L_UpperArm", "leftupperarm"), ("UpperArmLeft", "leftupperarm"), ("lhumerus", "lefthumerus"),
        ("rfemur", "rightfemur"), ("lowerback", "lowerback"), ("mixamorig:LeftArm", "leftarm"),
        ("DEF-upper_arm.L", "leftupperarm"), ("J_Bip_R_LowerArm", "rightlowerarm"), ("J_Bip_C_Hips", "hips"),
        ("mixamorig:Spine1", "spine1"), ("Right Hand", "righthand")] {
        assert_eq!(chuan_hoa_ten(vao), ra, "{vao}");
    }
    assert_eq!(tra_ten("hand_R"), Some(RightHand));
    assert_eq!(tra_ten("DEF-upper_arm.R.001"), None);
}

#[test]
fn uu_tien_chinh_xac_roi_som_nhat() {
    let ten: Vec<String> = ["LeftHand", "leftHand", "hip", "Hips"].iter().map(|s| s.to_string()).collect();
    let (map, la) = anh_xa_ten(&ten);
    assert_eq!(map[&LeftHand], 1);
    assert_eq!(map[&Hips], 2);
    assert_eq!(la, vec!["LeftHand".to_string(), "Hips".to_string()]);
}
