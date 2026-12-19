//! 52 núm ARKit: enum đúng thứ tự chuẩn + tên chuẩn (phần interface, `kieu.rs` xuất lại).

/// 52 núm ARKit, đúng thứ tự `ARFaceAnchor.BlendShapeLocation` (= `bo_xuong/_arkit_bang.TEN`).
#[rustfmt::skip]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NutArkit {
    EyeBlinkLeft = 0, EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft, EyeSquintLeft, EyeWideLeft,
    EyeBlinkRight, EyeLookDownRight, EyeLookInRight, EyeLookOutRight, EyeLookUpRight, EyeSquintRight, EyeWideRight,
    JawForward, JawLeft, JawRight, JawOpen,
    MouthClose, MouthFunnel, MouthPucker, MouthLeft, MouthRight,
    MouthSmileLeft, MouthSmileRight, MouthFrownLeft, MouthFrownRight,
    MouthDimpleLeft, MouthDimpleRight, MouthStretchLeft, MouthStretchRight,
    MouthRollLower, MouthRollUpper, MouthShrugLower, MouthShrugUpper,
    MouthPressLeft, MouthPressRight, MouthLowerDownLeft, MouthLowerDownRight,
    MouthUpperUpLeft, MouthUpperUpRight,
    BrowDownLeft, BrowDownRight, BrowInnerUp, BrowOuterUpLeft, BrowOuterUpRight,
    CheekPuff, CheekSquintLeft, CheekSquintRight,
    NoseSneerLeft, NoseSneerRight,
    TongueOut = 51,
}

/// Số núm ARKit.
pub const SO_NUT: usize = 52;

/// Tên chuẩn ARKit theo chỉ số núm.
#[rustfmt::skip]
pub const TEN_ARKIT: [&str; SO_NUT] = [
    "eyeBlinkLeft", "eyeLookDownLeft", "eyeLookInLeft", "eyeLookOutLeft", "eyeLookUpLeft", "eyeSquintLeft",
    "eyeWideLeft",
    "eyeBlinkRight", "eyeLookDownRight", "eyeLookInRight", "eyeLookOutRight", "eyeLookUpRight", "eyeSquintRight",
    "eyeWideRight",
    "jawForward", "jawLeft", "jawRight", "jawOpen",
    "mouthClose", "mouthFunnel", "mouthPucker", "mouthLeft", "mouthRight",
    "mouthSmileLeft", "mouthSmileRight", "mouthFrownLeft", "mouthFrownRight",
    "mouthDimpleLeft", "mouthDimpleRight", "mouthStretchLeft", "mouthStretchRight",
    "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper",
    "mouthPressLeft", "mouthPressRight", "mouthLowerDownLeft", "mouthLowerDownRight",
    "mouthUpperUpLeft", "mouthUpperUpRight",
    "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight",
    "cheekPuff", "cheekSquintLeft", "cheekSquintRight",
    "noseSneerLeft", "noseSneerRight",
    "tongueOut",
];

/// Cả 52 núm theo chỉ số (bảng hằng thay cho `transmute`; test `chi_so_lien_tuc` kiểm `TAT_CA[i] as usize == i`).
#[rustfmt::skip]
const TAT_CA: [NutArkit; SO_NUT] = {
    use NutArkit::*;
    [
        EyeBlinkLeft, EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft, EyeSquintLeft, EyeWideLeft,
        EyeBlinkRight, EyeLookDownRight, EyeLookInRight, EyeLookOutRight, EyeLookUpRight, EyeSquintRight, EyeWideRight,
        JawForward, JawLeft, JawRight, JawOpen,
        MouthClose, MouthFunnel, MouthPucker, MouthLeft, MouthRight,
        MouthSmileLeft, MouthSmileRight, MouthFrownLeft, MouthFrownRight,
        MouthDimpleLeft, MouthDimpleRight, MouthStretchLeft, MouthStretchRight,
        MouthRollLower, MouthRollUpper, MouthShrugLower, MouthShrugUpper,
        MouthPressLeft, MouthPressRight, MouthLowerDownLeft, MouthLowerDownRight,
        MouthUpperUpLeft, MouthUpperUpRight,
        BrowDownLeft, BrowDownRight, BrowInnerUp, BrowOuterUpLeft, BrowOuterUpRight,
        CheekPuff, CheekSquintLeft, CheekSquintRight,
        NoseSneerLeft, NoseSneerRight,
        TongueOut,
    ]
};

impl NutArkit {
    /// Chỉ số 0..52.
    pub fn chi_so(self) -> usize {
        self as usize
    }
    /// Núm theo chỉ số; ngoài 0..52 → None.
    pub fn tu_chi_so(i: usize) -> Option<NutArkit> {
        TAT_CA.get(i).copied()
    }
    /// Tên đúng chính tả ARKit.
    pub fn ten(self) -> &'static str {
        TEN_ARKIT[self as usize]
    }
    /// Tra ngược từ tên ARKit (phân biệt hoa thường).
    pub fn tu_ten(s: &str) -> Option<NutArkit> {
        TEN_ARKIT.iter().position(|t| *t == s).and_then(NutArkit::tu_chi_so)
    }
    /// Cả 52 núm theo thứ tự.
    pub fn tat_ca() -> impl Iterator<Item = NutArkit> {
        (0..SO_NUT).filter_map(NutArkit::tu_chi_so)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Chép nguyên văn từ `bo_xuong/_arkit_bang.TEN`.
    const TEN_PYTHON: [&str; 52] = [
        "eyeBlinkLeft", "eyeLookDownLeft", "eyeLookInLeft", "eyeLookOutLeft", "eyeLookUpLeft", "eyeSquintLeft",
        "eyeWideLeft", "eyeBlinkRight", "eyeLookDownRight", "eyeLookInRight", "eyeLookOutRight", "eyeLookUpRight",
        "eyeSquintRight", "eyeWideRight", "jawForward", "jawLeft", "jawRight", "jawOpen", "mouthClose",
        "mouthFunnel", "mouthPucker", "mouthLeft", "mouthRight", "mouthSmileLeft", "mouthSmileRight",
        "mouthFrownLeft", "mouthFrownRight", "mouthDimpleLeft", "mouthDimpleRight", "mouthStretchLeft",
        "mouthStretchRight", "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper",
        "mouthPressLeft", "mouthPressRight", "mouthLowerDownLeft", "mouthLowerDownRight", "mouthUpperUpLeft",
        "mouthUpperUpRight", "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight",
        "cheekPuff", "cheekSquintLeft", "cheekSquintRight", "noseSneerLeft", "noseSneerRight", "tongueOut",
    ];

    #[test]
    fn ten_dung_thu_tu_arkit() {
        assert_eq!(NutArkit::tat_ca().count(), 52);
        for (i, n) in NutArkit::tat_ca().enumerate() {
            assert_eq!(n.chi_so(), i);
            assert_eq!(n.ten().as_bytes(), TEN_PYTHON[i].as_bytes(), "núm {i}");
            assert_eq!(NutArkit::tu_ten(TEN_PYTHON[i]), Some(n));
        }
        assert_eq!(NutArkit::tu_ten("EyeBlinkLeft"), None);
    }

    #[test]
    fn chi_so_lien_tuc() {
        assert_eq!(NutArkit::TongueOut as usize, 51);
        assert!(TAT_CA.iter().enumerate().all(|(i, n)| *n as usize == i));
        assert_eq!(NutArkit::JawOpen.ten(), "jawOpen");
        assert_eq!(NutArkit::tu_chi_so(52), None);
        assert_eq!(NutArkit::tu_chi_so(46), Some(NutArkit::CheekPuff));
    }
}
