//! Nhóm quy tắc meta (VRMC_vrm gốc + VRMC_vrm.meta) — mục XUAT-4.4.
//!
//! Quy tắc đã cài:
//! 1. Có `extensions.VRMC_vrm` (object) VÀ "VRMC_vrm" nằm trong `extensionsUsed` → `MetaThieuVrm`
//!    (thiếu object → dừng cả nhóm; chỉ thiếu khai báo → báo ở "/extensionsUsed" rồi kiểm tiếp).
//! 2. `VRMC_vrm.specVersion` == "1.0" → `MetaPhienBan` (thiếu / sai kiểu / giá trị khác đều là mã này).
//! 3. meta là object, có `name`, `authors` (≥ 1 phần tử), `licenseUrl` → `MetaThieuTruong`.
//!    Có mặt nhưng sai kiểu (name không phải chuỗi, authors không phải mảng chuỗi…) → `MetaKieuSai`.
//! 4. Enum avatarPermission / commercialUsage / creditNotation / modification: chuỗi ngoài danh sách →
//!    `MetaEnumSai`; không phải chuỗi → `MetaKieuSai`. Vắng mặt thì hợp lệ (đặc tả có giá trị mặc định).
//! 5. Kiểu: allow* là bool; version/copyrightInformation/contactInformation/thirdPartyLicenses/otherLicenseUrl
//!    là chuỗi; references là mảng chuỗi → `MetaKieuSai`.
//! 6. `thumbnailImage` (nếu có) là số nguyên ≥ 0 và < số phần tử `images` → `MetaAnhDaiDien`.
//! Đường dẫn: "/extensions/VRMC_vrm/meta/<truong>" (phần tử mảng thêm "/<i>").

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;

const GOC: &str = "/extensions/VRMC_vrm";
const META: &str = "/extensions/VRMC_vrm/meta";

/// (tên trường enum, các giá trị hợp lệ).
const ENUM: [(&str, &[&str]); 4] = [
    ("avatarPermission", &["onlyAuthor", "onlySeparatelyLicensedPerson", "everyone"]),
    ("commercialUsage", &["personalNonProfit", "personalProfit", "corporation"]),
    ("creditNotation", &["required", "unnecessary"]),
    ("modification", &["prohibited", "allowModification", "allowModificationRedistribution"]),
];

const TRUONG_BOOL: [&str; 5] = [
    "allowExcessivelyViolentUsage", "allowExcessivelySexualUsage", "allowPoliticalOrReligiousUsage",
    "allowAntisocialOrHateUsage", "allowRedistribution",
];

const TRUONG_CHUOI: [&str; 5] =
    ["version", "copyrightInformation", "contactInformation", "thirdPartyLicenses", "otherLicenseUrl"];

fn bao(ra: &mut Vec<LoiVrm>, ma: MaLoi, dd: String, mt: String) {
    ra.push(LoiVrm::moi(ma, dd, mt));
}

/// Tên kiểu JSON để ghi vào mô tả lỗi.
fn ten_kieu(v: &Value) -> &'static str {
    match v {
        Value::Null => "null", Value::Bool(_) => "bool", Value::Number(_) => "số",
        Value::String(_) => "chuỗi", Value::Array(_) => "mảng", Value::Object(_) => "object",
    }
}

/// Kiểm nhóm meta, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let j = &tl.json;
    let Some(vrm) = j.pointer(GOC).filter(|v| v.is_object()) else {
        bao(ra, MaLoi::MetaThieuVrm, GOC.into(), "thiếu extensions.VRMC_vrm (object)".into());
        return;
    };
    let khai = j.get("extensionsUsed").and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some("VRMC_vrm")));
    if !khai {
        bao(ra, MaLoi::MetaThieuVrm, "/extensionsUsed".into(), "\"VRMC_vrm\" không nằm trong extensionsUsed".into());
    }
    match vrm.get("specVersion") {
        Some(Value::String(s)) if s == "1.0" => {}
        khac => bao(ra, MaLoi::MetaPhienBan, format!("{GOC}/specVersion"),
                    format!("specVersion phải là \"1.0\", gặp {}", khac.map_or("(thiếu)".into(), |v| v.to_string()))),
    }
    match vrm.get("meta") {
        Some(Value::Object(_)) => kiem_meta(tl, &vrm["meta"], ra),
        Some(v) => bao(ra, MaLoi::MetaKieuSai, META.into(), format!("meta phải là object, gặp {}", ten_kieu(v))),
        None => bao(ra, MaLoi::MetaThieuTruong, META.into(), "thiếu VRMC_vrm.meta".into()),
    }
}

/// Kiểm các trường của object meta.
fn kiem_meta(tl: &TaiLieu, m: &Value, ra: &mut Vec<LoiVrm>) {
    for k in ["name", "licenseUrl"] {
        match m.get(k) {
            None => bao(ra, MaLoi::MetaThieuTruong, format!("{META}/{k}"), format!("thiếu trường bắt buộc {k}")),
            Some(v) if !v.is_string() => bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}"),
                                             format!("{k} phải là chuỗi, gặp {}", ten_kieu(v))),
            _ => {}
        }
    }
    match m.get("authors") {
        None => bao(ra, MaLoi::MetaThieuTruong, format!("{META}/authors"), "thiếu trường bắt buộc authors".into()),
        Some(Value::Array(a)) if a.is_empty() => bao(ra, MaLoi::MetaThieuTruong, format!("{META}/authors"),
                                                     "authors phải có ít nhất 1 tác giả".into()),
        Some(v) => mang_chuoi(v, "authors", ra),
    }
    for (k, hop_le) in ENUM {
        match m.get(k) {
            None => {}
            Some(Value::String(s)) if hop_le.contains(&s.as_str()) => {}
            Some(Value::String(s)) => bao(ra, MaLoi::MetaEnumSai, format!("{META}/{k}"),
                                          format!("{k} = \"{s}\" không thuộc {hop_le:?}")),
            Some(v) => bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}"), format!("{k} phải là chuỗi, gặp {}", ten_kieu(v))),
        }
    }
    for k in TRUONG_BOOL {
        if let Some(v) = m.get(k).filter(|v| !v.is_boolean()) {
            bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}"), format!("{k} phải là bool, gặp {}", ten_kieu(v)));
        }
    }
    for k in TRUONG_CHUOI {
        if let Some(v) = m.get(k).filter(|v| !v.is_string()) {
            bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}"), format!("{k} phải là chuỗi, gặp {}", ten_kieu(v)));
        }
    }
    if let Some(v) = m.get("references") { mang_chuoi(v, "references", ra); }
    if let Some(v) = m.get("thumbnailImage") { kiem_anh(tl, v, ra); }
}

/// `v` phải là mảng mà mọi phần tử là chuỗi → `MetaKieuSai` (trỏ tới phần tử sai đầu tiên).
fn mang_chuoi(v: &Value, k: &str, ra: &mut Vec<LoiVrm>) {
    let Some(a) = v.as_array() else {
        bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}"), format!("{k} phải là mảng chuỗi, gặp {}", ten_kieu(v)));
        return;
    };
    if let Some((i, x)) = a.iter().enumerate().find(|(_, x)| !x.is_string()) {
        bao(ra, MaLoi::MetaKieuSai, format!("{META}/{k}/{i}"), format!("{k}[{i}] phải là chuỗi, gặp {}", ten_kieu(x)));
    }
}

/// thumbnailImage phải là chỉ số ảnh có thật trong `images`.
fn kiem_anh(tl: &TaiLieu, v: &Value, ra: &mut Vec<LoiVrm>) {
    let so_anh = tl.json.get("images").and_then(Value::as_array).map_or(0, Vec::len);
    let hop_le = v.as_u64().is_some_and(|i| (i as usize) < so_anh);
    if !hop_le {
        bao(ra, MaLoi::MetaAnhDaiDien, format!("{META}/thumbnailImage"),
            format!("thumbnailImage = {v} không phải chỉ số ảnh có thật (có {so_anh} ảnh)"));
    }
}
