//! Kiểm bufferView và accessor (biên, căn lề, byteStride); `doc` đọc accessor đã đánh dấu an toàn.

use super::{bao, mang, so};
use crate::doc_acc::{co_phan_tu, co_thanh_phan, doc_f64, so_thanh_phan};
use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;
use std::collections::BTreeSet;

/// bufferView trong buffer + byteStride hợp lệ. Trả cờ "view dùng được" cho từng bufferView.
pub(super) fn kiem_view(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) -> Vec<bool> {
    let bufs = mang(&tl.json, "buffers");
    let glb = |b: usize| b == 0 && bufs[0].get("uri").is_none();
    if let Some(d) = bufs.first().and_then(|b| so(b, "byteLength")).filter(|&d| glb(0) && d > tl.bin.len() as u64) {
        bao(ra, MaLoi::GltfViewNgoaiBuffer, "/buffers/0/byteLength".into(), format!("{d} > BIN {} byte", tl.bin.len()));
    }
    mang(&tl.json, "bufferViews").iter().enumerate().map(|(i, v)| {
        let dd = format!("/bufferViews/{i}");
        let Some((ib, b)) = so(v, "buffer").and_then(|b| Some((b as usize, bufs.get(b as usize)?))) else { return false };
        let mut dai_buf = so(b, "byteLength").unwrap_or(0);
        if glb(ib) { dai_buf = dai_buf.min(tl.bin.len() as u64); }
        let (dau, dai) = (so(v, "byteOffset").unwrap_or(0), so(v, "byteLength").unwrap_or(0));
        let trong = dau.checked_add(dai).is_some_and(|c| c <= dai_buf);
        if !trong { bao(ra, MaLoi::GltfViewNgoaiBuffer, dd.clone(), format!("[{dau}, +{dai}) vượt buffer {ib} dài {dai_buf}")); }
        let st = v.get("byteStride").filter(|s| !s.as_u64().is_some_and(|s| s % 4 == 0 && (4..=252).contains(&s)));
        if let Some(st) = st { bao(ra, MaLoi::GltfLechCan, format!("{dd}/byteStride"), format!("{st} không phải bội 4 trong [4, 252]")); }
        trong && st.is_none()
    }).collect()
}

/// Accessor của thuộc tính đỉnh (attributes + morph targets).
fn acc_dinh(j: &Value) -> BTreeSet<u64> {
    let mut ra = BTreeSet::new();
    for p in mang(j, "meshes").iter().flat_map(|m| mang(m, "primitives")) {
        let nhom = p.get("attributes").into_iter().chain(mang(p, "targets"));
        nhom.filter_map(Value::as_object).flat_map(|o| o.values()).filter_map(Value::as_u64).for_each(|i| { ra.insert(i); });
    }
    ra
}

/// Biên + căn của accessor. Trả cờ "đọc an toàn được" cho từng accessor.
pub(super) fn kiem_accessor(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, view_ok: &[bool]) -> Vec<bool> {
    let dinh = acc_dinh(&tl.json);
    let views = mang(&tl.json, "bufferViews");
    mang(&tl.json, "accessors").iter().enumerate().map(|(i, a)| {
        let dd = format!("/accessors/{i}");
        let kieu = a.get("type").and_then(Value::as_str).unwrap_or("");
        let (Some(_), Some(co)) = (so_thanh_phan(kieu), so(a, "componentType").and_then(co_thanh_phan)) else { return false };
        let Some((iv, v)) = so(a, "bufferView").and_then(|iv| Some((iv as usize, views.get(iv as usize)?))) else { return false };
        let (co, lech) = (co as u64, so(a, "byteOffset").unwrap_or(0));
        let mut ok = view_ok.get(iv).copied().unwrap_or(false) && a.get("sparse").is_none();
        let tong = lech.saturating_add(so(v, "byteOffset").unwrap_or(0));
        if lech % co != 0 || tong % co != 0 || (dinh.contains(&(i as u64)) && lech % 4 != 0) {
            bao(ra, MaLoi::GltfLechCan, format!("{dd}/byteOffset"), format!("lệch {lech} (+view = {tong}) không căn {co} byte"));
            ok = false;
        }
        let co_pt = co_phan_tu(kieu, co as usize) as u64;
        let dem = so(a, "count").unwrap_or(0);
        let dai = so(v, "byteLength").unwrap_or(0);
        let can = dem.checked_sub(1).map(|d| d.checked_mul(so(v, "byteStride").unwrap_or(co_pt))
            .and_then(|x| x.checked_add(lech)).and_then(|x| x.checked_add(co_pt)));
        if let Some(c) = can.filter(|c| !c.is_some_and(|c| c <= dai)) {
            bao(ra, MaLoi::GltfAccessorNgoaiBuffer, dd, format!("cần {c:?} byte, bufferView {iv} có {dai}"));
            ok = false;
        }
        ok
    }).collect()
}

/// Đọc accessor đã được đánh dấu an toàn.
pub(super) fn doc(tl: &TaiLieu, acc_ok: &[bool], ia: Option<u64>) -> Option<Vec<f64>> {
    let ia = ia? as usize;
    if *acc_ok.get(ia)? { doc_f64(tl, ia).ok() } else { None }
}
