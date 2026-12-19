//! Bảng ARKit → 18 preset biểu cảm VRM 1.0 (MAT-7.4).
//! Quy ước: "Left" = trái NHÂN VẬT (ARKit và VRM 1.0 cùng nghĩa). lookLeft = nhân vật nhìn sang trái của mình:
//! mắt trái liếc ra (eyeLookOutLeft), mắt phải liếc vào (eyeLookInRight). Mọi preset hai bên đều đối xứng L/R.

use crate::kieu::NutArkit;

/// 18 tên preset VRM 1.0, đúng chính tả đặc tả (`expressions.preset`).
pub const TEN_PRESET: [&str; 18] = [
    "aa", "ih", "ou", "ee", "oh", "blink", "blinkLeft", "blinkRight", "happy", "angry", "sad", "relaxed",
    "surprised", "lookUp", "lookDown", "lookLeft", "lookRight", "neutral",
];

/// Thêm cả hai bên (Left, Right) với cùng trọng số.
fn hai_ben(v: &mut Vec<(NutArkit, f32)>, l: NutArkit, r: NutArkit, w: f32) {
    v.push((l, w));
    v.push((r, w));
}

/// Các núm ARKit (và trọng số ∈ (0, 1]) tạo nên preset `ten`; tên lạ → rỗng. "neutral" luôn rỗng.
pub fn nut_cua(ten: &str) -> Vec<(NutArkit, f32)> {
    use NutArkit::*;
    let mut v = Vec::new();
    match ten {
        // Năm nguyên âm: hàm mở + hình môi.
        "aa" => {
            v.push((JawOpen, 0.7));
            hai_ben(&mut v, MouthLowerDownLeft, MouthLowerDownRight, 0.3);
        }
        "ih" => {
            v.push((JawOpen, 0.2));
            hai_ben(&mut v, MouthStretchLeft, MouthStretchRight, 0.4);
            hai_ben(&mut v, MouthSmileLeft, MouthSmileRight, 0.2);
        }
        "ou" => v.extend([(JawOpen, 0.2), (MouthPucker, 0.9), (MouthFunnel, 0.2)]),
        "ee" => {
            v.push((JawOpen, 0.15));
            hai_ben(&mut v, MouthStretchLeft, MouthStretchRight, 0.5);
            hai_ben(&mut v, MouthSmileLeft, MouthSmileRight, 0.4);
        }
        "oh" => v.extend([(JawOpen, 0.4), (MouthFunnel, 0.7), (MouthPucker, 0.2)]),
        // Chớp.
        "blink" => hai_ben(&mut v, EyeBlinkLeft, EyeBlinkRight, 1.0),
        "blinkLeft" => v.push((EyeBlinkLeft, 1.0)),
        "blinkRight" => v.push((EyeBlinkRight, 1.0)),
        // Cảm xúc.
        "happy" => {
            hai_ben(&mut v, MouthSmileLeft, MouthSmileRight, 1.0);
            hai_ben(&mut v, CheekSquintLeft, CheekSquintRight, 0.6);
            hai_ben(&mut v, EyeSquintLeft, EyeSquintRight, 0.4);
        }
        "angry" => {
            hai_ben(&mut v, BrowDownLeft, BrowDownRight, 1.0);
            hai_ben(&mut v, NoseSneerLeft, NoseSneerRight, 0.4);
            hai_ben(&mut v, MouthFrownLeft, MouthFrownRight, 0.4);
            hai_ben(&mut v, EyeSquintLeft, EyeSquintRight, 0.3);
        }
        "sad" => {
            v.push((BrowInnerUp, 1.0));
            hai_ben(&mut v, MouthFrownLeft, MouthFrownRight, 0.8);
            v.push((MouthShrugLower, 0.3));
        }
        "relaxed" => {
            hai_ben(&mut v, MouthSmileLeft, MouthSmileRight, 0.4);
            hai_ben(&mut v, EyeBlinkLeft, EyeBlinkRight, 0.3);
            hai_ben(&mut v, EyeSquintLeft, EyeSquintRight, 0.3);
        }
        "surprised" => {
            hai_ben(&mut v, EyeWideLeft, EyeWideRight, 1.0);
            v.push((BrowInnerUp, 0.8));
            hai_ben(&mut v, BrowOuterUpLeft, BrowOuterUpRight, 0.6);
            v.push((JawOpen, 0.4));
        }
        // Nhìn: hai mắt cùng hướng.
        "lookUp" => hai_ben(&mut v, EyeLookUpLeft, EyeLookUpRight, 1.0),
        "lookDown" => hai_ben(&mut v, EyeLookDownLeft, EyeLookDownRight, 1.0),
        "lookLeft" => v.extend([(EyeLookOutLeft, 1.0), (EyeLookInRight, 1.0)]),
        "lookRight" => v.extend([(EyeLookInLeft, 1.0), (EyeLookOutRight, 1.0)]),
        _ => {}
    }
    v
}

/// Cả bảng: (tên preset, núm), theo thứ tự `TEN_PRESET`.
pub fn bang_preset() -> Vec<(&'static str, Vec<(NutArkit, f32)>)> {
    TEN_PRESET.iter().map(|t| (*t, nut_cua(t))).collect()
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn du_18_preset() {
        let b = bang_preset();
        assert_eq!(b.len(), 18);
        for (t, n) in &b {
            assert_eq!(n.is_empty(), *t == "neutral", "{t}");
            assert!(n.iter().all(|(_, w)| *w > 0.0 && *w <= 1.0));
        }
        assert!(nut_cua("Blink").is_empty());
    }
}
