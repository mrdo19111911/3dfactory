//! Nhóm quy tắc humanoid (VRMC_vrm.humanoid) — mục XUAT-4.3. Đường dẫn gốc: `GOC/<ten>`.
//! Bỏ qua cả nhóm nếu không có extensions.VRMC_vrm (lỗi đó thuộc nhóm meta). Quy tắc:
//! 1. `humanoid.humanBones` là object → `HumThieuHumanoid`.
//! 2. Đủ 15 xương bắt buộc → `HumThieuXuong` (mỗi xương thiếu một lỗi).
//! 3. Khoá thuộc 55 tên VRM 1.0 → `HumTenLa`. 4. `node` là chỉ số nút có thật → `HumNodeKhongCo`.
//! 5. Hai xương không trùng node → `HumTrungNode` (xương sau bị loại khỏi các quy tắc 6–8).
//! 6. Phân cấp: tổ tiên humanoid gần nhất trên cây nút = cha chuẩn; cha chuẩn vắng mà thuộc `BO_QUA_DUOC`
//!    thì đi tiếp lên tổ tiên chuẩn. Cha chuẩn tuỳ chọn vắng mà không bỏ qua được (upperChest cần chest,
//!    ngón: intermediate cần proximal…) → `HumSaiPhanCap`. Cha bắt buộc vắng thì không báo thêm (đã có quy tắc 2).
//! 7. Tư thế T (toạ độ thế giới lúc nghỉ từ TRS/matrix): đoạn upperArm→lowerArm→hand lệch trục X ≤ `LECH_TAY_DO`;
//!    đoạn upperLeg→lowerLeg→foot lệch trục −Y ≤ `LECH_CHAN_DO` → `HumKhongTuTheT` (mỗi đoạn sai một lỗi).
//! 8. Hướng +Z: leftUpperArm.x > rightUpperArm.x; toes nằm phía +Z của foot, eye phía +Z của head
//!    (sai số `SAI_SO_Z`) → `HumSaiHuong`.

mod hinh_hoc;

use hinh_hoc::{kiem_huong, kiem_tu_the, vi_tri};
use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

/// 15 xương humanoid bắt buộc của VRM 1.0 (dùng chung cho quy tắc 2 và cho `gia`).
pub const XUONG_BAT_BUOC: [&str; 15] = [
    "hips", "spine", "head",
    "leftUpperArm", "leftLowerArm", "leftHand", "rightUpperArm", "rightLowerArm", "rightHand",
    "leftUpperLeg", "leftLowerLeg", "leftFoot", "rightUpperLeg", "rightLowerLeg", "rightFoot",
];

/// Góc lệch tối đa (độ) của đoạn tay so với trục X ở tư thế T.
pub const LECH_TAY_DO: f64 = 5.0;
/// Góc lệch tối đa (độ) của đoạn chân so với trục −Y (chừa chỗ cho đùi khép vào trong).
pub const LECH_CHAN_DO: f64 = 15.0;
/// Sai số (mét) khi so toạ độ Z của toes/eye với foot/head.
pub const SAI_SO_Z: f64 = 1e-4;

const GOC: &str = "/extensions/VRMC_vrm/humanoid/humanBones";

/// 55 xương VRM 1.0: (tên, cha chuẩn); "" = gốc.
const BANG: [(&str, &str); 55] = [
    ("hips", ""), ("spine", "hips"), ("chest", "spine"), ("upperChest", "chest"), ("neck", "upperChest"),
    ("head", "neck"), ("leftEye", "head"), ("rightEye", "head"), ("jaw", "head"),
    ("leftUpperLeg", "hips"), ("leftLowerLeg", "leftUpperLeg"), ("leftFoot", "leftLowerLeg"), ("leftToes", "leftFoot"),
    ("rightUpperLeg", "hips"), ("rightLowerLeg", "rightUpperLeg"), ("rightFoot", "rightLowerLeg"), ("rightToes", "rightFoot"),
    ("leftShoulder", "upperChest"), ("leftUpperArm", "leftShoulder"), ("leftLowerArm", "leftUpperArm"), ("leftHand", "leftLowerArm"),
    ("rightShoulder", "upperChest"), ("rightUpperArm", "rightShoulder"), ("rightLowerArm", "rightUpperArm"), ("rightHand", "rightLowerArm"),
    ("leftThumbMetacarpal", "leftHand"), ("leftThumbProximal", "leftThumbMetacarpal"), ("leftThumbDistal", "leftThumbProximal"),
    ("leftIndexProximal", "leftHand"), ("leftIndexIntermediate", "leftIndexProximal"), ("leftIndexDistal", "leftIndexIntermediate"),
    ("leftMiddleProximal", "leftHand"), ("leftMiddleIntermediate", "leftMiddleProximal"), ("leftMiddleDistal", "leftMiddleIntermediate"),
    ("leftRingProximal", "leftHand"), ("leftRingIntermediate", "leftRingProximal"), ("leftRingDistal", "leftRingIntermediate"),
    ("leftLittleProximal", "leftHand"), ("leftLittleIntermediate", "leftLittleProximal"), ("leftLittleDistal", "leftLittleIntermediate"),
    ("rightThumbMetacarpal", "rightHand"), ("rightThumbProximal", "rightThumbMetacarpal"), ("rightThumbDistal", "rightThumbProximal"),
    ("rightIndexProximal", "rightHand"), ("rightIndexIntermediate", "rightIndexProximal"), ("rightIndexDistal", "rightIndexIntermediate"),
    ("rightMiddleProximal", "rightHand"), ("rightMiddleIntermediate", "rightMiddleProximal"), ("rightMiddleDistal", "rightMiddleIntermediate"),
    ("rightRingProximal", "rightHand"), ("rightRingIntermediate", "rightRingProximal"), ("rightRingDistal", "rightRingIntermediate"),
    ("rightLittleProximal", "rightHand"), ("rightLittleIntermediate", "rightLittleProximal"), ("rightLittleDistal", "rightLittleIntermediate"),
];

/// Xương tuỳ chọn được phép vắng giữa chuỗi (con nối thẳng lên tổ tiên chuẩn). Riêng upperChest luôn cần chest.
const BO_QUA_DUOC: [&str; 5] = ["chest", "upperChest", "neck", "leftShoulder", "rightShoulder"];

/// Danh sách 55 tên xương VRM 1.0 theo thứ tự bảng.
pub fn ten_xuong() -> impl Iterator<Item = &'static str> { BANG.iter().map(|b| b.0) }

fn loi(ra: &mut Vec<LoiVrm>, ma: MaLoi, ten: &str, duoi: &str, mt: String) {
    let ten = ten.replace('~', "~0").replace('/', "~1");
    ra.push(LoiVrm::moi(ma, format!("{GOC}/{ten}{duoi}"), mt));
}

fn cha(ten: &str) -> Option<&'static str> {
    BANG.iter().find(|b| b.0 == ten).map(|b| b.1).filter(|c| !c.is_empty())
}

/// Kiểm nhóm humanoid, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let Some(vrm) = tl.json.pointer("/extensions/VRMC_vrm") else { return };
    let Some(hb) = vrm.get("humanoid").and_then(|h| h.get("humanBones")).and_then(Value::as_object) else {
        let dd = if vrm.get("humanoid").is_some() { "/humanoid/humanBones" } else { "/humanoid" };
        ra.push(LoiVrm::moi(MaLoi::HumThieuHumanoid, format!("/extensions/VRMC_vrm{dd}"),
                            "không có humanoid.humanBones dạng object".to_string()));
        return;
    };
    let nut: &[Value] = tl.json.get("nodes").and_then(Value::as_array).map_or(&[], |v| v.as_slice());
    let (co_mat, hop_le) = doc_xuong(hb, nut.len(), ra);
    let cha_nut = cha_cua_nut(nut);
    kiem_phan_cap(&cha_nut, &co_mat, &hop_le, ra);
    let vt = |t: &str| hop_le.get(t).map(|&i| vi_tri(nut, &cha_nut, i));
    kiem_tu_the(&vt, ra);
    kiem_huong(&vt, ra);
}

/// Quy tắc 2–5. Trả (tên có mặt hợp lệ trong bảng, tên → nút dùng được).
fn doc_xuong(hb: &Map<String, Value>, so_nut: usize, ra: &mut Vec<LoiVrm>)
    -> (HashSet<&'static str>, HashMap<&'static str, usize>) {
    let (mut co_mat, mut hop_le, mut da_dung) = (HashSet::new(), HashMap::new(), HashMap::new());
    for (k, v) in hb {
        let Some(ten) = ten_xuong().find(|t| t == k) else {
            loi(ra, MaLoi::HumTenLa, k, "", format!("'{k}' không thuộc 55 tên xương VRM 1.0"));
            continue;
        };
        co_mat.insert(ten);
        let n = v.get("node").and_then(Value::as_u64).filter(|&n| (n as u128) < so_nut as u128);
        let Some(n) = n.map(|n| n as usize) else {
            let gt = v.get("node").map_or("thiếu".to_string(), |x| x.to_string());
            loi(ra, MaLoi::HumNodeKhongCo, k, "/node", format!("node = {gt}, có {so_nut} nút"));
            continue;
        };
        if let Some(truoc) = da_dung.insert(n, ten) {
            da_dung.insert(n, truoc);
            loi(ra, MaLoi::HumTrungNode, k, "/node", format!("nút {n} đã dùng cho '{truoc}'"));
            continue;
        }
        hop_le.insert(ten, n);
    }
    for t in XUONG_BAT_BUOC.iter().filter(|t| !hb.contains_key(**t)) {
        loi(ra, MaLoi::HumThieuXuong, t, "", format!("thiếu xương bắt buộc '{t}'"));
    }
    (co_mat, hop_le)
}

/// Cha của mỗi nút (nút là con của nhiều cha thì lấy cha đầu tiên; chỉ số sai bị bỏ).
fn cha_cua_nut(nut: &[Value]) -> Vec<Option<usize>> {
    let mut cha = vec![None; nut.len()];
    for (i, n) in nut.iter().enumerate() {
        for c in n.get("children").and_then(Value::as_array).into_iter().flatten() {
            if let Some(c) = c.as_u64().map(|c| c as usize).filter(|&c| c < nut.len() && c != i) {
                cha[c].get_or_insert(i);
            }
        }
    }
    cha
}

/// Cha chuẩn có mặt gần nhất: `Ok(cha)`, `Err(cha vắng không bỏ qua được)`, `None` = gốc (hips).
fn cha_chuan(ten: &'static str, co_mat: &HashSet<&str>) -> Option<Result<&'static str, &'static str>> {
    let mut p = cha(ten)?;
    loop {
        if co_mat.contains(p) { return Some(Ok(p)); }
        if ten == "upperChest" || !BO_QUA_DUOC.contains(&p) { return Some(Err(p)); }
        p = cha(p)?;
    }
}

/// Quy tắc 6.
fn kiem_phan_cap(cha_nut: &[Option<usize>], co_mat: &HashSet<&str>, hop_le: &HashMap<&'static str, usize>,
                 ra: &mut Vec<LoiVrm>) {
    let nut_xuong: HashMap<usize, &str> = hop_le.iter().map(|(&t, &n)| (n, t)).collect();
    for ten in ten_xuong() {
        let Some(&n) = hop_le.get(ten) else { continue };
        let chuan = match cha_chuan(ten, co_mat) {
            None => None,
            Some(Ok(p)) if hop_le.contains_key(p) => Some(p),
            Some(Ok(_)) => continue,
            Some(Err(p)) if XUONG_BAT_BUOC.contains(&p) => continue,
            Some(Err(p)) => {
                loi(ra, MaLoi::HumSaiPhanCap, ten, "", format!("'{ten}' cần xương '{p}' nhưng '{p}' vắng"));
                continue;
            }
        };
        let (mut cur, mut thuc, mut buoc) = (cha_nut[n], None, 0);
        while let (Some(c), true) = (cur, buoc <= cha_nut.len()) {
            if let Some(&t) = nut_xuong.get(&c) { thuc = Some(t); break; }
            cur = cha_nut[c];
            buoc += 1;
        }
        if thuc != chuan {
            loi(ra, MaLoi::HumSaiPhanCap, ten, "",
                format!("cha humanoid của '{ten}' là {thuc:?}, đặc tả cần {chuan:?}"));
        }
    }
}
