//! Test KIỂM ĐỘC LẬP DONG-6.3 (agent kiểm viết, không chép test tác giả).
//! 4 bộ tên mẫu đầy đủ (Mixamo có/không tiền tố, CMU cgspeed, Rigify DEF-, VRoid) + ca khó.
//! Bộ phụ (CMU ASF thô, CMU DAZ-friendly, Rigify đủ xương điều khiển) chỉ IN kết quả, không xét đạt/trượt.

use std::collections::BTreeSet;
use xuong_dong_nhap::kieu::TenVrm::{self, *};
use xuong_dong_nhap::ten_xuong::anh_xa_ten;

/// Kỳ vọng cho một tên: D = phải ánh xạ tới TenVrm này; L = phải vào "không nhận ra"; B = không xét.
#[derive(Clone, Copy)]
enum K {
    D(TenVrm),
    L,
    B,
}
use K::*;

/// 15 xương ngón trái viết tay theo thứ tự cái, trỏ, giữa, áp út, út × 3 đốt.
const NGON_T: [[TenVrm; 3]; 5] = [
    [LeftThumbMetacarpal, LeftThumbProximal, LeftThumbDistal],
    [LeftIndexProximal, LeftIndexIntermediate, LeftIndexDistal],
    [LeftMiddleProximal, LeftMiddleIntermediate, LeftMiddleDistal],
    [LeftRingProximal, LeftRingIntermediate, LeftRingDistal],
    [LeftLittleProximal, LeftLittleIntermediate, LeftLittleDistal],
];

type Bo = Vec<(String, K)>;

fn g(bo: &mut Bo, ten: &str, k: K) {
    bo.push((ten.to_string(), k));
}

/// Thêm mẫu một bên: `@` thay bằng `tt` (trái) hoặc `tp` (phải); kỳ vọng phải = doi_ben của trái.
fn ben(bo: &mut Bo, mau: &[(&str, K)], tt: &str, tp: &str) {
    for (t, phai) in [(tt, false), (tp, true)] {
        for (m, k) in mau {
            let k2 = match (k, phai) {
                (D(v), true) => D(v.doi_ben()),
                _ => *k,
            };
            g(bo, &m.replace('@', t), k2);
        }
    }
}

/// Đánh giá một bộ: trả (lỗi bắt buộc, lỗi khác cần assert, lệch tuỳ chọn chỉ in).
fn danh_gia(bo: &Bo) -> (Vec<String>, Vec<String>, Vec<String>) {
    let ten: Vec<String> = bo.iter().map(|(t, _)| t.clone()).collect();
    let (map, la) = anh_xa_ten(&ten);
    let (mut bat, mut khac, mut tuy) = (vec![], vec![], vec![]);
    let la_set: BTreeSet<&String> = la.iter().collect();
    for (i, (t, k)) in bo.iter().enumerate() {
        match k {
            D(v) => {
                let thuc = map.get(v).map(|&j| ten[j].as_str());
                if map.get(v) != Some(&i) {
                    let s = format!("{v:?}: mong `{t}`, được {thuc:?}");
                    if v.bat_buoc() { bat.push(s) } else { tuy.push(s) }
                }
            }
            L if !la_set.contains(t) => {
                let v = map.iter().find(|(_, &j)| j == i).map(|(v, _)| *v);
                khac.push(format!("`{t}` phải không nhận ra, lại thành {v:?}"));
            }
            _ => {}
        }
    }
    for v in TenVrm::BAT_BUOC {
        if !map.contains_key(&v) {
            bat.push(format!("thiếu xương bắt buộc {v:?}"));
        }
    }
    let chi_so: BTreeSet<usize> = map.values().copied().collect();
    if chi_so.len() != map.len() {
        khac.push("hai TenVrm trỏ cùng chỉ số".into());
    }
    let mong_la: Vec<String> = ten.iter().enumerate().filter(|(i, _)| !chi_so.contains(i)).map(|(_, s)| s.clone()).collect();
    if la != mong_la {
        khac.push(format!("danh sách không nhận ra không phải phần bù theo thứ tự gốc: {la:?}"));
    }
    (bat, khac, tuy)
}

fn kiem_bo(ten_bo: &str, bo: &Bo) {
    let (bat, khac, tuy) = danh_gia(bo);
    eprintln!("[{ten_bo}] {} tên; lỗi bắt buộc {}, lỗi khác {}, lệch tuỳ chọn {}: {tuy:?}", bo.len(), bat.len(), khac.len(), tuy.len());
    assert!(bat.is_empty(), "[{ten_bo}] xương BẮT BUỘC sai: {bat:#?}");
    assert!(khac.is_empty(), "[{ten_bo}] lỗi khác: {khac:#?}");
}

fn in_bo(ten_bo: &str, bo: &Bo) {
    let (bat, khac, tuy) = danh_gia(bo);
    eprintln!("[THAM KHẢO {ten_bo}] bắt buộc sai {bat:?}; khác {khac:?}; tuỳ chọn {tuy:?}");
}

fn mixamo(tien: &str, mat: bool) -> Bo {
    let p = |s: &str| format!("{tien}{s}");
    let mut b = Bo::new();
    for (t, k) in [("Hips", D(Hips)), ("Spine", D(Spine)), ("Spine1", D(Chest)), ("Spine2", D(UpperChest)),
        ("Neck", D(Neck)), ("Head", D(Head)), ("HeadTop_End", L)] {
        g(&mut b, &p(t), k);
    }
    if mat {
        g(&mut b, &p("LeftEye"), D(LeftEye));
        g(&mut b, &p("RightEye"), D(RightEye));
    }
    let mut tay: Vec<(String, K)> = vec![("@Shoulder".into(), D(LeftShoulder)), ("@Arm".into(), D(LeftUpperArm)),
        ("@ForeArm".into(), D(LeftLowerArm)), ("@Hand".into(), D(LeftHand))];
    for (f, n) in ["Thumb", "Index", "Middle", "Ring", "Pinky"].iter().enumerate() {
        for j in 0..4 {
            tay.push((format!("@Hand{n}{}", j + 1), if j < 3 { D(NGON_T[f][j]) } else { L }));
        }
    }
    let tay: Vec<(String, K)> = tay.into_iter().map(|(s, k)| (p(&s), k)).collect();
    let tay_ref: Vec<(&str, K)> = tay.iter().map(|(s, k)| (s.as_str(), *k)).collect();
    ben(&mut b, &tay_ref, "Left", "Right");
    let chan: Vec<(String, K)> = [("@UpLeg", D(LeftUpperLeg)), ("@Leg", D(LeftLowerLeg)), ("@Foot", D(LeftFoot)),
        ("@ToeBase", D(LeftToes)), ("@Toe_End", L)].iter().map(|(s, k)| (p(s), *k)).collect();
    let chan_ref: Vec<(&str, K)> = chan.iter().map(|(s, k)| (s.as_str(), *k)).collect();
    ben(&mut b, &chan_ref, "Left", "Right");
    b
}

fn cmu_cgspeed() -> Bo {
    let mut b = Bo::new();
    g(&mut b, "Hips", D(Hips));
    for t in ["L", "R"] {
        g(&mut b, &format!("{t}HipJoint"), L);
        let ben_d = if t == "L" { "Left" } else { "Right" };
        for (m, v) in [("UpLeg", LeftUpperLeg), ("Leg", LeftLowerLeg), ("Foot", LeftFoot), ("ToeBase", LeftToes)] {
            g(&mut b, &format!("{ben_d}{m}"), D(if t == "L" { v } else { v.doi_ben() }));
        }
    }
    for (t, k) in [("LowerBack", D(Spine)), ("Spine", D(Chest)), ("Spine1", D(UpperChest)), ("Neck", D(Neck)),
        ("Neck1", L), ("Head", D(Head))] {
        g(&mut b, t, k);
    }
    ben(&mut b, &[("@Shoulder", D(LeftShoulder)), ("@Arm", D(LeftUpperArm)), ("@ForeArm", D(LeftLowerArm)),
        ("@Hand", D(LeftHand)), ("@FingerBase", B), ("@HandIndex1", B)], "Left", "Right");
    g(&mut b, "LThumb", B);
    g(&mut b, "RThumb", B);
    b
}

fn rigify() -> Bo {
    let mut b = Bo::new();
    for (t, k) in [("root", L), ("DEF-spine", D(Hips)), ("DEF-spine.001", D(Spine)), ("DEF-spine.002", D(Chest)),
        ("DEF-spine.003", D(UpperChest)), ("DEF-spine.004", D(Neck)), ("DEF-spine.005", L), ("DEF-spine.006", D(Head)),
        ("ORG-spine", L), ("MCH-spine.001", L)] {
        g(&mut b, t, k);
    }
    ben(&mut b, &[("DEF-pelvis@", L), ("DEF-thigh@", D(LeftUpperLeg)), ("DEF-thigh@.001", L),
        ("DEF-shin@", D(LeftLowerLeg)), ("DEF-shin@.001", L), ("DEF-foot@", D(LeftFoot)), ("DEF-toe@", D(LeftToes)),
        ("MCH-thigh_parent@", L), ("DEF-breast@", L)], ".L", ".R");
    let mut tay: Vec<(String, K)> = [("DEF-shoulder@", D(LeftShoulder)), ("DEF-upper_arm@", D(LeftUpperArm)),
        ("DEF-upper_arm@.001", L), ("DEF-forearm@", D(LeftLowerArm)), ("DEF-forearm@.001", L),
        ("DEF-hand@", D(LeftHand)), ("ORG-hand@", L)].iter().map(|(s, k)| (s.to_string(), *k)).collect();
    for (f, n) in ["thumb", "f_index", "f_middle", "f_ring", "f_pinky"].iter().enumerate() {
        if f > 0 {
            tay.push((format!("DEF-palm.0{f}@"), L));
        }
        for j in 0..3 {
            tay.push((format!("DEF-{n}.0{}@", j + 1), D(NGON_T[f][j])));
        }
    }
    let tay_ref: Vec<(&str, K)> = tay.iter().map(|(s, k)| (s.as_str(), *k)).collect();
    ben(&mut b, &tay_ref, ".L", ".R");
    for t in ["DEF-nose", "DEF-nose.001", "DEF-chin", "DEF-tongue", "DEF-tongue.001", "ORG-face"] {
        g(&mut b, t, L);
    }
    g(&mut b, "DEF-jaw", D(Jaw));
    ben(&mut b, &[("DEF-forehead@", L), ("DEF-temple@", L), ("DEF-brow.B@", L), ("DEF-lid.T@", L),
        ("DEF-lid.B@.001", L), ("DEF-ear@", L), ("DEF-cheek.T@", L), ("DEF-lip.T@", L), ("DEF-lip.B@", L),
        ("DEF-jaw@", L), ("ORG-eye@", L), ("MCH-eye@", L)], ".L", ".R");
    b
}

fn vroid() -> Bo {
    let mut b = Bo::new();
    for (t, k) in [("Root", L), ("J_Bip_C_Hips", D(Hips)), ("J_Bip_C_Spine", D(Spine)), ("J_Bip_C_Chest", D(Chest)),
        ("J_Bip_C_UpperChest", D(UpperChest)), ("J_Sec_L_Bust1", L), ("J_Sec_L_Bust2", L), ("J_Sec_R_Bust1", L),
        ("J_Sec_R_Bust2", L), ("J_Bip_C_Neck", D(Neck)), ("J_Bip_C_Head", D(Head)), ("J_Adj_L_FaceEye", D(LeftEye)),
        ("J_Adj_R_FaceEye", D(RightEye)), ("J_Sec_Hair1_01", L), ("J_Sec_Hair2_01", L), ("J_Sec_Hair1_02", L),
        ("J_Sec_Hair3_01", L), ("J_Sec_Hair3_02", L)] {
        g(&mut b, t, k);
    }
    let mut tay: Vec<(String, K)> = [("J_Bip_@_Shoulder", D(LeftShoulder)), ("J_Bip_@_UpperArm", D(LeftUpperArm)),
        ("J_Sec_@_TopsUpperArmInside_01", L), ("J_Bip_@_LowerArm", D(LeftLowerArm)), ("J_Bip_@_Hand", D(LeftHand))]
        .iter().map(|(s, k)| (s.to_string(), *k)).collect();
    // VRoid xuất ngón theo thứ tự Index, Little, Middle, Ring, Thumb.
    for f in [1usize, 4, 2, 3, 0] {
        let n = ["Thumb", "Index", "Middle", "Ring", "Little"][f];
        for j in 0..3 {
            tay.push((format!("J_Bip_@_{n}{}", j + 1), D(NGON_T[f][j])));
        }
    }
    let tay_ref: Vec<(&str, K)> = tay.iter().map(|(s, k)| (s.as_str(), *k)).collect();
    ben(&mut b, &tay_ref, "L", "R");
    ben(&mut b, &[("J_Bip_@_UpperLeg", D(LeftUpperLeg)), ("J_Bip_@_LowerLeg", D(LeftLowerLeg)),
        ("J_Bip_@_Foot", D(LeftFoot)), ("J_Bip_@_ToeBase", D(LeftToes)), ("J_Sec_@_SkirtBack0_01", L)], "L", "R");
    b
}

#[test]
fn bon_bo_mau_chuan() {
    kiem_bo("Mixamo mixamorig:", &mixamo("mixamorig:", false));
    kiem_bo("Mixamo không tiền tố + mắt", &mixamo("", true));
    kiem_bo("CMU cgspeed/MotionBuilder", &cmu_cgspeed());
    kiem_bo("Rigify DEF-", &rigify());
    kiem_bo("VRoid", &vroid());
}

#[test]
fn dao_thu_tu_va_hoa_thuong() {
    for (ten, bo) in [("Mixamo", mixamo("mixamorig:", false)), ("CMU", cmu_cgspeed()), ("Rigify", rigify()), ("VRoid", vroid())] {
        let mut dao = bo.clone();
        dao.reverse();
        kiem_bo(&format!("{ten} đảo ngược"), &dao);
        // Phải trước trái + hoa/thường lẫn lộn (xen kẽ HOA / thường theo chỉ số).
        let mut ph: Bo = bo.iter().filter(|(t, _)| t.contains('R')).cloned().collect();
        ph.extend(bo.iter().filter(|(t, _)| !t.contains('R')).cloned());
        let lan: Bo = ph.into_iter().enumerate()
            .map(|(i, (t, k))| (if i % 2 == 0 { t.to_uppercase() } else { t.to_lowercase() }, k)).collect();
        kiem_bo(&format!("{ten} phải trước + HOA/thường"), &lan);
    }
}

#[test]
fn tham_khao_bo_phu() {
    // CMU ASF thô: `root` là hông.
    let mut asf = Bo::new();
    g(&mut asf, "root", D(Hips));
    for t in ["l", "r"] {
        let f = |v: TenVrm| if t == "l" { v } else { v.doi_ben() };
        for (m, k) in [("hipjoint", L), ("femur", D(f(LeftUpperLeg))), ("tibia", D(f(LeftLowerLeg))),
            ("foot", D(f(LeftFoot))), ("toes", D(f(LeftToes)))] {
            g(&mut asf, &format!("{t}{m}"), k);
        }
    }
    for (t, k) in [("lowerback", D(Spine)), ("upperback", D(Chest)), ("thorax", D(UpperChest)),
        ("lowerneck", D(Neck)), ("upperneck", L), ("head", D(Head))] {
        g(&mut asf, t, k);
    }
    ben(&mut asf, &[("@clavicle", D(LeftShoulder)), ("@humerus", D(LeftUpperArm)), ("@radius", D(LeftLowerArm)),
        ("@wrist", D(LeftHand)), ("@hand", B), ("@fingers", B), ("@thumb", B)], "l", "r");
    in_bo("CMU ASF thô (root)", &asf);
    // CMU bản DAZ-friendly.
    let mut daz = Bo::new();
    for (t, k) in [("hip", D(Hips)), ("abdomen", D(Spine)), ("chest", D(Chest)), ("neck", D(Neck)), ("head", D(Head))] {
        g(&mut daz, t, k);
    }
    ben(&mut daz, &[("@Collar", D(LeftShoulder)), ("@Shldr", D(LeftUpperArm)), ("@ForeArm", D(LeftLowerArm)),
        ("@Hand", D(LeftHand)), ("@Thigh", D(LeftUpperLeg)), ("@Shin", D(LeftLowerLeg)), ("@Foot", D(LeftFoot))], "l", "r");
    in_bo("CMU DAZ-friendly", &daz);
    // Rigify đủ xương điều khiển (BVH xuất cả rig).
    let mut du = Bo::new();
    for t in ["torso", "hips", "chest", "neck", "head", "shoulder.L", "upper_arm_fk.L", "hand_ik.L", "thigh_fk.L", "foot_ik.L"] {
        g(&mut du, t, B);
    }
    du.extend(rigify());
    in_bo("Rigify kèm xương điều khiển", &du);
    in_bo("Mixamo tiền tố mixamorig1_", &mixamo("mixamorig1_", false));
}
