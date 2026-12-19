//! 20 combo thử tự xuyên (MAT-6.3) — tách từ `bien_do`; tên pub được `bien_do` re-export.

use crate::kieu::NutArkit;

/// Một combo thử tự xuyên: tên, các (núm, giá trị), có phải do kế hoạch nêu (dòng MAT-6.3) hay bổ sung.
#[derive(Clone, Debug, PartialEq)]
pub struct Combo { pub ten: &'static str, pub nut: Vec<(NutArkit, f32)>, pub tu_ke_hoach: bool }

/// 20 combo: 6 đầu do dòng MAT-6.3 nêu, 14 sau bổ sung theo các núm hay đi cùng nhau (biểu cảm, khẩu hình).
#[rustfmt::skip]
pub fn combo_20_chi_tiet() -> Vec<Combo> {
    use NutArkit::*;
    let c = |ten, tu_ke_hoach, nut: &[(NutArkit, f32)]| Combo { ten, nut: nut.to_vec(), tu_ke_hoach };
    vec![
        c("há + ngậm môi", true, &[(JawOpen, 1.0), (MouthClose, 1.0)]),
        c("há + cười trái", true, &[(JawOpen, 1.0), (MouthSmileLeft, 1.0)]),
        c("há + cười phải", true, &[(JawOpen, 1.0), (MouthSmileRight, 1.0)]),
        c("há + chu tròn", true, &[(JawOpen, 1.0), (MouthFunnel, 1.0)]),
        c("nhắm + nhìn xuống trái", true, &[(EyeBlinkLeft, 1.0), (EyeLookDownLeft, 1.0)]),
        c("cười + nheo má trái", true, &[(MouthSmileLeft, 1.0), (CheekSquintLeft, 1.0)]),
        c("nhắm + nhìn xuống phải", false, &[(EyeBlinkRight, 1.0), (EyeLookDownRight, 1.0)]),
        c("cười + nheo má phải", false, &[(MouthSmileRight, 1.0), (CheekSquintRight, 1.0)]),
        c("há + chu môi", false, &[(JawOpen, 1.0), (MouthPucker, 1.0)]),
        c("há + thè lưỡi", false, &[(JawOpen, 1.0), (TongueOut, 1.0)]),
        c("cuộn cả hai môi", false, &[(MouthRollLower, 1.0), (MouthRollUpper, 1.0)]),
        c("ép môi + chu cằm", false, &[(MouthPressLeft, 1.0), (MouthPressRight, 1.0), (MouthShrugLower, 1.0)]),
        c("phồng má + chu môi", false, &[(CheekPuff, 1.0), (MouthPucker, 1.0)]),
        c("cười thật (khoé + nheo mắt)", false,
          &[(MouthSmileLeft, 1.0), (MouthSmileRight, 1.0), (EyeSquintLeft, 1.0), (EyeSquintRight, 1.0)]),
        c("nhắm + nheo", false, &[(EyeBlinkLeft, 1.0), (EyeBlinkRight, 1.0), (EyeSquintLeft, 1.0), (EyeSquintRight, 1.0)]),
        c("ngạc nhiên (mở mắt + nhướng mày)", false,
          &[(EyeWideLeft, 1.0), (EyeWideRight, 1.0), (BrowInnerUp, 1.0), (BrowOuterUpLeft, 1.0), (BrowOuterUpRight, 1.0)]),
        c("giận (cau mày + nhăn mũi)", false,
          &[(BrowDownLeft, 1.0), (BrowDownRight, 1.0), (NoseSneerLeft, 1.0), (NoseSneerRight, 1.0)]),
        c("buồn (mếu + chu cằm + mày trong)", false,
          &[(MouthFrownLeft, 1.0), (MouthFrownRight, 1.0), (MouthShrugLower, 1.0), (BrowInnerUp, 1.0)]),
        c("hàm + môi cùng sang trái", false, &[(JawLeft, 1.0), (MouthLeft, 1.0)]),
        c("nhe răng (môi trên lên + môi dưới xuống)", false,
          &[(MouthUpperUpLeft, 1.0), (MouthUpperUpRight, 1.0), (MouthLowerDownLeft, 1.0), (MouthLowerDownRight, 1.0)]),
    ]
}

/// Combo 20 dạng gọn: mỗi combo là danh sách (núm, giá trị).
pub fn combo_20() -> Vec<Vec<(NutArkit, f32)>> {
    combo_20_chi_tiet().into_iter().map(|c| c.nut).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn combo_dung_20_khong_trung() {
        let c = combo_20_chi_tiet();
        assert_eq!(c.len(), 20);
        assert_eq!(c.iter().filter(|c| c.tu_ke_hoach).count(), 6);
        let mut thay = HashSet::new();
        for k in &c {
            assert!(k.nut.len() >= 2, "{}", k.ten);
            assert!(k.nut.iter().all(|(_, w)| (0.0..=1.0).contains(w)), "{}", k.ten);
            let mut khoa: Vec<(u8, u32)> = k.nut.iter().map(|(n, w)| (*n as u8, w.to_bits())).collect();
            khoa.sort();
            let so_nut = khoa.len();
            khoa.dedup_by_key(|x| x.0);
            assert_eq!(khoa.len(), so_nut, "núm lặp trong {}", k.ten);
            assert!(thay.insert(khoa), "combo trùng: {}", k.ten);
        }
        assert_eq!(combo_20().len(), 20);
    }
}
