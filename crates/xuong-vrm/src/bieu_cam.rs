//! XUAT-3.4 — `VRMC_vrm.expressions` (preset + custom) bind bằng nút gạt theo TÊN.

use crate::kieu::{BieuCamVrm, LoiXuat, Value};
use crate::so_json::so;
use serde_json::{json, Map};
use std::collections::HashMap;

/// 18 tên preset VRM 1.0, đúng chính tả đặc tả.
pub const PRESET_VRM: [&str; 18] = [
    "happy", "angry", "sad", "relaxed", "surprised", "aa", "ih", "ou", "ee", "oh", "blink", "blinkLeft", "blinkRight",
    "lookUp", "lookDown", "lookLeft", "lookRight", "neutral",
];

/// true nếu `ten` là một trong 18 preset.
pub fn la_preset(ten: &str) -> bool {
    PRESET_VRM.contains(&ten)
}

/// Dựng object `expressions` = `{"preset": {...}, "custom": {...}}`. Mỗi biểu cảm:
/// `morphTargetBinds: [{"node": nut_luoi, "index": <vị trí tên trong ten_hinh>, "weight": w}]`, `isBinary`,
/// `overrideBlink/LookAt/Mouth` (`CheDoChan::ten`). `ten_hinh` = tên nút gạt của lưới theo thứ tự target;
/// `nut_luoi` = chỉ số nút glTF mang lưới.
///
/// Lỗi (`LoiXuat::DauVaoSai`): `preset = true` mà tên không thuộc `PRESET_VRM`; tên trùng; nút gạt không có trong
/// `ten_hinh`; trọng số ngoài [0, 1] hoặc NaN.
///
/// **XUAT-3.4 — pass:** 18 preset VRM có ≥1 bind; 52 ARKit trong custom; kiem-vrm nhóm biểu cảm 0 lỗi.
pub fn bieu_cam_json(bieu_cam: &[BieuCamVrm], ten_hinh: &[String], nut_luoi: u32) -> Result<Value, LoiXuat> {
    // Bảng tên nút gạt → vị trí target (tên trùng: lấy lần đầu). Dựng một lần: O(H).
    let mut vi_tri: HashMap<&str, usize> = HashMap::with_capacity(ten_hinh.len());
    for (i, t) in ten_hinh.iter().enumerate() {
        vi_tri.entry(t.as_str()).or_insert(i);
    }
    let (mut preset, mut custom) = (Map::new(), Map::new());
    let mut da_co: HashMap<&str, ()> = HashMap::with_capacity(bieu_cam.len());
    for b in bieu_cam {
        if b.ten.trim().is_empty() {
            return loi("tên biểu cảm rỗng".into());
        }
        if b.preset && !la_preset(&b.ten) {
            return loi(format!("'{}' đánh dấu preset nhưng không thuộc 18 preset VRM 1.0", b.ten));
        }
        if !b.preset && la_preset(&b.ten) {
            return loi(format!("biểu cảm custom '{}' trùng tên preset VRM", b.ten));
        }
        if da_co.insert(b.ten.as_str(), ()).is_some() {
            return loi(format!("biểu cảm '{}' xuất hiện hai lần", b.ten));
        }
        let o = mot_bieu_cam(b, &vi_tri, nut_luoi)?;
        let dich = if b.preset { &mut preset } else { &mut custom };
        dich.insert(b.ten.clone(), o);
    }
    Ok(json!({ "preset": Value::Object(preset), "custom": Value::Object(custom) }))
}

fn loi<T>(s: String) -> Result<T, LoiXuat> {
    Err(LoiXuat::DauVaoSai(format!("expressions: {s}")))
}

/// Một biểu cảm: morphTargetBinds (bỏ khoá khi không có bind), isBinary, ba chế độ chặn.
fn mot_bieu_cam(b: &BieuCamVrm, vi_tri: &HashMap<&str, usize>, nut_luoi: u32) -> Result<Value, LoiXuat> {
    let mut binds = Vec::with_capacity(b.hinh.len());
    let mut da_bind: Vec<usize> = Vec::with_capacity(b.hinh.len());
    for (ten, w) in &b.hinh {
        let Some(&idx) = vi_tri.get(ten.as_str()) else {
            return loi(format!("biểu cảm '{}': không có nút gạt '{ten}' trong lưới", b.ten));
        };
        if !(w.is_finite() && (0.0..=1.0).contains(w)) {
            return loi(format!("biểu cảm '{}': trọng số {w} của '{ten}' ngoài [0, 1]", b.ten));
        }
        if da_bind.contains(&idx) {
            return loi(format!("biểu cảm '{}': nút gạt '{ten}' bind hai lần", b.ten));
        }
        da_bind.push(idx);
        binds.push(json!({ "node": nut_luoi, "index": idx, "weight": so(*w) }));
    }
    let mut o = Map::new();
    if !binds.is_empty() {
        o.insert("morphTargetBinds".into(), Value::Array(binds));
    }
    o.insert("isBinary".into(), json!(b.la_nhi_phan));
    o.insert("overrideBlink".into(), json!(b.chan_chop.ten()));
    o.insert("overrideLookAt".into(), json!(b.chan_nhin.ten()));
    o.insert("overrideMouth".into(), json!(b.chan_mieng.ten()));
    Ok(Value::Object(o))
}
