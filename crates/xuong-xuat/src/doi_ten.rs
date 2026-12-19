//! Bảng tên xương VRM 1.0 → Unity Humanoid, khứ hồi 2 chiều. Dùng khi `TuyChonXuat::bang_ten = BangTen::Unity`.
//!
//! Tên đích là tên chuẩn Unity hiển thị trong `HumanTrait.BoneName` (bảng viết tay theo hiểu biết, không lấy
//! từ nguồn ngoài): xương thân/chi viết liền ("LeftUpperArm"), xương ngón có khoảng trắng ("Left Index Proximal").
//!
//! Ngón cái — VRM 1.0 đổi tên so với VRM 0.x/Unity, nhưng vẫn là CÙNG ba đốt theo thứ tự gốc → ngọn:
//!
//! | VRM 1.0               | Unity                     |
//! |-----------------------|---------------------------|
//! | thumbMetacarpal       | Thumb Proximal            |
//! | thumbProximal         | Thumb Intermediate        |
//! | thumbDistal           | Thumb Distal              |
//!
//! (Ánh xạ này khớp cách UniVRM chuyển VRM 0.x ↔ 1.0; cần đối chiếu lại khi có Unity thật.)

use xuong_kieu::kieu::TenVrm;
use TenVrm::*;

/// 55 cặp (xương VRM, tên Unity), cùng thứ tự `TenVrm::TAT_CA`.
const BANG: [(TenVrm, &str); 55] = [
    (Hips, "Hips"), (Spine, "Spine"), (Chest, "Chest"), (UpperChest, "UpperChest"), (Neck, "Neck"),
    (Head, "Head"), (LeftEye, "LeftEye"), (RightEye, "RightEye"), (Jaw, "Jaw"),
    (LeftShoulder, "LeftShoulder"), (LeftUpperArm, "LeftUpperArm"), (LeftLowerArm, "LeftLowerArm"),
    (LeftHand, "LeftHand"), (LeftUpperLeg, "LeftUpperLeg"), (LeftLowerLeg, "LeftLowerLeg"),
    (LeftFoot, "LeftFoot"), (LeftToes, "LeftToes"),
    (LeftThumbMetacarpal, "Left Thumb Proximal"), (LeftThumbProximal, "Left Thumb Intermediate"),
    (LeftThumbDistal, "Left Thumb Distal"),
    (LeftIndexProximal, "Left Index Proximal"), (LeftIndexIntermediate, "Left Index Intermediate"),
    (LeftIndexDistal, "Left Index Distal"),
    (LeftMiddleProximal, "Left Middle Proximal"), (LeftMiddleIntermediate, "Left Middle Intermediate"),
    (LeftMiddleDistal, "Left Middle Distal"),
    (LeftRingProximal, "Left Ring Proximal"), (LeftRingIntermediate, "Left Ring Intermediate"),
    (LeftRingDistal, "Left Ring Distal"),
    (LeftLittleProximal, "Left Little Proximal"), (LeftLittleIntermediate, "Left Little Intermediate"),
    (LeftLittleDistal, "Left Little Distal"),
    (RightShoulder, "RightShoulder"), (RightUpperArm, "RightUpperArm"), (RightLowerArm, "RightLowerArm"),
    (RightHand, "RightHand"), (RightUpperLeg, "RightUpperLeg"), (RightLowerLeg, "RightLowerLeg"),
    (RightFoot, "RightFoot"), (RightToes, "RightToes"),
    (RightThumbMetacarpal, "Right Thumb Proximal"), (RightThumbProximal, "Right Thumb Intermediate"),
    (RightThumbDistal, "Right Thumb Distal"),
    (RightIndexProximal, "Right Index Proximal"), (RightIndexIntermediate, "Right Index Intermediate"),
    (RightIndexDistal, "Right Index Distal"),
    (RightMiddleProximal, "Right Middle Proximal"), (RightMiddleIntermediate, "Right Middle Intermediate"),
    (RightMiddleDistal, "Right Middle Distal"),
    (RightRingProximal, "Right Ring Proximal"), (RightRingIntermediate, "Right Ring Intermediate"),
    (RightRingDistal, "Right Ring Distal"),
    (RightLittleProximal, "Right Little Proximal"), (RightLittleIntermediate, "Right Little Intermediate"),
    (RightLittleDistal, "Right Little Distal"),
];

/// XUAT-2.13 — tên Unity Humanoid của xương VRM `t` (mọi 55 xương đều có đích, đôi một khác nhau).
pub fn ten_unity(t: TenVrm) -> &'static str {
    // BANG cùng thứ tự TAT_CA → tra thẳng theo chỉ số; phòng lệch thì dò tuyến tính.
    match BANG.get(t.chi_so()) {
        Some(&(v, u)) if v == t => u,
        _ => BANG.iter().find(|(v, _)| *v == t).map(|(_, u)| *u).expect("BANG đủ 55 xương"),
    }
}

/// XUAT-2.13 — chiều ngược: tên Unity → TenVrm. Bỏ khoảng trắng thừa hai đầu; phân biệt hoa thường;
/// tên lạ → None. `tu_unity(ten_unity(t)) == Some(t)` với mọi t.
pub fn tu_unity(ten: &str) -> Option<TenVrm> {
    let ten = ten.trim();
    BANG.iter().find(|(_, u)| *u == ten).map(|(v, _)| *v)
}
