//! XUAT-3.8 (phần gắn) — mở GLB do bộ "glb" ghi, tìm nút lưới, gắn `extensionsUsed` + `extensions` rồi đóng lại.
//! Chỉ dùng `xuong_glb::kieu::{tach, dong_goi_lai, GlbTho}`: độc lập với cách bộ "glb" bố trí nút.
//! Đường `BoXuatVrm::xuat` (`mo` → `va_da` → `dong`) không chép BIN ra vùng riêng: chỉ parse JSON, vá da ngay trong
//! byte, rồi ghép lại ngay trên vùng nhớ đó bằng `dong_goi_lai` — trùng byte với `tach` + `GlbTho::dong_goi`.

use super::ten_mo_rong_dung;
use crate::kieu::{LoiXuat, MoRongVrm, TEN_MO_RONG_LO_XO, TEN_MO_RONG_VRM};
use serde_json::{json, Value};
use std::ops::Range;
use xuong_glb::kieu::{dong_goi_lai, tach, GlbTho};
use xuong_xuat::kieu::{DaK, KieuKhop};

fn loi_glb(e: impl std::fmt::Display) -> LoiXuat {
    LoiXuat::Glb(e.to_string())
}

/// Chỉ số nút lưới: nút đầu tiên có khoá `mesh`.
fn nut_luoi(json: &Value) -> Result<u32, LoiXuat> {
    json.get("nodes")
        .and_then(Value::as_array)
        .and_then(|ns| ns.iter().position(|n| n.get("mesh").is_some()))
        .map(|i| i as u32)
        .ok_or_else(|| LoiXuat::Glb("GLB không có nút nào mang mesh".into()))
}

/// Tách GLB và trả kèm chỉ số nút lưới (nút đầu tiên có khoá `mesh`).
pub(super) fn tach_glb(byte: &[u8]) -> Result<(GlbTho, u32), LoiXuat> {
    let glb = tach(byte).map_err(loi_glb)?;
    let nut = nut_luoi(&glb.json)?;
    Ok((glb, nut))
}

/// Gắn phần mở rộng vào JSON gốc của GLB (giữ `extensionsUsed`/`extensions` đã có).
fn chen_mo_rong(json: &mut Value, mr: &MoRongVrm) -> Result<(), LoiXuat> {
    let goc = json.as_object_mut().ok_or_else(|| LoiXuat::Glb("JSON GLB không phải object".into()))?;
    let dung = goc.entry("extensionsUsed").or_insert_with(|| json!([]));
    let ds = dung.as_array_mut().ok_or_else(|| LoiXuat::Glb("extensionsUsed không phải mảng".into()))?;
    for ten in ten_mo_rong_dung(mr) {
        if !ds.iter().any(|v| v.as_str() == Some(ten)) {
            ds.push(json!(ten));
        }
    }
    let ext = goc.entry("extensions").or_insert_with(|| json!({}));
    let o = ext.as_object_mut().ok_or_else(|| LoiXuat::Glb("extensions không phải object".into()))?;
    o.insert(TEN_MO_RONG_VRM.into(), mr.vrmc_vrm.clone());
    if let Some(lx) = &mr.lo_xo {
        o.insert(TEN_MO_RONG_LO_XO.into(), lx.clone());
    }
    Ok(())
}

/// Gắn phần mở rộng vào JSON gốc của GLB rồi đóng lại thành byte.
pub(super) fn gan_mo_rong(mut glb: GlbTho, mr: &MoRongVrm) -> Result<Vec<u8>, LoiXuat> {
    chen_mo_rong(&mut glb.json, mr)?;
    glb.dong_goi().map_err(loi_glb)
}

/// GLB đã mở (không chép BIN): JSON đã parse, khoảng byte dữ liệu chunk BIN trong tệp, nút lưới.
pub(super) struct GlbMo {
    pub json: Value,
    pub bin: Range<usize>,
    pub nut_luoi: u32,
}

/// Mở GLB do bộ "glb" vừa ghi: kiểm magic/phiên bản/độ dài/kiểu chunk như `tach`, parse JSON, ghi nhận vùng BIN.
pub(super) fn mo(byte: &[u8]) -> Result<GlbMo, LoiXuat> {
    let sai = || LoiXuat::Glb("GLB của bộ \"glb\" sai cấu trúc".into());
    let u32_tai = |i: usize| byte.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if u32_tai(0) != Some(0x4654_6C67) || u32_tai(4) != Some(2) || u32_tai(8) != Some(byte.len() as u32) || u32_tai(16) != Some(0x4E4F_534A) {
        return Err(sai());
    }
    let het_js = 20 + u32_tai(12).ok_or_else(sai)? as usize;
    let json: Value = serde_json::from_slice(byte.get(20..het_js).ok_or_else(sai)?).map_err(loi_glb)?;
    let bin = if het_js < byte.len() {
        let dai = u32_tai(het_js).ok_or_else(sai)? as usize;
        if u32_tai(het_js + 4) != Some(0x004E_4942) || het_js + 8 + dai > byte.len() {
            return Err(sai());
        }
        het_js + 8..het_js + 8 + dai
    } else {
        het_js..het_js
    };
    let nut_luoi = nut_luoi(&json)?;
    Ok(GlbMo { json, bin, nut_luoi })
}

/// Khoảng byte (trong tệp) của accessor thuộc tính `ten` của primitive đầu; kiểm đúng `count` và cỡ `so_byte`.
fn vung(g: &GlbMo, ten: &str, count: usize, so_byte: usize) -> Option<Range<usize>> {
    let j = &g.json;
    let acc = &j["accessors"][j["meshes"][0]["primitives"][0]["attributes"][ten].as_u64()? as usize];
    let view = &j["bufferViews"][acc["bufferView"].as_u64()? as usize];
    let off = view["byteOffset"].as_u64().unwrap_or(0) + acc["byteOffset"].as_u64().unwrap_or(0);
    let dau = g.bin.start + off as usize;
    let ok = acc["count"].as_u64() == Some(count as u64) && view["byteLength"].as_u64() == Some(so_byte as u64);
    (ok && dau + so_byte <= g.bin.end).then_some(dau..dau + so_byte)
}

/// Ghi da đã đóng gói (`dak`, K = 4) đè lên JOINTS_0/WEIGHTS_0 (GLB đã ghi bằng da tạm cùng số đỉnh → cùng bố cục,
/// không min/max) ngay trong `byte`; mã hoá như tầng "glb" (`luoi_ghi::ghi_da`): khớp u8/u16, trọng số f32, LE.
pub(super) fn va_da(byte: &mut [u8], g: &GlbMo, dak: &DaK) -> Result<(), LoiXuat> {
    let n = dak.khop.len() / 4;
    if dak.k != 4 || dak.trong_so.len() != n * 4 {
        return Err(LoiXuat::DauVaoSai(format!("vá da VRM: cần K = 4, có K = {}", dak.k)));
    }
    if dak.kieu_khop == KieuKhop::U8 {
        if let Some(&x) = dak.khop.iter().find(|&&x| x > 255) {
            return Err(LoiXuat::DauVaoSai(format!("khớp {x} > 255 với kiểu u8")));
        }
    }
    let co_khop = if dak.kieu_khop == KieuKhop::U8 { 1 } else { 2 };
    let lech = || LoiXuat::Glb("vá da VRM: bố cục JOINTS_0/WEIGHTS_0 không như da tạm".into());
    let vk = vung(g, "JOINTS_0", n, dak.khop.len() * co_khop).ok_or_else(lech)?;
    let vw = vung(g, "WEIGHTS_0", n, dak.trong_so.len() * 4).ok_or_else(lech)?;
    // Ghi thẳng vào byte (không mảng tạm).
    for (o, &x) in byte[vk].chunks_exact_mut(co_khop).zip(&dak.khop) {
        o.copy_from_slice(&x.to_le_bytes()[..co_khop]);
    }
    for (o, &x) in byte[vw].chunks_exact_mut(4).zip(&dak.trong_so) {
        o.copy_from_slice(&x.to_le_bytes());
    }
    Ok(())
}

/// Gắn phần mở rộng vào JSON đã mở rồi ghép với BIN của `byte` thành GLB mới.
/// Dựng ngay trên vùng nhớ của `byte` (`dong_goi_lai`: một lần dời BIN), trùng byte với `dong_goi_byte`.
pub(super) fn dong(byte: Vec<u8>, mut g: GlbMo, mr: &MoRongVrm) -> Result<Vec<u8>, LoiXuat> {
    chen_mo_rong(&mut g.json, mr)?;
    let js = serde_json::to_vec(&g.json).map_err(loi_glb)?;
    dong_goi_lai(byte, &js, g.bin).map_err(loi_glb)
}
