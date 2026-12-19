//! Biểu cảm VRM 1.0 dựng từ các nút gạt tên ARKit (52 hình chuẩn) có trong lưới: 17 preset (trừ "neutral") + mỗi
//! ARKit có sẵn một custom cùng tên bind 1:1. Bind theo TÊN nên chỉ số đỉnh/target sau khi gộp áo/tóc không ảnh hưởng
//! (`bieu_cam::bieu_cam_json` đổi tên → index). Hàm thuần, không lỗi: bind tới hình không có thì bỏ; preset hết bind thì bỏ.

use crate::kieu::BieuCamVrm;
use std::collections::HashSet;
use xuong_kieu::kieu::Hinh;

/// 52 hình ARKit chuẩn.
pub const ARKIT_52: [&str; 52] = [
    "eyeBlinkLeft", "eyeBlinkRight", "eyeLookDownLeft", "eyeLookDownRight", "eyeLookInLeft", "eyeLookInRight",
    "eyeLookOutLeft", "eyeLookOutRight", "eyeLookUpLeft", "eyeLookUpRight", "eyeSquintLeft", "eyeSquintRight",
    "eyeWideLeft", "eyeWideRight", "jawForward", "jawLeft", "jawRight", "jawOpen", "mouthClose", "mouthFunnel",
    "mouthPucker", "mouthLeft", "mouthRight", "mouthSmileLeft", "mouthSmileRight", "mouthFrownLeft", "mouthFrownRight",
    "mouthDimpleLeft", "mouthDimpleRight", "mouthUpperUpLeft", "mouthUpperUpRight", "mouthLowerDownLeft",
    "mouthLowerDownRight", "mouthPressLeft", "mouthPressRight", "mouthStretchLeft", "mouthStretchRight",
    "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper", "browDownLeft", "browDownRight",
    "browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff", "cheekSquintLeft", "cheekSquintRight",
    "noseSneerLeft", "noseSneerRight", "tongueOut",
];

type Bind = &'static [(&'static str, f32)];

/// Bảng preset VRM 1.0 → bind ARKit. Tên kết thúc bằng `%` = cả Left và Right (cùng trọng số).
/// ĐỀ XUẤT, CHƯA CÓ ĐÁP ÁN: trọng số do miền Xuất chọn, chờ người dùng/đối chiếu với mô hình thật.
pub const PRESET_ARKIT: [(&str, Bind); 17] = [
    ("happy", &[("mouthSmile%", 1.0), ("cheekSquint%", 0.5), ("eyeSquint%", 0.3)]),
    ("angry", &[("browDown%", 1.0), ("mouthFrown%", 0.5), ("noseSneer%", 0.3)]),
    ("sad", &[("browInnerUp", 1.0), ("mouthFrown%", 0.7)]),
    ("relaxed", &[("mouthSmile%", 0.4), ("eyeSquint%", 0.3)]),
    ("surprised", &[("browInnerUp", 1.0), ("browOuterUp%", 1.0), ("eyeWide%", 1.0), ("jawOpen", 0.4)]),
    ("aa", &[("jawOpen", 1.0)]),
    ("ih", &[("jawOpen", 0.2), ("mouthSmile%", 0.5), ("mouthStretch%", 0.5)]),
    ("ou", &[("mouthPucker", 1.0), ("jawOpen", 0.2), ("mouthFunnel", 0.5)]),
    ("ee", &[("jawOpen", 0.1), ("mouthSmile%", 0.6), ("mouthStretch%", 0.5)]),
    ("oh", &[("jawOpen", 0.5), ("mouthPucker", 0.5), ("mouthFunnel", 0.5)]),
    ("blink", &[("eyeBlink%", 1.0)]),
    ("blinkLeft", &[("eyeBlinkLeft", 1.0)]),
    ("blinkRight", &[("eyeBlinkRight", 1.0)]),
    ("lookUp", &[("eyeLookUp%", 1.0)]),
    ("lookDown", &[("eyeLookDown%", 1.0)]),
    ("lookLeft", &[("eyeLookOutLeft", 1.0), ("eyeLookInRight", 1.0)]),
    ("lookRight", &[("eyeLookInLeft", 1.0), ("eyeLookOutRight", 1.0)]),
];

/// Mở `%` thành hai tên Left/Right.
fn mo_rong(ten: &str) -> Vec<String> {
    match ten.strip_suffix('%') {
        Some(g) => vec![format!("{g}Left"), format!("{g}Right")],
        None => vec![ten.to_string()],
    }
}

/// Biểu cảm VRM 1.0 từ các nút gạt ARKit có trong `hinh` (preset theo `PRESET_ARKIT`, custom 1:1 cho mỗi ARKit có sẵn).
/// Mọi `override*` = "none", `isBinary` = false. Tên trùng trong `hinh` chỉ tính một lần.
pub fn tu_arkit(hinh: &[Hinh]) -> Vec<BieuCamVrm> {
    let co: HashSet<&str> = hinh.iter().map(|h| h.ten.as_str()).collect();
    let mut ra = Vec::with_capacity(PRESET_ARKIT.len() + hinh.len().min(ARKIT_52.len()));
    for (ten, bind) in PRESET_ARKIT {
        let b: Vec<(String, f32)> = bind
            .iter()
            .flat_map(|&(t, w)| mo_rong(t).into_iter().map(move |t| (t, w)))
            .filter(|(t, _)| co.contains(t.as_str()))
            .collect();
        if !b.is_empty() {
            ra.push(BieuCamVrm { ten: ten.into(), preset: true, hinh: b, ..Default::default() });
        }
    }
    let mut thay = HashSet::new();
    for h in hinh {
        if ARKIT_52.contains(&h.ten.as_str()) && thay.insert(h.ten.as_str()) {
            ra.push(BieuCamVrm { ten: h.ten.clone(), preset: false, hinh: vec![(h.ten.clone(), 1.0)], ..Default::default() });
        }
    }
    ra
}
