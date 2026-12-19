//! Bộ đọc GLB tối giản cho test VAI-2.3 (crate `xuong-vai` không phụ thuộc `xuong-glb`; đọc thẳng bằng
//! serde_json): chunk JSON + BIN, duyệt cây nút theo thứ tự cảnh (DFS, con theo thứ tự khai báo), mỗi primitive
//! tam giác → một `Manh` tên "nút|vật liệu", đỉnh nhân ma trận thế giới của nút (nút có `skin` → đơn vị, vì
//! lưới da ở tư thế bind đã nằm trong hệ thế giới). Chỉ nhận POSITION float VEC3, chỉ số u8/u16/u32;
//! accessor thưa, nén (extensionsRequired), mode ≠ 4 → lỗi (không đoán).

use serde_json::Value;
use std::path::Path;
use xuong_kieu::kieu::{Mat4, Quat};
use xuong_vai::kieu::{BoDo, DocGlb, Manh, Vec3};

/// `DocGlb` dùng bộ đọc tối giản này.
pub struct DocGlbTho;

impl DocGlb for DocGlbTho {
    fn doc(&self, duong: &Path) -> Result<BoDo, String> {
        let b = std::fs::read(duong).map_err(|e| format!("{}: {e}", duong.display()))?;
        doc_glb(&b).map_err(|e| format!("{}: {e}", duong.display()))
    }
}

fn u32le(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])).ok_or_else(|| "GLB cụt".to_string())
}

/// Đọc GLB (byte) → BoDo (ten/nguon rỗng).
pub fn doc_glb(b: &[u8]) -> Result<BoDo, String> {
    if b.get(0..4) != Some(b"glTF") || u32le(b, 4)? != 2 {
        return Err("không phải GLB 2.0".into());
    }
    let (mut json, mut bin) = (None, None);
    let mut o = 12;
    while o + 8 <= b.len() {
        let dai = u32le(b, o)? as usize;
        let d = b.get(o + 8..o + 8 + dai).ok_or("chunk cụt")?;
        match u32le(b, o + 4)? {
            0x4E4F_534A => json = Some(d),
            0x004E_4942 => bin = Some(d),
            _ => {}
        }
        o += 8 + dai;
    }
    let g: Value = serde_json::from_slice(json.ok_or("thiếu chunk JSON")?).map_err(|e| e.to_string())?;
    if g["extensionsRequired"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(format!("cần phần mở rộng {}", g["extensionsRequired"]));
    }
    let bin = bin.unwrap_or(&[]);
    let mut bo = BoDo::default();
    for (ni, mt) in thu_tu_nut(&g)? {
        let nut = &g["nodes"][ni];
        let Some(mi) = nut["mesh"].as_u64() else { continue };
        let mt = if nut.get("skin").is_some() { Mat4::IDENTITY } else { mt };
        let ten_nut = nut["name"].as_str().unwrap_or("");
        for pr in g["meshes"][mi as usize]["primitives"].as_array().ok_or("mesh thiếu primitives")? {
            bo.manh.push(doc_primitive(&g, bin, pr, ten_nut, mt)?);
        }
    }
    Ok(bo)
}

/// (chỉ số nút, ma trận thế giới) theo DFS từ gốc của cảnh `scene` (thiếu → cảnh 0; không có cảnh → mọi
/// nút không có cha, theo chỉ số).
fn thu_tu_nut(g: &Value) -> Result<Vec<(usize, Mat4)>, String> {
    let nodes = g["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let si = g["scene"].as_u64().unwrap_or(0) as usize;
    let goc: Vec<usize> = match g["scenes"][si]["nodes"].as_array() {
        Some(a) => a.iter().filter_map(Value::as_u64).map(|x| x as usize).collect(),
        None => {
            let mut co_cha = vec![false; nodes.len()];
            for n in nodes {
                for c in n["children"].as_array().into_iter().flatten().filter_map(Value::as_u64) {
                    if let Some(x) = co_cha.get_mut(c as usize) {
                        *x = true;
                    }
                }
            }
            (0..nodes.len()).filter(|&i| !co_cha[i]).collect()
        }
    };
    let mut ra = Vec::new();
    let mut ngan: Vec<(usize, Mat4)> = goc.into_iter().rev().map(|i| (i, Mat4::IDENTITY)).collect();
    while let Some((i, cha)) = ngan.pop() {
        let n = nodes.get(i).ok_or_else(|| format!("nút {i} không có"))?;
        if ra.len() > nodes.len() {
            return Err("cây nút có vòng".into());
        }
        let m = cha * ma_tran_nut(n);
        ra.push((i, m));
        let con: Vec<usize> = n["children"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|x| x as usize).collect();
        ngan.extend(con.into_iter().rev().map(|c| (c, m)));
    }
    Ok(ra)
}

fn so(v: &Value, k: usize, mac_dinh: f32) -> f32 {
    v.get(k).and_then(Value::as_f64).map_or(mac_dinh, |x| x as f32)
}

fn ma_tran_nut(n: &Value) -> Mat4 {
    if let Some(m) = n["matrix"].as_array().filter(|a| a.len() == 16) {
        let mut c = [0.0f32; 16];
        for (k, x) in c.iter_mut().enumerate() {
            *x = m[k].as_f64().unwrap_or(0.0) as f32;
        }
        return Mat4::from_cols_array(&c);
    }
    let (t, r, s) = (&n["translation"], &n["rotation"], &n["scale"]);
    Mat4::from_scale_rotation_translation(
        Vec3::new(so(s, 0, 1.0), so(s, 1, 1.0), so(s, 2, 1.0)),
        Quat::from_xyzw(so(r, 0, 0.0), so(r, 1, 0.0), so(r, 2, 0.0), so(r, 3, 1.0)).normalize(),
        Vec3::new(so(t, 0, 0.0), so(t, 1, 0.0), so(t, 2, 0.0)),
    )
}

fn doc_primitive(g: &Value, bin: &[u8], pr: &Value, ten_nut: &str, mt: Mat4) -> Result<Manh, String> {
    if pr["mode"].as_u64().unwrap_or(4) != 4 {
        return Err(format!("nút {ten_nut}: primitive không phải tam giác"));
    }
    let vt = pr["attributes"]["POSITION"].as_u64().ok_or("thiếu POSITION")? as usize;
    let (tho, so_tp) = doc_accessor(g, bin, vt, "VEC3")?;
    let dinh: Vec<Vec3> = tho.chunks_exact(so_tp).map(|c| mt.transform_point3(Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32))).collect();
    let chi_so: Vec<u32> = match pr["indices"].as_u64() {
        Some(ai) => doc_accessor(g, bin, ai as usize, "SCALAR")?.0.into_iter().map(|x| x as u32).collect(),
        None => (0..dinh.len() as u32).collect(),
    };
    if chi_so.len() % 3 != 0 || chi_so.iter().any(|&i| i as usize >= dinh.len()) {
        return Err(format!("nút {ten_nut}: chỉ số tam giác hỏng"));
    }
    let vat_lieu = pr["material"].as_u64().map(|x| x as u32);
    let ten_vl = vat_lieu.and_then(|m| g["materials"][m as usize]["name"].as_str()).unwrap_or("");
    let tam = chi_so.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    Ok(Manh { ten: format!("{ten_nut}|{ten_vl}"), dinh, tam, vat_lieu, ..Default::default() })
}

/// Đọc accessor → (giá trị phẳng f64, số thành phần). POSITION: float; SCALAR: u8/u16/u32.
fn doc_accessor(g: &Value, bin: &[u8], ai: usize, kieu: &str) -> Result<(Vec<f64>, usize), String> {
    let a = &g["accessors"][ai];
    if a.get("sparse").is_some() || a["type"].as_str() != Some(kieu) {
        return Err(format!("accessor {ai}: thưa hoặc sai kiểu (cần {kieu})"));
    }
    let so_tp = if kieu == "VEC3" { 3 } else { 1 };
    let ct = a["componentType"].as_u64().unwrap_or(0);
    let co = match (kieu, ct) {
        ("VEC3", 5126) | ("SCALAR", 5125) => 4,
        ("SCALAR", 5123) => 2,
        ("SCALAR", 5121) => 1,
        _ => return Err(format!("accessor {ai}: componentType {ct} chưa hỗ trợ cho {kieu}")),
    };
    let dem = a["count"].as_u64().ok_or("accessor thiếu count")? as usize;
    let bv = &g["bufferViews"][a["bufferView"].as_u64().ok_or("accessor thiếu bufferView")? as usize];
    if bv["buffer"].as_u64().unwrap_or(0) != 0 {
        return Err("bufferView ngoài chunk BIN".into());
    }
    let dau = bv["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
    let buoc = bv["byteStride"].as_u64().map_or(co * so_tp, |s| s as usize);
    let mut ra = Vec::with_capacity(dem * so_tp);
    for i in 0..dem {
        for k in 0..so_tp {
            let o = dau + i * buoc + k * co;
            let x = bin.get(o..o + co).ok_or_else(|| format!("accessor {ai}: vượt BIN"))?;
            ra.push(match (kieu, co) {
                ("VEC3", _) => f32::from_le_bytes([x[0], x[1], x[2], x[3]]) as f64,
                (_, 4) => u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as f64,
                (_, 2) => u16::from_le_bytes([x[0], x[1]]) as f64,
                _ => x[0] as f64,
            });
        }
    }
    Ok((ra, so_tp))
}
