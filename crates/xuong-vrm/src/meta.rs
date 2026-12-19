//! XUAT-3.3 — `VRMC_vrm.meta` (VRM 1.0) từ `MetaVrm`.

use crate::kieu::{LoiXuat, MetaVrm, Value, GIU_CHO};
use serde_json::{json, Map};

/// Dựng object `meta`: name, version?, authors, licenseUrl, avatarPermission, commercialUsage, creditNotation,
/// allowRedistribution, modification, allowExcessivelyViolentUsage, allowExcessivelySexualUsage,
/// allowPoliticalOrReligiousUsage, allowAntisocialOrHateUsage, copyrightInformation?, contactInformation?,
/// references (bỏ khi rỗng), thirdPartyLicenses?, otherLicenseUrl? (`?` = None thì không ghi).
/// Enum ghi bằng `.ten()` của kiểu trong `xuong_xuat::kieu_vrm`.
///
/// Chuỗi tuỳ chọn `Some("")` (chỉ khoảng trắng) cũng bỏ khoá; `references` bỏ phần tử rỗng.
/// Còn giá trị giữ chỗ (`MetaVrm::con_giu_cho`) → VẪN ghi; tầng trên cảnh báo (xem `canh_bao_meta`).
///
/// Lỗi: `name` rỗng, `authors` rỗng hoặc có chuỗi rỗng, `license_url` rỗng → `LoiXuat::DauVaoSai`.
///
/// **XUAT-3.3 — pass:** kiem-vrm nhóm meta 0 lỗi; enum ∈ tập đặc tả; mặc định bảo thủ (chỉ tác giả, phi thương mại).
pub fn meta_json(meta: &MetaVrm) -> Result<Value, LoiXuat> {
    if meta.name.trim().is_empty() {
        return Err(LoiXuat::DauVaoSai("meta.name rỗng".into()));
    }
    if meta.authors.is_empty() || meta.authors.iter().any(|a| a.trim().is_empty()) {
        return Err(LoiXuat::DauVaoSai("meta.authors rỗng hoặc có tên tác giả rỗng".into()));
    }
    if meta.license_url.trim().is_empty() {
        return Err(LoiXuat::DauVaoSai("meta.licenseUrl rỗng".into()));
    }
    let mut m = Map::new();
    m.insert("name".into(), json!(meta.name));
    tuy_chon(&mut m, "version", &meta.version);
    m.insert("authors".into(), json!(meta.authors));
    m.insert("licenseUrl".into(), json!(meta.license_url));
    m.insert("avatarPermission".into(), json!(meta.avatar_permission.ten()));
    m.insert("commercialUsage".into(), json!(meta.commercial_usage.ten()));
    m.insert("creditNotation".into(), json!(meta.credit_notation.ten()));
    m.insert("allowRedistribution".into(), json!(meta.allow_redistribution));
    m.insert("modification".into(), json!(meta.modification.ten()));
    m.insert("allowExcessivelyViolentUsage".into(), json!(meta.allow_excessively_violent_usage));
    m.insert("allowExcessivelySexualUsage".into(), json!(meta.allow_excessively_sexual_usage));
    m.insert("allowPoliticalOrReligiousUsage".into(), json!(meta.allow_political_or_religious_usage));
    m.insert("allowAntisocialOrHateUsage".into(), json!(meta.allow_antisocial_or_hate_usage));
    tuy_chon(&mut m, "copyrightInformation", &meta.copyright_information);
    tuy_chon(&mut m, "contactInformation", &meta.contact_information);
    let refs: Vec<&String> = meta.references.iter().filter(|r| !r.trim().is_empty()).collect();
    if !refs.is_empty() {
        m.insert("references".into(), json!(refs));
    }
    tuy_chon(&mut m, "thirdPartyLicenses", &meta.third_party_licenses);
    tuy_chon(&mut m, "otherLicenseUrl", &meta.other_license_url);
    Ok(Value::Object(m))
}

/// Cảnh báo cho tầng trên (THÊM, XUAT-3.3): tên/tác giả còn giữ chỗ `CHO_NGUOI_DUNG`. Rỗng = không cảnh báo.
pub fn canh_bao_meta(meta: &MetaVrm) -> Vec<String> {
    if meta.con_giu_cho() {
        vec![format!("meta: tên/tác giả còn giá trị giữ chỗ {GIU_CHO} — cần người dùng điền trước khi phát hành")]
    } else {
        Vec::new()
    }
}

fn tuy_chon(m: &mut Map<String, Value>, khoa: &str, v: &Option<String>) {
    if let Some(s) = v.as_deref().filter(|s| !s.trim().is_empty()) {
        m.insert(khoa.into(), json!(s));
    }
}
