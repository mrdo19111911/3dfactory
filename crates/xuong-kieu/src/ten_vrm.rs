//! Bảng 55 xương humanoid của VRM 1.0, ĐÚNG THỨ TỰ `TEN_VRM` của `bo_xuong/ten_vrm.py`:
//! 9 xương thân/đầu, rồi 23 xương bên trái, rồi 23 xương bên phải (cùng thứ tự). "Left" = trái NHÂN VẬT = +x.

macro_rules! bang_vrm {
    ($($bien:ident = $ten:literal),* $(,)?) => {
        /// Một xương humanoid VRM 1.0. `as usize` = vị trí trong bảng (0..55).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum TenVrm { $($bien),* }
        /// Tên chuỗi VRM theo thứ tự bảng.
        const TEN: [&str; 55] = [$($ten),*];
        impl TenVrm {
            /// Cả 55 xương theo thứ tự bảng.
            pub const TAT_CA: [TenVrm; 55] = [$(TenVrm::$bien),*];
        }
    };
}

bang_vrm! {
    Hips = "hips", Spine = "spine", Chest = "chest", UpperChest = "upperChest", Neck = "neck",
    Head = "head", LeftEye = "leftEye", RightEye = "rightEye", Jaw = "jaw",
    LeftShoulder = "leftShoulder", LeftUpperArm = "leftUpperArm", LeftLowerArm = "leftLowerArm",
    LeftHand = "leftHand", LeftUpperLeg = "leftUpperLeg", LeftLowerLeg = "leftLowerLeg",
    LeftFoot = "leftFoot", LeftToes = "leftToes", LeftThumbMetacarpal = "leftThumbMetacarpal",
    LeftThumbProximal = "leftThumbProximal", LeftThumbDistal = "leftThumbDistal",
    LeftIndexProximal = "leftIndexProximal", LeftIndexIntermediate = "leftIndexIntermediate",
    LeftIndexDistal = "leftIndexDistal", LeftMiddleProximal = "leftMiddleProximal",
    LeftMiddleIntermediate = "leftMiddleIntermediate", LeftMiddleDistal = "leftMiddleDistal",
    LeftRingProximal = "leftRingProximal", LeftRingIntermediate = "leftRingIntermediate",
    LeftRingDistal = "leftRingDistal", LeftLittleProximal = "leftLittleProximal",
    LeftLittleIntermediate = "leftLittleIntermediate", LeftLittleDistal = "leftLittleDistal",
    RightShoulder = "rightShoulder", RightUpperArm = "rightUpperArm", RightLowerArm = "rightLowerArm",
    RightHand = "rightHand", RightUpperLeg = "rightUpperLeg", RightLowerLeg = "rightLowerLeg",
    RightFoot = "rightFoot", RightToes = "rightToes", RightThumbMetacarpal = "rightThumbMetacarpal",
    RightThumbProximal = "rightThumbProximal", RightThumbDistal = "rightThumbDistal",
    RightIndexProximal = "rightIndexProximal", RightIndexIntermediate = "rightIndexIntermediate",
    RightIndexDistal = "rightIndexDistal", RightMiddleProximal = "rightMiddleProximal",
    RightMiddleIntermediate = "rightMiddleIntermediate", RightMiddleDistal = "rightMiddleDistal",
    RightRingProximal = "rightRingProximal", RightRingIntermediate = "rightRingIntermediate",
    RightRingDistal = "rightRingDistal", RightLittleProximal = "rightLittleProximal",
    RightLittleIntermediate = "rightLittleIntermediate", RightLittleDistal = "rightLittleDistal",
}

/// Bên của nhân vật. Trái = +x (glTF/VRM 1.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ben {
    Trai,
    Phai,
}

/// Số xương thân/đầu đứng trước khối bên trái; mỗi bên có 23 xương.
const SO_THAN: usize = 9;
const SO_BEN: usize = 23;

impl TenVrm {
    /// 15 xương VRM bắt buộc (như `BAT_BUOC` của Python, cùng thứ tự).
    pub const BAT_BUOC: [TenVrm; 15] = {
        use TenVrm::*;
        [Hips, Spine, Head, LeftUpperArm, LeftLowerArm, LeftHand, LeftUpperLeg, LeftLowerLeg, LeftFoot,
         RightUpperArm, RightLowerArm, RightHand, RightUpperLeg, RightLowerLeg, RightFoot]
    };

    /// Vị trí trong bảng 55 (0..55).
    pub fn chi_so(self) -> usize {
        self as usize
    }

    /// Xương ở vị trí `i` của bảng; `i ≥ 55` → None.
    pub fn tu_chi_so(i: usize) -> Option<TenVrm> {
        TenVrm::TAT_CA.get(i).copied()
    }

    /// Tên chuỗi VRM ("hips", "leftUpperArm"…).
    pub fn ten(self) -> &'static str {
        TEN[self as usize]
    }

    /// Tra ngược từ chuỗi VRM (phân biệt hoa thường). Tên lạ → None.
    pub fn tu_ten(ten: &str) -> Option<TenVrm> {
        TEN.iter().position(|t| *t == ten).map(|i| TenVrm::TAT_CA[i])
    }

    /// Có thuộc 15 xương bắt buộc không.
    pub fn bat_buoc(self) -> bool {
        TenVrm::BAT_BUOC.contains(&self)
    }

    /// Bên của xương; xương giữa (thân, đầu, cổ, hàm) → None. Hai mắt thuộc hai bên.
    pub fn ben(self) -> Option<Ben> {
        match self {
            TenVrm::LeftEye => Some(Ben::Trai),
            TenVrm::RightEye => Some(Ben::Phai),
            _ => match self as usize {
                i if i < SO_THAN => None,
                i if i < SO_THAN + SO_BEN => Some(Ben::Trai),
                _ => Some(Ben::Phai),
            },
        }
    }

    /// Xương đối xứng bên kia (trái ↔ phải); xương giữa trả chính nó.
    pub fn doi_ben(self) -> TenVrm {
        let i = self as usize;
        match self {
            TenVrm::LeftEye => TenVrm::RightEye,
            TenVrm::RightEye => TenVrm::LeftEye,
            _ if i < SO_THAN => self,
            _ if i < SO_THAN + SO_BEN => TenVrm::TAT_CA[i + SO_BEN],
            _ => TenVrm::TAT_CA[i - SO_BEN],
        }
    }

    /// Cha theo cây VRM 1.0 (khi đủ mọi xương tuỳ chọn); `hips` → None. Khi thiếu xương tuỳ chọn, cha
    /// thật là tổ tiên gần nhất có mặt (lặp `cha_chuan` tới khi gặp xương có).
    pub fn cha_chuan(self) -> Option<TenVrm> {
        use TenVrm::*;
        let i = self as usize;
        if i < SO_THAN {
            return match self {
                Hips => None,
                Spine => Some(Hips),
                Chest => Some(Spine),
                UpperChest => Some(Chest),
                Neck => Some(UpperChest),
                _ => Some(if self == Head { Neck } else { Head }),
            };
        }
        // Khối một bên: 0 Shoulder,1 UpperArm,2 LowerArm,3 Hand,4 UpperLeg,5 LowerLeg,6 Foot,7 Toes,
        // 8–10 ngón cái, 11–22 bốn ngón × 3 đốt.
        let goc = if i < SO_THAN + SO_BEN { SO_THAN } else { SO_THAN + SO_BEN };
        let k = i - goc;
        let tai = |j: usize| Some(TenVrm::TAT_CA[goc + j]);
        match k {
            0 => Some(UpperChest),
            4 => Some(Hips),
            8 | 11 | 14 | 17 | 20 => tai(3),
            _ => tai(k - 1),
        }
    }
}

#[cfg(test)]
#[path = "ten_vrm_thu.rs"]
mod thu;
