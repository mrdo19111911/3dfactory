//! Đóng gói GLB 2.0: header 12 byte + chunk JSON (đệm ' ') + chunk BIN (đệm 0), mọi chunk căn 4.
//! Chuyển từ `bo_xuong/_glb_dem.py::BoDem.ghi` (Python ghi tệp; ở đây trả byte, người gọi tự ghi).
use crate::kieu::{BoDem, LoiGlb, Value};
use serde_json::json;
use std::ops::Range;

pub(crate) const MAGIC: u32 = 0x4654_6C67;
pub(crate) const KIEU_JSON: u32 = 0x4E4F_534A;
pub(crate) const KIEU_BIN: u32 = 0x004E_4942;

/// Điền accessors/bufferViews/buffers vào `json` (đè như Python) rồi ghi GLB. BIN rỗng → không chunk BIN.
pub(crate) fn dong_goi_bo_dem(bo: BoDem, mut json: Value) -> Result<Vec<u8>, LoiGlb> {
    let Some(obj) = json.as_object_mut() else {
        return Err(LoiGlb::DauVaoSai("JSON glTF phải là object".into()));
    };
    if !bo.bin.is_empty() {
        obj.insert("accessors".into(), Value::Array(bo.acc));
        obj.insert("bufferViews".into(), Value::Array(bo.views));
        obj.insert("buffers".into(), json!([{ "byteLength": bo.bin.len() }]));
    }
    let js = serde_json::to_vec(&json).map_err(|e| LoiGlb::JsonHong(e.to_string()))?;
    let dai = bo.bin.len();
    dong_goi_lai(bo.bin, &js, 0..dai)
}

/// Ghi `json` gọn (không dấu cách) rồi ghép với `bin`.
pub(crate) fn ghi_glb(json: &Value, bin: &[u8]) -> Result<Vec<u8>, LoiGlb> {
    let js = serde_json::to_vec(json).map_err(|e| LoiGlb::JsonHong(e.to_string()))?;
    dong_goi_byte(&js, bin)
}

/// Ghép byte JSON + BIN thành GLB. JSON đệm ' ', BIN đệm 0 tới bội 4; `bin` rỗng → bỏ chunk BIN.
pub(crate) fn dong_goi_byte(json: &[u8], bin: &[u8]) -> Result<Vec<u8>, LoiGlb> {
    if json.is_empty() {
        return Err(LoiGlb::DauVaoSai("chunk JSON rỗng".into()));
    }
    let dem = |n: usize| (4 - n % 4) % 4;
    let dai_js = json.len() + dem(json.len());
    let dai_bin = bin.len() + dem(bin.len());
    let tong = 12 + 8 + dai_js + if bin.is_empty() { 0 } else { 8 + dai_bin };
    if tong > u32::MAX as usize {
        return Err(LoiGlb::QuaLon(format!("GLB sẽ dài {tong} byte (> 4 GiB)")));
    }
    let mut ra = Vec::with_capacity(tong);
    for so in [MAGIC, 2, tong as u32, dai_js as u32, KIEU_JSON] {
        ra.extend_from_slice(&so.to_le_bytes());
    }
    ra.extend_from_slice(json);
    ra.resize(20 + dai_js, b' ');
    if !bin.is_empty() {
        ra.extend_from_slice(&(dai_bin as u32).to_le_bytes());
        ra.extend_from_slice(&KIEU_BIN.to_le_bytes());
        ra.extend_from_slice(bin);
        ra.resize(tong, 0);
    }
    debug_assert_eq!(ra.len(), tong);
    Ok(ra)
}

/// = `dong_goi_byte(json, &byte[bin])` trên chính vùng nhớ của `byte`: dời BIN tới sau phần đầu mới (một lần
/// `copy_within`), đệm 0, rồi ghi header + JSON (đệm ' ') + đầu chunk BIN vào phía trước.
pub(crate) fn dong_goi_lai(mut byte: Vec<u8>, json: &[u8], bin: Range<usize>) -> Result<Vec<u8>, LoiGlb> {
    if bin.start > bin.end || bin.end > byte.len() {
        return Err(LoiGlb::DauVaoSai(format!("vùng BIN {bin:?} vượt {} byte", byte.len())));
    }
    if json.is_empty() || bin.is_empty() {
        return dong_goi_byte(json, &byte[bin]);
    }
    let dem = |n: usize| (4 - n % 4) % 4;
    let (p, l) = (bin.start, bin.len());
    let dai_js = json.len() + dem(json.len());
    let dai_bin = l + dem(l);
    let q = 20 + dai_js + 8;
    let tong = q + dai_bin;
    if tong > u32::MAX as usize {
        return Err(LoiGlb::QuaLon(format!("GLB sẽ dài {tong} byte (> 4 GiB)")));
    }
    byte.truncate(bin.end);
    if q > p {
        byte.resize(q + l, 0);
    }
    byte.copy_within(p..p + l, q);
    byte.truncate(q + l);
    byte.resize(tong, 0);
    let dau = &mut byte[..q];
    for (i, so) in [MAGIC, 2, tong as u32, dai_js as u32, KIEU_JSON].into_iter().enumerate() {
        dau[4 * i..4 * i + 4].copy_from_slice(&so.to_le_bytes());
    }
    dau[20..20 + json.len()].copy_from_slice(json);
    dau[20 + json.len()..20 + dai_js].fill(b' ');
    dau[q - 8..q - 4].copy_from_slice(&(dai_bin as u32).to_le_bytes());
    dau[q - 4..].copy_from_slice(&KIEU_BIN.to_le_bytes());
    Ok(byte)
}

#[cfg(test)]
#[path = "dong_goi_thu.rs"]
mod thu;
