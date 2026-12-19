//! Bảng tên xương nguồn → TenVrm (Mixamo, CMU/MotionBuilder, Rigify DEF-, VRoid, VRM chuẩn) + chuẩn hoá L/R.
//!
//! Cách làm: tên nguồn được tách thành (bên, gốc) — bỏ không gian tên (`mixamorig:`), tiền tố họ (`DEF-`,
//! `J_Bip_`, `J_Adj_`), hạ chữ thường, bỏ `_ . - :` và khoảng trắng, nhận bên ở mọi dạng (`Left…`, `…Left`,
//! `L_`, `_L`, `.L`, kiểu CMU `lhumerus`). Gốc được tra trong một BTreeMap dựng một lần. Bảng chỉ lưu xương
//! BÊN TRÁI (và xương giữa); bên phải lấy bằng `doi_ben()`. Bên của tên phải khớp loại xương trong bảng
//! (tên có bên mà gốc là xương giữa, như `DEF-pelvis.L`, → không nhận ra).
//!
//! Luật gán cột sống (bảng cố định theo họ tên, không đoán theo độ dài chuỗi):
//! - VRM/VRoid: `spine`, `chest`, `upperChest`, `neck` gán thẳng.
//! - Mixamo/MotionBuilder: `Spine`→Spine, `Spine1`→Chest, `Spine2`→UpperChest; `Spine3`+ và `Neck1` bỏ.
//! - CMU kiểu cgspeed (có `LowerBack`): dịch một bậc — `LowerBack`→Spine, `Spine`→Chest, `Spine1`→UpperChest.
//! - CMU ASF: `lowerback`→Spine, `upperback`→Chest, `thorax`→UpperChest, `lowerneck`→Neck; `upperneck` bỏ.
//! - Rigify: `DEF-spine`→Hips, `.001`→Spine, `.002`→Chest, `.003`→UpperChest, `.004`→Neck, `.005` bỏ,
//!   `.006`→Head. Đoạn xoắn (`DEF-upper_arm.L.001`…) không nằm trong bảng nên không chiếm chỗ xương chính.
//!
//! Khi nhiều tên cùng ra một TenVrm: tên trùng y hệt tên VRM chuẩn thắng trước, rồi tên xuất hiện sớm nhất.

use crate::kieu::TenVrm;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Tên nguồn đã tách: `trai` = Some(true) trái, Some(false) phải, None xương giữa; `rigify` = có tiền tố DEF-.
struct NguonTen {
    trai: Option<bool>,
    goc: String,
    rigify: bool,
}

/// Gốc CMU ASF được phép mang chữ `l`/`r` dính liền phía trước (`lhumerus`, `rfemur`…).
const GOC_CMU: [&str; 8] = ["clavicle", "humerus", "radius", "wrist", "femur", "tibia", "foot", "toes"];

/// Bảng viết tay (gốc đã chuẩn hoá → xương giữa hoặc xương TRÁI). Tên VRM chuẩn được thêm tự động.
const BANG_TAY: &[(&str, TenVrm)] = {
    use TenVrm::*;
    &[
        ("hip", Hips), ("pelvis", Hips), ("lowerback", Spine), ("upperback", Chest), ("thorax", UpperChest),
        ("lowerneck", Neck), ("spine1", Chest), ("spine2", UpperChest), ("spine001", Spine),
        ("spine002", Chest), ("spine003", UpperChest), ("spine004", Neck), ("spine006", Head),
        ("clavicle", LeftShoulder), ("collar", LeftShoulder), ("arm", LeftUpperArm), ("uparm", LeftUpperArm),
        ("humerus", LeftUpperArm), ("forearm", LeftLowerArm), ("radius", LeftLowerArm), ("wrist", LeftHand),
        ("upleg", LeftUpperLeg), ("thigh", LeftUpperLeg), ("femur", LeftUpperLeg), ("leg", LeftLowerLeg),
        ("shin", LeftLowerLeg), ("tibia", LeftLowerLeg), ("toebase", LeftToes), ("toe", LeftToes),
        ("faceeye", LeftEye),
    ]
};

/// Tên ngón theo thứ tự cái, trỏ, giữa, áp út, út (mỗi ngón có thể có nhiều cách gọi).
const TEN_NGON: [&[&str]; 5] = [&["thumb"], &["index"], &["middle"], &["ring"], &["little", "pinky"]];

/// Dựng bảng tra một lần: tên VRM chuẩn → bảng tay → ngón tay (Mixamo `handindex1`, VRoid `index1`,
/// Rigify `findex01`/`thumb01`). Đốt k=1..3 → VRM: cái Metacarpal/Proximal/Distal, ngón khác Proximal/…/Distal.
fn bang() -> &'static BTreeMap<String, TenVrm> {
    static BANG: OnceLock<BTreeMap<String, TenVrm>> = OnceLock::new();
    BANG.get_or_init(|| {
        let mut b = BTreeMap::new();
        for v in TenVrm::TAT_CA {
            let n = tach(v.ten());
            if n.trai != Some(false) {
                b.insert(n.goc, v);
            }
        }
        for (k, v) in BANG_TAY {
            b.insert(k.to_string(), *v);
        }
        let goc_ngon = TenVrm::LeftThumbMetacarpal.chi_so();
        for (f, ten_f) in TEN_NGON.iter().enumerate() {
            for t in ten_f.iter() {
                for j in 0..3 {
                    let v = TenVrm::TAT_CA[goc_ngon + 3 * f + j];
                    let rig = if f == 0 { format!("thumb0{}", j + 1) } else { format!("f{t}0{}", j + 1) };
                    for k in [format!("hand{t}{}", j + 1), format!("{t}{}", j + 1), rig] {
                        b.entry(k).or_insert(v);
                    }
                }
            }
        }
        b
    })
}

/// Tách tên nguồn thành bên + gốc (xem doc đầu file).
fn tach(s: &str) -> NguonTen {
    let mut t = s.rsplit(':').next().unwrap_or(s).to_lowercase();
    let mut rigify = false;
    for tien in ["def-", "def_", "def.", "j_bip_", "j_adj_", "mixamorig"] {
        if let Some(r) = t.strip_prefix(tien) {
            rigify = tien.starts_with("def");
            t = r.to_string();
            break;
        }
    }
    let mut trai = None;
    let mut goc = String::new();
    for tu in t.split(|c: char| matches!(c, '_' | '.' | '-' | ':') || c.is_whitespace()) {
        match tu {
            "l" | "left" => trai = Some(true),
            "r" | "right" => trai = Some(false),
            "c" | "" => {}
            _ => goc.push_str(tu),
        }
    }
    if trai.is_none() {
        for (chu, ben) in [("left", true), ("right", false)] {
            if let Some(r) = goc.strip_prefix(chu).or_else(|| goc.strip_suffix(chu)) {
                if !r.is_empty() {
                    trai = Some(ben);
                    goc = r.to_string();
                    break;
                }
            }
        }
    }
    if trai.is_none() && goc.get(1..).is_some_and(|r| GOC_CMU.contains(&r)) {
        match goc.as_bytes()[0] {
            b'l' => trai = Some(true),
            b'r' => trai = Some(false),
            _ => {}
        }
        if trai.is_some() {
            goc.remove(0);
        }
    }
    NguonTen { trai, goc, rigify }
}

/// Chuẩn hoá tên: chữ thường, không dấu phân cách, không tiền tố; bên ghi thành tiền tố `left`/`right`.
/// Ví dụ `DEF-upper_arm.L` → `leftupperarm`, `lhumerus` → `lefthumerus`, `mixamorig:Spine1` → `spine1`.
pub fn chuan_hoa_ten(s: &str) -> String {
    let n = tach(s);
    match n.trai {
        Some(true) => format!("left{}", n.goc),
        Some(false) => format!("right{}", n.goc),
        None => n.goc,
    }
}

/// Tra một tên đã tách; `co_lowerback` bật luật dịch bậc cột sống kiểu CMU cgspeed.
fn tra_nguon(n: &NguonTen, co_lowerback: bool) -> Option<TenVrm> {
    if n.trai.is_none() {
        match (n.goc.as_str(), n.rigify, co_lowerback) {
            ("spine", true, _) => return Some(TenVrm::Hips),
            ("spine", false, true) => return Some(TenVrm::Chest),
            ("spine1", false, true) => return Some(TenVrm::UpperChest),
            _ => {}
        }
    }
    let v = *bang().get(&n.goc)?;
    let co_ben = v.doi_ben() != v;
    match (n.trai, co_ben) {
        (None, false) | (Some(true), true) => Some(v),
        (Some(false), true) => Some(v.doi_ben()),
        _ => None,
    }
}

/// Tra một tên nguồn → TenVrm; không nhận ra → None. (Không có ngữ cảnh: luật cgspeed không áp dụng.)
pub fn tra_ten(s: &str) -> Option<TenVrm> {
    tra_nguon(&tach(s), false)
}

/// Ánh xạ danh sách tên nguồn → (TenVrm → chỉ số trong `ten`, tên không nhận ra theo thứ tự gốc).
/// Mỗi chỉ số cho tối đa một TenVrm, nên không có hai TenVrm trỏ cùng một chỉ số.
pub fn anh_xa_ten(ten: &[String]) -> (BTreeMap<TenVrm, usize>, Vec<String>) {
    let nguon: Vec<NguonTen> = ten.iter().map(|s| tach(s)).collect();
    let co_lowerback = nguon.iter().any(|n| n.trai.is_none() && n.goc == "lowerback");
    let mut chon: BTreeMap<TenVrm, (u8, usize)> = BTreeMap::new();
    for (i, n) in nguon.iter().enumerate() {
        let Some(v) = tra_nguon(n, co_lowerback) else { continue };
        let hang = (if TenVrm::tu_ten(&ten[i]).is_some() { 0 } else { 1 }, i);
        let o = chon.entry(v).or_insert(hang);
        if hang < *o {
            *o = hang;
        }
    }
    let map: BTreeMap<TenVrm, usize> = chon.into_iter().map(|(v, (_, i))| (v, i)).collect();
    let mut dung = vec![false; ten.len()];
    map.values().for_each(|&i| dung[i] = true);
    let la = ten.iter().zip(dung).filter(|(_, d)| !d).map(|(s, _)| s.clone()).collect();
    (map, la)
}
