//! Kiểm chỉ số trên JSON THÔ trước khi giao cho crate gltf, và kiểm hợp lệ của crate gltf (trừ một ngoại lệ).
//! Lý do: gltf-json 1.4.1 có chỗ KHÔNG validate (`animations[].channels[].target.node/path`) hoặc đánh chỉ số
//! không kiểm (`accessors[POSITION]`), mà các hàm truy cập (`Target::node()`, `property()`...) lại `unwrap` →
//! panic trên file hỏng. Mọi chỉ số ở đây phải < độ dài mảng đích, nếu không → `Err`, không panic.
use crate::kieu::{LoiGlb, Value};
use gltf::json::validation::{Error as LoiKiem, Validate};

/// Tên `target.path` hợp lệ của glTF 2.0.
const DUONG_HOP_LE: [&str; 4] = ["translation", "rotation", "scale", "weights"];

/// Số phần tử của mảng `khoa` ở gốc JSON (không có/không phải mảng → 0).
fn dai(j: &Value, khoa: &str) -> usize {
    j[khoa].as_array().map_or(0, Vec::len)
}

/// Mảng con `khoa` của `v` (không có → rỗng).
fn mang<'a>(v: &'a Value, khoa: &str) -> &'a [Value] {
    v[khoa].as_array().map_or(&[], Vec::as_slice)
}

/// Số nguyên `v` (nếu là số nguyên không âm) phải < `gioi`. Kiểu khác để serde/gltf tự báo lỗi.
fn kt(v: &Value, gioi: usize, cho: impl Fn() -> String) -> Result<(), LoiGlb> {
    match v.as_u64() {
        Some(i) if i >= gioi as u64 => Err(LoiGlb::DauVaoSai(format!("{} = {i}, mảng đích chỉ có {gioi} phần tử", cho()))),
        _ => Ok(()),
    }
}

/// Mọi phần tử của mảng `v[khoa]` phải < `gioi`.
fn kt_ds(v: &Value, khoa: &str, gioi: usize, cho: impl Fn() -> String) -> Result<(), LoiGlb> {
    mang(v, khoa).iter().try_for_each(|x| kt(x, gioi, || format!("{}.{khoa}[]", cho())))
}

/// Mọi giá trị của đối tượng `v` (thuộc tính đỉnh, nút gạt) là chỉ số accessor.
fn kt_thuoc_tinh(v: &Value, so_acc: usize, cho: impl Fn() -> String) -> Result<(), LoiGlb> {
    v.as_object().into_iter().flat_map(|o| o.iter()).try_for_each(|(k, x)| kt(x, so_acc, || format!("{}.{k}", cho())))
}

fn kiem_luoi(j: &Value, so_acc: usize) -> Result<(), LoiGlb> {
    let so_vl = dai(j, "materials");
    for (m, luoi) in mang(j, "meshes").iter().enumerate() {
        for (p, pri) in mang(luoi, "primitives").iter().enumerate() {
            let cho = || format!("meshes[{m}].primitives[{p}]");
            kt_thuoc_tinh(&pri["attributes"], so_acc, || format!("{}.attributes", cho()))?;
            kt(&pri["indices"], so_acc, || format!("{}.indices", cho()))?;
            kt(&pri["material"], so_vl, || format!("{}.material", cho()))?;
            for (t, nut_gat) in mang(pri, "targets").iter().enumerate() {
                kt_thuoc_tinh(nut_gat, so_acc, || format!("{}.targets[{t}]", cho()))?;
            }
        }
    }
    Ok(())
}

fn kiem_hoat_anh(j: &Value, so_nut: usize, so_acc: usize) -> Result<(), LoiGlb> {
    for (a, hoat) in mang(j, "animations").iter().enumerate() {
        let so_mau = mang(hoat, "samplers").len();
        for (s, mau) in mang(hoat, "samplers").iter().enumerate() {
            kt(&mau["input"], so_acc, || format!("animations[{a}].samplers[{s}].input"))?;
            kt(&mau["output"], so_acc, || format!("animations[{a}].samplers[{s}].output"))?;
        }
        for (c, kenh) in mang(hoat, "channels").iter().enumerate() {
            let cho = || format!("animations[{a}].channels[{c}]");
            kt(&kenh["sampler"], so_mau, || format!("{}.sampler", cho()))?;
            kt(&kenh["target"]["node"], so_nut, || format!("{}.target.node", cho()))?;
            if let Some(p) = kenh["target"]["path"].as_str().filter(|p| !DUONG_HOP_LE.contains(p)) {
                return Err(LoiGlb::DauVaoSai(format!("{}.target.path = '{p}' không hợp lệ", cho())));
            }
        }
    }
    Ok(())
}

fn kiem_view_va_acc(j: &Value, so_view: usize, so_buf: usize) -> Result<(), LoiGlb> {
    for (i, v) in mang(j, "bufferViews").iter().enumerate() {
        kt(&v["buffer"], so_buf, || format!("bufferViews[{i}].buffer"))?;
    }
    for (i, a) in mang(j, "accessors").iter().enumerate() {
        kt(&a["bufferView"], so_view, || format!("accessors[{i}].bufferView"))?;
        for k in ["indices", "values"] {
            kt(&a["sparse"][k]["bufferView"], so_view, || format!("accessors[{i}].sparse.{k}.bufferView"))?;
        }
    }
    for (i, a) in mang(j, "images").iter().enumerate() {
        kt(&a["bufferView"], so_view, || format!("images[{i}].bufferView"))?;
    }
    Ok(())
}

/// Kiểm chỉ số của cả tệp trên JSON thô: lưới, nút, skin, scene, hoạt ảnh, texture, view, accessor.
pub(super) fn kiem_chi_so(j: &Value) -> Result<(), LoiGlb> {
    let (so_nut, so_acc) = (dai(j, "nodes"), dai(j, "accessors"));
    kiem_luoi(j, so_acc)?;
    kiem_hoat_anh(j, so_nut, so_acc)?;
    kiem_view_va_acc(j, dai(j, "bufferViews"), dai(j, "buffers"))?;
    for (i, n) in mang(j, "nodes").iter().enumerate() {
        kt(&n["mesh"], dai(j, "meshes"), || format!("nodes[{i}].mesh"))?;
        kt(&n["skin"], dai(j, "skins"), || format!("nodes[{i}].skin"))?;
        kt_ds(n, "children", so_nut, || format!("nodes[{i}]"))?;
    }
    for (i, s) in mang(j, "skins").iter().enumerate() {
        kt_ds(s, "joints", so_nut, || format!("skins[{i}]"))?;
        kt(&s["skeleton"], so_nut, || format!("skins[{i}].skeleton"))?;
        kt(&s["inverseBindMatrices"], so_acc, || format!("skins[{i}].inverseBindMatrices"))?;
    }
    for (i, s) in mang(j, "scenes").iter().enumerate() {
        kt_ds(s, "nodes", so_nut, || format!("scenes[{i}]"))?;
    }
    kt(&j["scene"], dai(j, "scenes"), || "scene".into())?;
    for (i, t) in mang(j, "textures").iter().enumerate() {
        kt(&t["source"], dai(j, "images"), || format!("textures[{i}].source"))?;
        kt(&t["sampler"], dai(j, "samplers"), || format!("textures[{i}].sampler"))?;
    }
    Ok(())
}

/// Validate của crate gltf (đã kiểm chỉ số ở mọi chỗ nó kiểm được), BỎ QUA đúng một lỗi: accessor không có
/// bufferView và không sparse (hợp lệ theo glTF = toàn 0; gltf-json lại báo `Missing`).
pub(super) fn kiem_gltf(tai_lieu: &gltf::Document) -> Result<(), LoiGlb> {
    let goc = tai_lieu.as_json();
    let mut loi: Vec<String> = Vec::new();
    goc.validate(goc, gltf::json::Path::new, &mut |duong, e| {
        let d = duong().to_string();
        let acc_khong_view = matches!(e, LoiKiem::Missing) && d.starts_with("accessors[") && d.ends_with("].bufferView");
        if !acc_khong_view {
            loi.push(format!("{d}: {e}"));
        }
    });
    if loi.is_empty() {
        return Ok(());
    }
    loi.truncate(5);
    Err(LoiGlb::Doc(format!("invalid glTF: {}", loi.join("; "))))
}
