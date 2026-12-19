//! Nhóm quy tắc glTF lõi — mục XUAT-4.2, viết theo đặc tả glTF 2.0, độc lập bộ ghi. Quy tắc ↔ mã:
//! `asset.version`=="2.0" → GltfPhienBan; mọi chỉ số trỏ phần tử có thật → GltfChiSo; bufferView trong buffer
//! (buffer GLB ≤ BIN) → GltfViewNgoaiBuffer; accessor trong bufferView → GltfAccessorNgoaiBuffer; căn lề theo cỡ
//! thành phần, thuộc tính đỉnh bội 4, byteStride bội 4 trong [4, 252] → GltfLechCan; JOINTS_n < số joints →
//! GltfJointVuot; Σ WEIGHTS mỗi đỉnh = 1 ± 2e-3 → GltfTongTrongSo; cây nút có vòng → GltfNutVong, nút 2 cha →
//! GltfNutNhieuCha; input thời gian sampler không tăng ngặt → GltfThoiGian. `duong_dan` là JSON pointer.
//! Chỉ gọi `doc_f64` cho accessor đã qua kiểm biên/căn và không sparse (tránh cấp phát khổng lồ, tràn số).

use crate::doc_acc::{co_phan_tu, co_thanh_phan, doc_f64, so_thanh_phan};
use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const RONG: &[Value] = &[];
const KET_CAU_VL: [&str; 5] = ["/pbrMetallicRoughness/baseColorTexture", "/pbrMetallicRoughness/metallicRoughnessTexture",
    "/normalTexture", "/occlusionTexture", "/emissiveTexture"];

fn mang<'a>(v: &'a Value, k: &str) -> &'a [Value] { v.get(k).and_then(Value::as_array).map_or(RONG, Vec::as_slice) }
fn so(v: &Value, k: &str) -> Option<u64> { v.get(k).and_then(Value::as_u64) }
fn esc(k: &str) -> String { k.replace('~', "~0").replace('/', "~1") }

/// Đẩy lỗi, bỏ trùng (cùng mã + cùng đường dẫn).
fn bao(ra: &mut Vec<LoiVrm>, ma: MaLoi, dd: String, mt: String) {
    if !ra.iter().any(|l| l.ma == ma && l.duong_dan == dd) { ra.push(LoiVrm::moi(ma, dd, mt)); }
}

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
fn chi_so_nut(j: &Value, ra: &mut Vec<LoiVrm>) {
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
fn chi_so_du_lieu(j: &Value, ra: &mut Vec<LoiVrm>) {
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

/// bufferView trong buffer + byteStride hợp lệ. Trả cờ "view dùng được" cho từng bufferView.
fn kiem_view(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) -> Vec<bool> {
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
fn kiem_accessor(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, view_ok: &[bool]) -> Vec<bool> {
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
fn doc(tl: &TaiLieu, acc_ok: &[bool], ia: Option<u64>) -> Option<Vec<f64>> {
    let ia = ia? as usize;
    if *acc_ok.get(ia)? { doc_f64(tl, ia).ok() } else { None }
}

/// JOINTS_n < số joints và tổng WEIGHTS mỗi đỉnh = 1.
fn kiem_da(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, acc_ok: &[bool]) {
    let j = &tl.json;
    let mut so_khop: BTreeMap<u64, usize> = BTreeMap::new();
    for x in mang(j, "nodes") {
        let (Some(m), Some(sk)) = (so(x, "mesh"), so(x, "skin").and_then(|s| mang(j, "skins").get(s as usize))) else { continue };
        let k = mang(sk, "joints").len();
        so_khop.entry(m).and_modify(|e| *e = (*e).min(k)).or_insert(k);
    }
    for (im, m) in mang(j, "meshes").iter().enumerate() {
        for (ip, p) in mang(m, "primitives").iter().enumerate() {
            let dd = format!("/meshes/{im}/primitives/{ip}");
            let Some(tt) = p.get("attributes").and_then(Value::as_object) else { continue };
            let mut tong: Option<Vec<f64>> = None;
            for (ten, ia) in tt {
                let Some(ds) = doc(tl, acc_ok, ia.as_u64()) else { continue };
                if let (true, Some(&k)) = (ten.starts_with("JOINTS_"), so_khop.get(&(im as u64))) {
                    if let Some(d) = ds.iter().position(|&x| x >= k as f64) {
                        bao(ra, MaLoi::GltfJointVuot, format!("{dd}/attributes/{}", esc(ten)),
                            format!("đỉnh {}: khớp {} ≥ {k} joints của skin", d / 4, ds[d]));
                    }
                } else if ten.starts_with("WEIGHTS_") {
                    let t = tong.get_or_insert_with(|| vec![0.0; ds.len() / 4]);
                    t.iter_mut().zip(ds.chunks(4)).for_each(|(s, c)| *s += c.iter().sum::<f64>());
                }
            }
            let sai: Vec<usize> = tong.iter().flatten().enumerate()
                .filter(|(_, s)| s.is_nan() || (*s - 1.0).abs() > 2e-3).map(|(d, _)| d).collect();
            if let (Some(&d), Some(t)) = (sai.first(), &tong) {
                bao(ra, MaLoi::GltfTongTrongSo, dd, format!("đỉnh {d}: tổng trọng số {}; {} đỉnh sai", t[d], sai.len()));
            }
        }
    }
}

/// Cây nút: không nút nào có 2 cha, không vòng (DFS lặp, không đệ quy).
fn kiem_cay(j: &Value, ra: &mut Vec<LoiVrm>) {
    let nut = mang(j, "nodes");
    let n = nut.len();
    let con: Vec<Vec<(usize, usize)>> = nut.iter().map(|x| mang(x, "children").iter().enumerate()
        .filter_map(|(k, c)| c.as_u64().filter(|&c| c < n as u64).map(|c| (k, c as usize))).collect()).collect();
    let mut cha: Vec<Option<usize>> = vec![None; n];
    for (p, &(_, c)) in con.iter().enumerate().flat_map(|(p, ds)| ds.iter().map(move |x| (p, x))) {
        match cha[c] {
            None => cha[c] = Some(p),
            Some(q) if q != p => bao(ra, MaLoi::GltfNutNhieuCha, format!("/nodes/{c}"), format!("nút {c} là con của {q} và {p}")),
            _ => {}
        }
    }
    let mut mau = vec![0u8; n]; // 0 chưa thăm, 1 đang trên ngăn xếp, 2 xong
    for goc in 0..n {
        if mau[goc] != 0 { continue; }
        mau[goc] = 1;
        let mut ngan = vec![(goc, 0usize)];
        while let Some(dinh) = ngan.last_mut() {
            let (u, i) = *dinh;
            let Some(&(k, v)) = con[u].get(i) else { mau[u] = 2; ngan.pop(); continue };
            dinh.1 += 1;
            match mau[v] {
                0 => { mau[v] = 1; ngan.push((v, 0)); }
                1 => bao(ra, MaLoi::GltfNutVong, format!("/nodes/{u}/children/{k}"), format!("nút {u} → {v} khép vòng")),
                _ => {}
            }
        }
    }
}

/// Thời gian của mỗi sampler hoạt ảnh tăng ngặt.
fn kiem_thoi_gian(tl: &TaiLieu, ra: &mut Vec<LoiVrm>, acc_ok: &[bool]) {
    for (ia, a) in mang(&tl.json, "animations").iter().enumerate() {
        for (is, s) in mang(a, "samplers").iter().enumerate() {
            let Some(t) = doc(tl, acc_ok, so(s, "input")) else { continue };
            if let Some(k) = t.windows(2).position(|w| w[1].partial_cmp(&w[0]) != Some(std::cmp::Ordering::Greater)) {
                bao(ra, MaLoi::GltfThoiGian, format!("/animations/{ia}/samplers/{is}"),
                    format!("khoá {}: {} → {} không tăng ngặt", k + 1, t[k], t[k + 1]));
            }
        }
    }
}

/// Kiểm nhóm glTF lõi, đẩy lỗi vào `ra`.
pub fn kiem(tl: &TaiLieu, ra: &mut Vec<LoiVrm>) {
    let j = &tl.json;
    let v = j.pointer("/asset/version").unwrap_or(&Value::Null);
    if v.as_str() != Some("2.0") { bao(ra, MaLoi::GltfPhienBan, "/asset/version".into(), format!("{v}, cần \"2.0\"")); }
    chi_so_nut(j, ra);
    chi_so_du_lieu(j, ra);
    let view_ok = kiem_view(tl, ra);
    let acc_ok = kiem_accessor(tl, ra, &view_ok);
    kiem_da(tl, ra, &acc_ok);
    kiem_cay(j, ra);
    kiem_thoi_gian(tl, ra, &acc_ok);
}
