//! Nhóm quy tắc biểu cảm (VRMC_vrm.expressions) — mục XUAT-4.4.
//! Đường dẫn: "/extensions/VRMC_vrm/expressions/<preset|custom>/<ten>/…" (tên đã thoát theo RFC 6901).
//!
//! Quy tắc đã cài (bỏ qua nếu không có extensions.VRMC_vrm hoặc không có expressions; phần sai kiểu ở cấp
//! object/mảng thì bỏ qua lặng lẽ — không có mã riêng):
//! 1. Khoá của `expressions.preset` thuộc 18 tên preset: happy, angry, sad, relaxed, surprised, aa, ih, ou, ee,
//!    oh, blink, blinkLeft, blinkRight, lookUp, lookDown, lookLeft, lookRight, neutral → `BcTenLa`.
//!    Khoá của `expressions.custom` tự do nhưng KHÔNG được trùng tên preset → `BcTenLa`.
//! 2. morphTargetBinds[].node là nút có thật VÀ có mesh có thật → `BcBindNode`.
//! 3. morphTargetBinds[].index là số nguyên < số `targets` của MỌI primitive trong mesh đó → `BcBindTarget`.
//! 4. morphTargetBinds[].weight là số ∈ [0, 1] → `BcWeight`.
//! 5. overrideBlink / overrideLookAt / overrideMouth (nếu có) ∈ {none, block, blend} → `BcGhiDe`.
//! 6. materialColorBinds[] / textureTransformBinds[]: material là vật liệu có thật; materialColorBinds.type ∈
//!    {color, emissionColor, shadeColor, matcapColor, rimColor, outlineColor} → `BcVatLieu`.

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;

/// 18 tên preset của VRM 1.0.
pub const TEN_PRESET: [&str; 18] = [
    "happy", "angry", "sad", "relaxed", "surprised", "aa", "ih", "ou", "ee", "oh",
    "blink", "blinkLeft", "blinkRight", "lookUp", "lookDown", "lookLeft", "lookRight", "neutral",
];

const GHI_DE: [&str; 3] = ["overrideBlink", "overrideLookAt", "overrideMouth"];
const KIEU_GHI_DE: [&str; 3] = ["none", "block", "blend"];
const KIEU_MAU: [&str; 6] = ["color", "emissionColor", "shadeColor", "matcapColor", "rimColor", "outlineColor"];
const GOC: &str = "/extensions/VRMC_vrm/expressions";

/// Thoát một khoá cho JSON pointer (RFC 6901): "~" → "~0", "/" → "~1".
fn thoat(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

fn bao(ra: &mut Vec<LoiVrm>, ma: MaLoi, dd: String, mt: String) {
    ra.push(LoiVrm::moi(ma, dd, mt));
}

/// Kiểm nhóm biểu cảm, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let Some(bc) = tl.json.pointer(GOC).and_then(Value::as_object) else { return };
    if let Some(p) = bc.get("preset").and_then(Value::as_object) {
        for (ten, bieu) in p {
            let dd = format!("{GOC}/preset/{}", thoat(ten));
            if !TEN_PRESET.contains(&ten.as_str()) {
                bao(ra, MaLoi::BcTenLa, dd.clone(), format!("\"{ten}\" không phải tên preset của đặc tả"));
            }
            kiem_bieu_cam(tl, bieu, &dd, ra);
        }
    }
    if let Some(c) = bc.get("custom").and_then(Value::as_object) {
        for (ten, bieu) in c {
            let dd = format!("{GOC}/custom/{}", thoat(ten));
            if TEN_PRESET.contains(&ten.as_str()) {
                bao(ra, MaLoi::BcTenLa, dd.clone(), format!("custom \"{ten}\" trùng tên preset"));
            }
            kiem_bieu_cam(tl, bieu, &dd, ra);
        }
    }
}

/// Lấy mảng con `k` của object `v` (không phải mảng → rỗng).
fn mang<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// Kiểm một biểu cảm (preset hoặc custom) tại đường dẫn `dd`.
fn kiem_bieu_cam(tl: &TaiLieu, b: &Value, dd: &str, ra: &mut Vec<LoiVrm>) {
    for (i, bind) in mang(b, "morphTargetBinds").iter().enumerate() {
        kiem_morph(tl, bind, &format!("{dd}/morphTargetBinds/{i}"), ra);
    }
    for k in GHI_DE {
        let Some(v) = b.get(k) else { continue };
        if !v.as_str().is_some_and(|s| KIEU_GHI_DE.contains(&s)) {
            bao(ra, MaLoi::BcGhiDe, format!("{dd}/{k}"), format!("{k} = {v} không thuộc none|block|blend"));
        }
    }
    let so_vl = tl.json.get("materials").and_then(Value::as_array).map_or(0, Vec::len);
    for nhom in ["materialColorBinds", "textureTransformBinds"] {
        for (i, bind) in mang(b, nhom).iter().enumerate() {
            let d = format!("{dd}/{nhom}/{i}");
            let m = bind.get("material");
            if !m.and_then(Value::as_u64).is_some_and(|x| (x as usize) < so_vl) {
                let gt = m.map_or("(thiếu)".into(), Value::to_string);
                bao(ra, MaLoi::BcVatLieu, format!("{d}/material"), format!("material = {gt} không có (có {so_vl} vật liệu)"));
            }
            if nhom == "materialColorBinds" {
                let t = bind.get("type");
                if !t.and_then(Value::as_str).is_some_and(|s| KIEU_MAU.contains(&s)) {
                    let gt = t.map_or("(thiếu)".into(), Value::to_string);
                    bao(ra, MaLoi::BcVatLieu, format!("{d}/type"), format!("type = {gt} không thuộc {KIEU_MAU:?}"));
                }
            }
        }
    }
}

/// Số morph target nhỏ nhất qua mọi primitive của mesh ở nút `node`; `None` nếu nút/mesh không có thật.
fn so_target(tl: &TaiLieu, node: &Value) -> Option<usize> {
    let n = tl.json.get("nodes")?.as_array()?.get(usize::try_from(node.as_u64()?).ok()?)?;
    let mesh = tl.json.get("meshes")?.as_array()?.get(usize::try_from(n.get("mesh")?.as_u64()?).ok()?)?;
    let prim = mesh.get("primitives").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    Some(prim.iter().map(|p| mang(p, "targets").len()).min().unwrap_or(0))
}

/// Kiểm một phần tử morphTargetBinds tại `d`.
fn kiem_morph(tl: &TaiLieu, bind: &Value, d: &str, ra: &mut Vec<LoiVrm>) {
    let node = bind.get("node").unwrap_or(&Value::Null);
    match so_target(tl, node) {
        None => bao(ra, MaLoi::BcBindNode, format!("{d}/node"), format!("node = {node} không phải nút có mesh")),
        Some(so) => {
            let idx = bind.get("index").unwrap_or(&Value::Null);
            if !idx.as_u64().is_some_and(|x| (x as usize) < so) {
                bao(ra, MaLoi::BcBindTarget, format!("{d}/index"), format!("index = {idx} trong khi mesh có {so} target"));
            }
        }
    }
    let w = bind.get("weight").unwrap_or(&Value::Null);
    if !w.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x)) {
        bao(ra, MaLoi::BcWeight, format!("{d}/weight"), format!("weight = {w} ngoài [0, 1]"));
    }
}
