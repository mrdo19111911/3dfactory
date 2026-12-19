//! Kiểm chỉ số glTF (mã GltfChiSo): scene/nút/da/hoạt ảnh và lưới/accessor/bufferView/texture/ảnh/vật liệu.

use super::{bao, esc, mang};
use crate::kieu::{LoiVrm, MaLoi};
use serde_json::Value;

const KET_CAU_VL: [&str; 5] = ["/pbrMetallicRoughness/baseColorTexture", "/pbrMetallicRoughness/metallicRoughnessTexture",
    "/normalTexture", "/occlusionTexture", "/emissiveTexture"];


/// `v[k]` (nếu có; `bat_buoc` = thiếu cũng sai) phải là chỉ số < n.
fn cs(ra: &mut Vec<LoiVrm>, v: &Value, k: &str, dd: &str, n: usize, bat_buoc: bool) {
    cs_gt(ra, v.get(k), format!("{dd}/{}", esc(k)), n, bat_buoc);
}
fn cs_gt(ra: &mut Vec<LoiVrm>, x: Option<&Value>, dd: String, n: usize, bat_buoc: bool) {
    match x {
        None if bat_buoc => bao(ra, MaLoi::GltfChiSo, dd, "thiếu chỉ số bắt buộc".into()),
        Some(x) if !x.as_u64().is_some_and(|i| i < n as u64) =>
            bao(ra, MaLoi::GltfChiSo, dd, format!("{x} không phải chỉ số trong [0, {n})")),
        _ => {}
    }
}

/// `v[k]` (nếu có) phải là mảng chỉ số < n.
fn ds_cs(ra: &mut Vec<LoiVrm>, v: &Value, k: &str, dd: &str, n: usize) {
    match v.get(k) {
        Some(Value::Array(ds)) => ds.iter().enumerate().for_each(|(i, x)| cs_gt(ra, Some(x), format!("{dd}/{k}/{i}"), n, true)),
        Some(x) => bao(ra, MaLoi::GltfChiSo, format!("{dd}/{k}"), format!("{x} không phải mảng chỉ số")),
        None => {}
    }
}

/// Chỉ số của cảnh, nút, da, hoạt ảnh.
pub(super) fn chi_so_nut(j: &Value, ra: &mut Vec<LoiVrm>) {
    let n = |k: &str| mang(j, k).len();
    let (nut, acc) = (n("nodes"), n("accessors"));
    cs(ra, j, "scene", "", n("scenes"), false);
    for (i, s) in mang(j, "scenes").iter().enumerate() { ds_cs(ra, s, "nodes", &format!("/scenes/{i}"), nut); }
    for (i, x) in mang(j, "nodes").iter().enumerate() {
        let dd = format!("/nodes/{i}");
        cs(ra, x, "mesh", &dd, n("meshes"), false);
        cs(ra, x, "skin", &dd, n("skins"), false);
        cs(ra, x, "camera", &dd, n("cameras"), false);
        ds_cs(ra, x, "children", &dd, nut);
    }
    for (i, s) in mang(j, "skins").iter().enumerate() {
        let dd = format!("/skins/{i}");
        if s.get("joints").is_none() { bao(ra, MaLoi::GltfChiSo, format!("{dd}/joints"), "thiếu joints".into()); }
        ds_cs(ra, s, "joints", &dd, nut);
        cs(ra, s, "inverseBindMatrices", &dd, acc, false);
        cs(ra, s, "skeleton", &dd, nut, false);
    }
    for (ia, a) in mang(j, "animations").iter().enumerate() {
        let sam = mang(a, "samplers");
        for (is, s) in sam.iter().enumerate() {
            let dd = format!("/animations/{ia}/samplers/{is}");
            cs(ra, s, "input", &dd, acc, true);
            cs(ra, s, "output", &dd, acc, true);
        }
        for (ic, c) in mang(a, "channels").iter().enumerate() {
            let dd = format!("/animations/{ia}/channels/{ic}");
            cs(ra, c, "sampler", &dd, sam.len(), true);
            if let Some(t) = c.get("target") { cs(ra, t, "node", &format!("{dd}/target"), nut, false); }
        }
    }
}

/// Chỉ số của lưới, accessor, bufferView, texture, ảnh, vật liệu.
pub(super) fn chi_so_du_lieu(j: &Value, ra: &mut Vec<LoiVrm>) {
    let n = |k: &str| mang(j, k).len();
    let (acc, view, tex) = (n("accessors"), n("bufferViews"), n("textures"));
    for (im, m) in mang(j, "meshes").iter().enumerate() {
        for (ip, p) in mang(m, "primitives").iter().enumerate() {
            let dd = format!("/meshes/{im}/primitives/{ip}");
            cs(ra, p, "indices", &dd, acc, false);
            cs(ra, p, "material", &dd, n("materials"), false);
            let tt = mang(p, "targets").iter().enumerate().map(|(it, o)| (o, format!("{dd}/targets/{it}")));
            for (o, d) in p.get("attributes").map(|o| (o, format!("{dd}/attributes"))).into_iter().chain(tt) {
                o.as_object().into_iter().flat_map(|m| m.keys()).for_each(|k| cs(ra, o, k, &d, acc, true));
            }
        }
    }
    for (i, a) in mang(j, "accessors").iter().enumerate() {
        let dd = format!("/accessors/{i}");
        cs(ra, a, "bufferView", &dd, view, false);
        let sp = a.get("sparse");
        for (ph, o) in ["indices", "values"].iter().filter_map(|ph| Some((ph, sp?.get(ph)?))) {
            cs(ra, o, "bufferView", &format!("{dd}/sparse/{ph}"), view, true);
        }
    }
    for (i, v) in mang(j, "bufferViews").iter().enumerate() { cs(ra, v, "buffer", &format!("/bufferViews/{i}"), n("buffers"), true); }
    for (i, t) in mang(j, "textures").iter().enumerate() {
        for (k, m) in [("source", "images"), ("sampler", "samplers")] { cs(ra, t, k, &format!("/textures/{i}"), n(m), false); }
    }
    for (i, a) in mang(j, "images").iter().enumerate() { cs(ra, a, "bufferView", &format!("/images/{i}"), view, false); }
    for (i, m) in mang(j, "materials").iter().enumerate() {
        for (p, o) in KET_CAU_VL.iter().filter_map(|p| Some((p, m.pointer(p)?))) { cs(ra, o, "index", &format!("/materials/{i}{p}"), tex, true); }
    }
}
