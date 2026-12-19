//! Luật mặc định suy từ tên VRM (không dùng tên riêng của model nào) — chuyển từ `bo_xuong/_phu_luat.py`
//! (luat_xoan_mac_dinh, luat_sua_mac_dinh; BEN, XOAN_VRM, SUA_VRM), `_phu_khop.luat_khop_mac_dinh` (KHOP_VRM) và
//! luật ngón (mới, chưa có bản Python): mỗi đốt ngón VRM có cha → một khớp bản lề (cha, đốt), DA-2.3.

use xuong_kieu::kieu::BoKhung;

use crate::kieu::LuatPhu;

/// Hai bên theo tên VRM.
pub const BEN: [&str; 2] = ["left", "right"];
/// (trên, dưới) của luật xoắn; dưới = None: vặn ngược từ gốc chi.
pub const XOAN_VRM: [(&str, Option<&str>); 4] =
    [("UpperArm", None), ("LowerArm", Some("Hand")), ("UpperLeg", None), ("LowerLeg", Some("Foot"))];
/// Khớp bản lề (khuỷu, gối).
pub const SUA_VRM: [(&str, &str); 2] = [("UpperArm", "LowerArm"), ("UpperLeg", "LowerLeg")];
/// Khớp cầu ở đầu chi (vai, háng): `tren` = cha trực tiếp trong cây xương.
pub const KHOP_VRM: [&str; 2] = ["UpperArm", "UpperLeg"];
/// Đốt ngón VRM theo thứ tự gốc → ngọn (3 đốt × 5 ngón = 15 đốt/tay).
pub const NGON_VRM: [&str; 15] = [
    "ThumbMetacarpal", "ThumbProximal", "ThumbDistal",
    "IndexProximal", "IndexIntermediate", "IndexDistal",
    "MiddleProximal", "MiddleIntermediate", "MiddleDistal",
    "RingProximal", "RingIntermediate", "RingDistal",
    "LittleProximal", "LittleIntermediate", "LittleDistal",
];

fn ten(khung: &BoKhung, vrm: &str) -> Option<String> {
    khung.vrm(vrm).map(|i| khung.xuong[i].ten.clone())
}

fn luat(loai: &str, tren: String, duoi: Option<String>) -> LuatPhu {
    LuatPhu { loai: loai.into(), tren, duoi }
}

/// Luật xoắn mặc định (loai "xoan"); Antonia: 8 luật.
pub fn luat_xoan_mac_dinh(khung: &BoKhung) -> Vec<LuatPhu> {
    let mut ra = Vec::new();
    for ben in BEN {
        for (tren, duoi) in XOAN_VRM {
            let Some(t) = ten(khung, &format!("{ben}{tren}")) else { continue };
            match duoi {
                None => ra.push(luat("xoan", t, None)),
                Some(d) => {
                    if let Some(d) = ten(khung, &format!("{ben}{d}")) {
                        ra.push(luat("xoan", t, Some(d)));
                    }
                }
            }
        }
    }
    ra
}

/// Luật bản lề mặc định (loai "ban_le"): khuỷu, gối hai bên; Antonia: 4 luật.
pub fn luat_sua_mac_dinh(khung: &BoKhung) -> Vec<LuatPhu> {
    let mut ra = Vec::new();
    for ben in BEN {
        for (tren, duoi) in SUA_VRM {
            if let (Some(t), Some(d)) = (ten(khung, &format!("{ben}{tren}")), ten(khung, &format!("{ben}{duoi}"))) {
                ra.push(luat("ban_le", t, Some(d)));
            }
        }
    }
    ra
}

/// Luật theo cha trực tiếp: mỗi xương VRM `ben + ten` có cha → (cha, xương).
fn theo_cha(khung: &BoKhung, loai: &str, ds: &[&str]) -> Vec<LuatPhu> {
    let mut ra = Vec::new();
    for ben in BEN {
        for chi in ds {
            let Some(i) = khung.vrm(&format!("{ben}{chi}")) else { continue };
            if let Some(c) = khung.xuong[i].cha {
                ra.push(luat(loai, khung.xuong[c].ten.clone(), Some(khung.xuong[i].ten.clone())));
            }
        }
    }
    ra
}

/// Luật khớp cầu mặc định (loai "khop_cau"): vai, háng hai bên; Antonia: 4 luật.
pub fn luat_khop_mac_dinh(khung: &BoKhung) -> Vec<LuatPhu> {
    theo_cha(khung, "khop_cau", &KHOP_VRM)
}

/// Luật bản lề đốt ngón (loai "ngon"): mỗi đốt VRM có cha → một khớp (cha, đốt); 15 đốt/tay → 15 khớp/tay
/// (30 cho hai tay).
pub fn luat_ngon_mac_dinh(khung: &BoKhung) -> Vec<LuatPhu> {
    theo_cha(khung, "ngon", &NGON_VRM)
}
