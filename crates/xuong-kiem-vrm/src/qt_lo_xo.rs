//! Nhóm quy tắc lò xo (VRMC_springBone 1.0) — mục XUAT-4.5.
//! Đường dẫn gốc: "/extensions/VRMC_springBone/…". Bỏ qua cả nhóm nếu không có extension này
//! (lò xo là tuỳ chọn). Chỉ kiểm đúng các mục dưới đây.
//!
//! Quy tắc → mã:
//! 1. `specVersion` == "1.0" (extension phải là object) → `LxPhienBan`.
//! 2. springs[].joints[].node là nút có thật; `springs`/`joints` phải là mảng, `joints` ≥ 1 phần tử
//!    → `LxJointKhongPhaiNode`.
//! 3. springs[].joints[].hitRadius ≥ 0 (nếu có; phải là số) → `LxHitRadiusAm`.
//! 4. stiffness ≥ 0, gravityPower ≥ 0, dragForce ∈ [0, 1] (nếu có; phải là số); gravityDir (nếu có) là
//!    mảng 3 số → `LxThamSo`.
//! 5. springs[].colliderGroups (nếu có) là mảng chỉ số nhóm có thật → `LxColliderGroupSai`.
//! 6. colliderGroups[].colliders là mảng (≥ 1) chỉ số collider có thật; `colliderGroups` phải là mảng
//!    → `LxColliderSai`.
//! 7. colliders[].node là nút có thật; `colliders` phải là mảng → `LxColliderNode`.
//! 8. colliders[].shape có đúng một trong {sphere, capsule}; radius (nếu có) là số ≥ 0; offset/tail
//!    (nếu có) là mảng 3 số → `LxHinhDang`.
//! 9. Một nút không xuất hiện hai lần trong các chuỗi (khác chuỗi hoặc lặp trong một chuỗi); báo ở lần
//!    xuất hiện sau → `LxNodeHaiChuoi`.
//! 10. springs[].center (nếu có) là nút có thật → `LxCenter`.

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;
use std::collections::HashMap;

const GOC: &str = "/extensions/VRMC_springBone";

/// Bối cảnh kiểm: số nút của tài liệu + nơi đẩy lỗi.
struct Bo<'a> {
    so_nut: usize,
    ra: &'a mut Vec<LoiVrm>,
}

impl Bo<'_> {
    fn bao(&mut self, ma: MaLoi, duong: String, mo_ta: String) {
        self.ra.push(LoiVrm::moi(ma, duong, mo_ta));
    }

    /// `v` là chỉ số nút có thật?
    fn la_nut(&self, v: Option<&Value>) -> bool {
        v.and_then(Value::as_u64).is_some_and(|i| (i as usize) < self.so_nut)
    }

    /// Kiểm một trường chỉ số nút bắt buộc (`bat_buoc`) hoặc tuỳ chọn.
    fn nut(&mut self, cha: &Value, khoa: &str, duong: &str, bat_buoc: bool, ma: MaLoi) {
        let v = cha.get(khoa);
        if v.is_none() && !bat_buoc { return; }
        if !self.la_nut(v) {
            let gt = v.map_or("thiếu".to_string(), Value::to_string);
            self.bao(ma, format!("{duong}/{khoa}"), format!("{khoa} = {gt}, không phải nút có thật (có {} nút)", self.so_nut));
        }
    }
}

/// Mảng tại `khoa` của `cha`: `Ok(None)` nếu thiếu, `Err(())` nếu có mà không phải mảng.
fn mang<'v>(cha: &'v Value, khoa: &str) -> Result<Option<&'v Vec<Value>>, ()> {
    match cha.get(khoa) {
        None => Ok(None),
        Some(Value::Array(a)) => Ok(Some(a)),
        Some(_) => Err(()),
    }
}

/// `v` là mảng đúng 3 số?
fn la_vec3(v: &Value) -> bool {
    v.as_array().is_some_and(|a| a.len() == 3 && a.iter().all(Value::is_number))
}

/// Danh sách mảng con bắt buộc là mảng; sai kiểu → báo `ma` và trả rỗng.
fn mang_hoac_bao<'v>(bo: &mut Bo, cha: &'v Value, khoa: &str, duong: &str, ma: MaLoi) -> &'v [Value] {
    match mang(cha, khoa) {
        Ok(a) => a.map_or(&[][..], |a| a.as_slice()),
        Err(()) => {
            bo.bao(ma, format!("{duong}/{khoa}"), format!("{khoa} không phải mảng"));
            &[]
        }
    }
}

/// Kiểm nhóm lò xo, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let Some(lx) = tl.json.pointer(GOC) else { return };
    let so_nut = tl.json.get("nodes").and_then(Value::as_array).map_or(0, Vec::len);
    let mut bo = Bo { so_nut, ra };
    if !lx.is_object() {
        bo.bao(MaLoi::LxPhienBan, GOC.into(), "VRMC_springBone không phải object".into());
        return;
    }
    if lx.get("specVersion").and_then(Value::as_str) != Some("1.0") {
        let gt = lx.get("specVersion").map_or("thiếu".to_string(), Value::to_string);
        bo.bao(MaLoi::LxPhienBan, format!("{GOC}/specVersion"), format!("specVersion = {gt}, cần \"1.0\""));
    }
    let colliders = mang_hoac_bao(&mut bo, lx, "colliders", GOC, MaLoi::LxColliderNode);
    for (i, c) in colliders.iter().enumerate() {
        kiem_collider(&mut bo, c, &format!("{GOC}/colliders/{i}"));
    }
    let nhom = mang_hoac_bao(&mut bo, lx, "colliderGroups", GOC, MaLoi::LxColliderSai);
    for (i, g) in nhom.iter().enumerate() {
        let d = format!("{GOC}/colliderGroups/{i}");
        kiem_chi_so(&mut bo, g, "colliders", &d, colliders.len(), true, MaLoi::LxColliderSai);
    }
    let springs = mang_hoac_bao(&mut bo, lx, "springs", GOC, MaLoi::LxJointKhongPhaiNode);
    let mut da_gap: HashMap<u64, String> = HashMap::new();
    for (i, s) in springs.iter().enumerate() {
        kiem_spring(&mut bo, s, i, nhom.len(), &mut da_gap);
    }
}

/// Kiểm mảng chỉ số `khoa` của `cha` trỏ vào danh sách dài `dai`. `bat_buoc`: phải có và ≥ 1 phần tử.
fn kiem_chi_so(bo: &mut Bo, cha: &Value, khoa: &str, duong: &str, dai: usize, bat_buoc: bool, ma: MaLoi) {
    let a = match mang(cha, khoa) {
        Ok(Some(a)) if !(bat_buoc && a.is_empty()) => a,
        Ok(None) if !bat_buoc => return,
        _ => return bo.bao(ma, format!("{duong}/{khoa}"), format!("{khoa} thiếu, rỗng hoặc không phải mảng")),
    };
    for (j, v) in a.iter().enumerate() {
        if !v.as_u64().is_some_and(|k| (k as usize) < dai) {
            bo.bao(ma, format!("{duong}/{khoa}/{j}"), format!("chỉ số {v} không có (chỉ có {dai} phần tử)"));
        }
    }
}

/// Quy tắc 7 + 8 cho một collider.
fn kiem_collider(bo: &mut Bo, c: &Value, d: &str) {
    bo.nut(c, "node", d, true, MaLoi::LxColliderNode);
    let ds = format!("{d}/shape");
    let Some(shape) = c.get("shape").and_then(Value::as_object) else {
        return bo.bao(MaLoi::LxHinhDang, ds, "shape thiếu hoặc không phải object".into());
    };
    let co: Vec<&str> = ["sphere", "capsule"].into_iter().filter(|k| shape.contains_key(*k)).collect();
    if co.len() != 1 {
        return bo.bao(MaLoi::LxHinhDang, ds, format!("shape có {} trong {{sphere, capsule}}, cần đúng 1", co.len()));
    }
    let k = co[0];
    let dh = format!("{ds}/{k}");
    let Some(h) = shape[k].as_object() else {
        return bo.bao(MaLoi::LxHinhDang, dh, format!("{k} không phải object"));
    };
    if let Some(r) = h.get("radius") {
        if !r.as_f64().is_some_and(|r| r >= 0.0) {
            bo.bao(MaLoi::LxHinhDang, format!("{dh}/radius"), format!("radius = {r}, cần số ≥ 0"));
        }
    }
    let truong: &[&str] = if k == "capsule" { &["offset", "tail"] } else { &["offset"] };
    for t in truong {
        if h.get(*t).is_some_and(|v| !la_vec3(v)) {
            bo.bao(MaLoi::LxHinhDang, format!("{dh}/{t}"), format!("{t} không phải mảng 3 số"));
        }
    }
}

/// Quy tắc 2, 3, 4, 5, 9, 10 cho một chuỗi lò xo.
fn kiem_spring(bo: &mut Bo, s: &Value, i: usize, so_nhom: usize, da_gap: &mut HashMap<u64, String>) {
    let d = format!("{GOC}/springs/{i}");
    bo.nut(s, "center", &d, false, MaLoi::LxCenter);
    kiem_chi_so(bo, s, "colliderGroups", &d, so_nhom, false, MaLoi::LxColliderGroupSai);
    let joints = match mang(s, "joints") {
        Ok(Some(a)) if !a.is_empty() => a,
        _ => return bo.bao(MaLoi::LxJointKhongPhaiNode, format!("{d}/joints"), "joints thiếu, rỗng hoặc không phải mảng".into()),
    };
    for (j, kh) in joints.iter().enumerate() {
        let dj = format!("{d}/joints/{j}");
        bo.nut(kh, "node", &dj, true, MaLoi::LxJointKhongPhaiNode);
        if let Some(n) = kh.get("node").and_then(Value::as_u64).filter(|&n| (n as usize) < bo.so_nut) {
            if let Some(truoc) = da_gap.get(&n) {
                let mt = format!("nút {n} đã nằm ở {truoc}");
                bo.bao(MaLoi::LxNodeHaiChuoi, format!("{dj}/node"), mt);
            } else {
                da_gap.insert(n, format!("{dj}/node"));
            }
        }
        kiem_tham_so(bo, kh, &dj);
    }
}

/// Quy tắc 3 + 4 cho một khớp.
fn kiem_tham_so(bo: &mut Bo, kh: &Value, dj: &str) {
    let cac: [(&str, MaLoi, f64, f64); 4] = [
        ("hitRadius", MaLoi::LxHitRadiusAm, 0.0, f64::INFINITY),
        ("stiffness", MaLoi::LxThamSo, 0.0, f64::INFINITY),
        ("gravityPower", MaLoi::LxThamSo, 0.0, f64::INFINITY),
        ("dragForce", MaLoi::LxThamSo, 0.0, 1.0),
    ];
    for (khoa, ma, lo, hi) in cac {
        if let Some(v) = kh.get(khoa) {
            if !v.as_f64().is_some_and(|x| x >= lo && x <= hi) {
                bo.bao(ma, format!("{dj}/{khoa}"), format!("{khoa} = {v}, cần số trong [{lo}, {hi}]"));
            }
        }
    }
    if kh.get("gravityDir").is_some_and(|v| !la_vec3(v)) {
        bo.bao(MaLoi::LxThamSo, format!("{dj}/gravityDir"), "gravityDir không phải mảng 3 số".into());
    }
}
