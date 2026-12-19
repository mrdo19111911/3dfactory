//! XUAT-3.5 — phần mở rộng `VRMC_springBone` 1.0 từ kiểu lõi `ChuoiLoXo` + `BoVaCham`.
//!
//! Hệ toạ độ (không cần đổi trục): nút xương glTF có TRS = `nghi_cha⁻¹ · nghi` (xuong-xuat `cay_nut`), nên hệ cục
//! bộ của nút = "hệ xương" của lõi. Vì vậy `Cau::tam`, `VienNang::a/b` (hệ xương, mét) ghi thẳng thành
//! `offset`/`tail` (VRM: hệ cục bộ của node, mét). `KhopLoXo::huong_trong` ở hệ glTF thế giới = hệ mô hình của
//! VRM (`gravityDir`), chỉ chuẩn hoá (f64; vector 0 → (0, −1, 0)).

use crate::kieu::{BoKhung, BoVaCham, ChuoiLoXo, LoiXuat, Value, PHIEN_BAN_DAC_TA};
use glam::Vec3;
use serde_json::{json, Map};
use std::collections::HashMap;
use xuong_kieu::kieu::{HinhVaCham, KhopLoXo};

/// Dựng object `VRMC_springBone` đầy đủ: `specVersion` = `PHIEN_BAN_DAC_TA`, `colliders` (mỗi `HinhVaCham` →
/// `{"node", "shape": {"sphere": {offset, radius}} | {"capsule": {offset, radius, tail}}}`), `colliderGroups`
/// (`{"name", "colliders": [..]}`), `springs` (`{"joints": [{node, hitRadius, stiffness, gravityPower, gravityDir,
/// dragForce}], "colliderGroups": [..], "center"?}`). Chỉ số nút = chỉ số xương.
///
/// Lỗi (`LoiXuat::DauVaoSai`): chuỗi rỗng; nhóm va chạm/collider trỏ ngoài; r < 0 hoặc NaN; một xương ở 2 chuỗi.
///
/// Không có chuỗi nào (`chuoi` rỗng) → `Ok(Value::Null)`: tầng ráp bỏ hẳn phần mở rộng (`MoRongVrm::lo_xo = None`).
/// Bản này không có khung nên KHÔNG kiểm nút trong phạm vi và cha–con liền nhau: dùng `lo_xo_json_khung` khi có khung.
///
/// **XUAT-3.5 — pass:** số chuỗi/collider = đầu vào; kiem-vrm nhóm lò xo 0 lỗi.
pub fn lo_xo_json(chuoi: &[ChuoiLoXo], va_cham: &BoVaCham) -> Result<Value, LoiXuat> {
    dung(chuoi, va_cham, None)
}

/// (THÊM, XUAT-3.5) Như `lo_xo_json`, kiểm thêm theo khung: mọi node (khớp, collider, center) < số xương; khớp
/// sau là con trực tiếp của khớp trước (`xuong[k].cha == Some(k−1)`); `name` chuỗi = tên xương khớp đầu.
pub fn lo_xo_json_khung(chuoi: &[ChuoiLoXo], va_cham: &BoVaCham, khung: &BoKhung) -> Result<Value, LoiXuat> {
    dung(chuoi, va_cham, Some(khung))
}

fn loi<T>(s: String) -> Result<T, LoiXuat> {
    Err(LoiXuat::DauVaoSai(format!("VRMC_springBone: {s}")))
}

/// Số f32 → JSON theo dạng thập phân ngắn nhất của f32 (0.02 chứ không phải 0.019999999552965164).
fn so(x: f32) -> Value {
    json!(x.to_string().parse::<f64>().unwrap_or(f64::from(x)))
}

fn vec3(v: Vec3) -> Value {
    json!([so(v.x), so(v.y), so(v.z)])
}

fn huu_han(v: Vec3, ten: &str) -> Result<(), LoiXuat> {
    if v.is_finite() { Ok(()) } else { loi(format!("{ten} không hữu hạn: {v:?}")) }
}

/// Số không âm và hữu hạn (bán kính, độ cứng…); `tran` = cận trên tuỳ chọn.
fn khong_am(x: f32, ten: &str, tran: Option<f32>) -> Result<(), LoiXuat> {
    let qua = tran.is_some_and(|t| x > t);
    if x.is_finite() && x >= 0.0 && !qua { Ok(()) } else { loi(format!("{ten} = {x} ngoài miền hợp lệ")) }
}

fn kiem_nut(nut: usize, khung: Option<&BoKhung>, ten: &str) -> Result<(), LoiXuat> {
    match khung {
        Some(k) if nut >= k.so_xuong() => loi(format!("{ten} trỏ xương {nut} ≥ số xương {}", k.so_xuong())),
        _ => Ok(()),
    }
}

/// Chuẩn hoá hướng trọng lực (tính f64); vector 0 → (0, −1, 0).
fn huong_chuan(h: Vec3) -> Result<Value, LoiXuat> {
    huu_han(h, "gravityDir")?;
    let d = h.as_dvec3();
    let n = d.length();
    if n < 1e-12 {
        return Ok(json!([0.0, -1.0, 0.0]));
    }
    let u = (d / n).as_vec3();
    Ok(vec3(u))
}

fn collider(h: &HinhVaCham, khung: Option<&BoKhung>) -> Result<Value, LoiXuat> {
    let (nut, shape) = match h {
        HinhVaCham::Cau(c) => {
            huu_han(c.tam, "offset cầu")?;
            khong_am(c.r, "radius cầu", None)?;
            (c.xuong, json!({ "sphere": { "offset": vec3(c.tam), "radius": so(c.r) } }))
        }
        HinhVaCham::VienNang(v) => {
            huu_han(v.a, "offset viên nang")?;
            huu_han(v.b, "tail viên nang")?;
            khong_am(v.r, "radius viên nang", None)?;
            (v.xuong, json!({ "capsule": { "offset": vec3(v.a), "radius": so(v.r), "tail": vec3(v.b) } }))
        }
    };
    kiem_nut(nut as usize, khung, "collider")?;
    Ok(json!({ "node": nut, "shape": shape }))
}

fn nhom_json(va_cham: &BoVaCham) -> Result<Vec<Value>, LoiXuat> {
    let n = va_cham.hinh.len();
    let mut ds = Vec::with_capacity(va_cham.nhom.len());
    for (ten, cs) in &va_cham.nhom {
        // Đặc tả: colliderGroup.colliders có minItems 1.
        if cs.is_empty() {
            return loi(format!("nhóm va chạm \"{ten}\" rỗng"));
        }
        if let Some(c) = cs.iter().find(|&&c| c as usize >= n) {
            return loi(format!("nhóm \"{ten}\" trỏ collider {c} ≥ {n}"));
        }
        ds.push(json!({ "name": ten, "colliders": cs }));
    }
    Ok(ds)
}

fn khop_json(k: &KhopLoXo) -> Result<Value, LoiXuat> {
    khong_am(k.r_cham, "hitRadius", None)?;
    khong_am(k.cung, "stiffness", None)?;
    khong_am(k.luc_trong, "gravityPower", None)?;
    khong_am(k.can, "dragForce", Some(1.0))?;
    Ok(json!({
        "node": k.xuong, "hitRadius": so(k.r_cham), "stiffness": so(k.cung), "gravityPower": so(k.luc_trong),
        "gravityDir": huong_chuan(k.huong_trong)?, "dragForce": so(k.can),
    }))
}

/// Một `springs[i]`; `da_dung[x]` = chuỗi đã chiếm xương x (bắt trùng giữa các chuỗi và trong một chuỗi).
fn spring_json(
    i: usize, c: &ChuoiLoXo, so_nhom: usize, khung: Option<&BoKhung>, da_dung: &mut HashMap<usize, usize>,
) -> Result<Value, LoiXuat> {
    if c.khop.is_empty() {
        return loi(format!("chuỗi {i} không có khớp"));
    }
    let mut joints = Vec::with_capacity(c.khop.len());
    for (j, k) in c.khop.iter().enumerate() {
        kiem_nut(k.xuong, khung, "khớp")?;
        if let Some(cu) = da_dung.insert(k.xuong, i) {
            return loi(format!("xương {} ở cả chuỗi {cu} và chuỗi {i}", k.xuong));
        }
        if let (Some(kh), Some(truoc)) = (khung, j.checked_sub(1).map(|t| c.khop[t].xuong)) {
            if kh.xuong[k.xuong].cha != Some(truoc) {
                return loi(format!("chuỗi {i}: xương {} không là con trực tiếp của {truoc}", k.xuong));
            }
        }
        joints.push(khop_json(k)?);
    }
    if let Some(g) = c.nhom_va_cham.iter().find(|&&g| g as usize >= so_nhom) {
        return loi(format!("chuỗi {i} trỏ nhóm va chạm {g} ≥ {so_nhom}"));
    }
    let dau = c.khop[0].xuong;
    let ten = khung.map_or_else(|| format!("chuoi_{i}"), |kh| kh.xuong[dau].ten.clone());
    let mut m = Map::new();
    m.insert("name".into(), json!(ten));
    m.insert("joints".into(), Value::Array(joints));
    if !c.nhom_va_cham.is_empty() {
        m.insert("colliderGroups".into(), json!(c.nhom_va_cham));
    }
    if let Some(t) = c.tam {
        kiem_nut(t, khung, "center")?;
        m.insert("center".into(), json!(t));
    }
    Ok(Value::Object(m))
}

fn dung(chuoi: &[ChuoiLoXo], va_cham: &BoVaCham, khung: Option<&BoKhung>) -> Result<Value, LoiXuat> {
    if chuoi.is_empty() {
        return Ok(Value::Null);
    }
    let colliders = va_cham.hinh.iter().map(|h| collider(h, khung)).collect::<Result<Vec<_>, _>>()?;
    let nhom = nhom_json(va_cham)?;
    let mut da_dung = HashMap::new();
    let springs = chuoi
        .iter()
        .enumerate()
        .map(|(i, c)| spring_json(i, c, nhom.len(), khung, &mut da_dung))
        .collect::<Result<Vec<_>, _>>()?;
    let mut m = Map::new();
    m.insert("specVersion".into(), json!(PHIEN_BAN_DAC_TA));
    if !colliders.is_empty() {
        m.insert("colliders".into(), Value::Array(colliders));
    }
    if !nhom.is_empty() {
        m.insert("colliderGroups".into(), Value::Array(nhom));
    }
    m.insert("springs".into(), Value::Array(springs));
    Ok(Value::Object(m))
}
