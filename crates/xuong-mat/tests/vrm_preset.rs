//! MAT-7.4: bảng ARKit → 18 preset VRM 1.0.

use std::collections::{HashMap, HashSet};

use xuong_mat::bang_arkit::doi_ben;
use xuong_mat::kieu::NutArkit::{self, *};
use xuong_mat::vrm_preset::{bang_preset, nut_cua, TEN_PRESET};

/// 18 tên preset theo đặc tả VRM 1.0 (VRMC_vrm-1.0, expressions.preset), chép độc lập để đối chiếu.
const DAC_TA: [&str; 18] = [
    "happy", "angry", "sad", "relaxed", "surprised", "aa", "ih", "ou", "ee", "oh", "blink", "blinkLeft",
    "blinkRight", "lookUp", "lookDown", "lookLeft", "lookRight", "neutral",
];

fn tap(v: &[(NutArkit, f32)]) -> HashSet<NutArkit> {
    v.iter().map(|(n, _)| *n).collect()
}

#[test]
fn du_18_ten_dung_chinh_ta_khong_trung() {
    let co: HashSet<&str> = TEN_PRESET.iter().copied().collect();
    assert_eq!(co.len(), 18, "tên trùng");
    assert_eq!(co, DAC_TA.iter().copied().collect::<HashSet<_>>());
    let b = bang_preset();
    assert_eq!(b.len(), 18);
    assert!(b.iter().zip(TEN_PRESET).all(|((t, _), u)| *t == u));
}

#[test]
fn moi_preset_co_num_trong_so_hop_le() {
    for (t, n) in bang_preset() {
        if t == "neutral" {
            assert!(n.is_empty(), "neutral phải rỗng");
            continue;
        }
        assert!(!n.is_empty(), "{t} không có núm");
        assert!(n.iter().all(|(_, w)| (0.0..=1.0).contains(w) && *w > 0.0), "{t}: trọng số ngoài (0, 1]");
        assert_eq!(tap(&n).len(), n.len(), "{t}: núm lặp");
    }
    assert!(nut_cua("khong_co").is_empty());
}

#[test]
fn chop_mot_ben_dung_ben() {
    let l = nut_cua("blinkLeft");
    assert!(l.iter().all(|(n, _)| n.ten().ends_with("Left")), "blinkLeft dùng núm không phải bên trái: {l:?}");
    assert!(tap(&l).contains(&EyeBlinkLeft));
    let r = nut_cua("blinkRight");
    assert!(r.iter().all(|(n, _)| n.ten().ends_with("Right")), "{r:?}");
    assert!(tap(&r).contains(&EyeBlinkRight));
    assert_eq!(tap(&nut_cua("blink")), HashSet::from([EyeBlinkLeft, EyeBlinkRight]));
}

#[test]
fn nhin_dung_cap_out_in() {
    assert_eq!(tap(&nut_cua("lookLeft")), HashSet::from([EyeLookOutLeft, EyeLookInRight]));
    assert_eq!(tap(&nut_cua("lookRight")), HashSet::from([EyeLookInLeft, EyeLookOutRight]));
    assert_eq!(tap(&nut_cua("lookUp")), HashSet::from([EyeLookUpLeft, EyeLookUpRight]));
    assert_eq!(tap(&nut_cua("lookDown")), HashSet::from([EyeLookDownLeft, EyeLookDownRight]));
}

#[test]
fn preset_hai_ben_doi_xung() {
    let mot_ben = ["blinkLeft", "blinkRight", "lookLeft", "lookRight"];
    for (t, n) in bang_preset() {
        if mot_ben.contains(&t) {
            continue;
        }
        let m: HashMap<NutArkit, f32> = n.iter().copied().collect();
        for (k, w) in &m {
            assert_eq!(m.get(&doi_ben(*k)), Some(w), "{t}: {k:?} không có bên kia cùng trọng số");
        }
    }
    // lookLeft và lookRight là ảnh gương của nhau.
    let gl: HashSet<NutArkit> = nut_cua("lookLeft").iter().map(|(n, _)| doi_ben(*n)).collect();
    assert_eq!(gl, tap(&nut_cua("lookRight")));
}
