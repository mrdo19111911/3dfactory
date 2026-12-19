//! Đọc/ghi thẳng trong GLB đã tách (`xuong_glb::kieu::GlbTho`): accessor VEC3 f32 / chỉ số, ghi đè tại chỗ,
//! thêm bufferView + accessor mới vào cuối BIN. Chỉ dùng API công khai của `xuong-glb`.

use xuong_glb::kieu::{GlbTho, Value};
use xuong_kieu::kieu::Vec3;

pub type Kq<T> = Result<T, String>;

fn so(v: &Value, k: &str) -> Kq<usize> {
    v[k].as_u64().map(|x| x as usize).ok_or_else(|| format!("thiếu/hỏng trường {k}"))
}

/// (byte bắt đầu, bước nhảy, số phần tử, componentType) của accessor `a`; từ chối accessor thưa/không bufferView.
fn vi_tri(g: &GlbTho, a: usize) -> Kq<(usize, usize, usize, u64)> {
    let acc = &g.json["accessors"][a];
    if acc.get("sparse").is_some() {
        return Err(format!("accessor {a} là accessor thưa — công cụ chưa hỗ trợ"));
    }
    let bv = &g.json["bufferViews"][so(acc, "bufferView")?];
    if bv["buffer"].as_u64().unwrap_or(0) != 0 {
        return Err(format!("accessor {a} không nằm ở buffer 0"));
    }
    let ct = acc["componentType"].as_u64().ok_or("thiếu componentType")?;
    let co = match (acc["type"].as_str(), ct) {
        (Some("VEC3"), 5126) => 12,
        (Some("SCALAR"), 5125) => 4,
        (Some("SCALAR"), 5123) => 2,
        (Some("SCALAR"), 5121) => 1,
        (t, c) => return Err(format!("accessor {a}: kiểu {t:?}/{c} không hỗ trợ")),
    };
    let dau = bv["byteOffset"].as_u64().unwrap_or(0) as usize + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
    let buoc = bv["byteStride"].as_u64().map_or(co, |x| x as usize);
    let n = so(acc, "count")?;
    if n == 0 || dau + buoc * (n - 1) + co > g.bin.len() {
        return Err(format!("accessor {a} vượt BIN"));
    }
    Ok((dau, buoc, n, ct))
}

fn f32_tai(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn doc_vec3(g: &GlbTho, a: usize) -> Kq<Vec<Vec3>> {
    let (dau, buoc, n, ct) = vi_tri(g, a)?;
    if ct != 5126 {
        return Err(format!("accessor {a} không phải VEC3 f32"));
    }
    Ok((0..n).map(|i| {
        let o = dau + i * buoc;
        Vec3::new(f32_tai(&g.bin, o), f32_tai(&g.bin, o + 4), f32_tai(&g.bin, o + 8))
    }).collect())
}

pub fn doc_tam(g: &GlbTho, a: usize) -> Kq<Vec<[u32; 3]>> {
    let (dau, buoc, n, ct) = vi_tri(g, a)?;
    let b = &g.bin;
    let lay = |i: usize| -> u32 {
        let o = dau + i * buoc;
        match ct {
            5125 => u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]),
            5123 => u16::from_le_bytes([b[o], b[o + 1]]) as u32,
            _ => b[o] as u32,
        }
    };
    if n % 3 != 0 {
        return Err("số chỉ số không chia hết cho 3".into());
    }
    Ok((0..n / 3).map(|t| [lay(3 * t), lay(3 * t + 1), lay(3 * t + 2)]).collect())
}

fn min_max(v: &[Vec3]) -> (Value, Value) {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    v.iter().for_each(|p| (lo, hi) = (lo.min(*p), hi.max(*p)));
    let f = |x: Vec3| Value::from(vec![x.x as f64, x.y as f64, x.z as f64]);
    (f(lo), f(hi))
}

/// Ghi đè accessor VEC3 f32 `a` tại chỗ (cùng số phần tử); `cap_min_max` → cập nhật min/max (POSITION).
pub fn ghi_vec3(g: &mut GlbTho, a: usize, v: &[Vec3], cap_min_max: bool) -> Kq<()> {
    let (dau, buoc, n, _) = vi_tri(g, a)?;
    if n != v.len() {
        return Err(format!("accessor {a}: {n} phần tử, ghi {}", v.len()));
    }
    for (i, p) in v.iter().enumerate() {
        let o = dau + i * buoc;
        for (c, x) in [p.x, p.y, p.z].into_iter().enumerate() {
            g.bin[o + 4 * c..o + 4 * c + 4].copy_from_slice(&x.to_le_bytes());
        }
    }
    if cap_min_max {
        let (lo, hi) = min_max(v);
        g.json["accessors"][a]["min"] = lo;
        g.json["accessors"][a]["max"] = hi;
    }
    Ok(())
}

fn day(g: &mut GlbTho, k: &str, v: Value) -> Kq<usize> {
    if g.json[k].is_null() {
        g.json[k] = Value::from(Vec::<Value>::new());
    }
    let m = g.json[k].as_array_mut().ok_or_else(|| format!("{k} không phải mảng"))?;
    m.push(v);
    Ok(m.len() - 1)
}

/// Thêm accessor f32 mới (VEC3 hoặc SCALAR) ở cuối BIN (căn 4); trả chỉ số accessor.
pub fn them_f32(g: &mut GlbTho, du: &[f32], vec3: bool, dich_dinh: bool) -> Kq<usize> {
    while g.bin.len() % 4 != 0 {
        g.bin.push(0);
    }
    let dau = g.bin.len();
    du.iter().for_each(|x| g.bin.extend_from_slice(&x.to_le_bytes()));
    let mut bv = Value::Null;
    bv["buffer"] = 0.into();
    bv["byteOffset"] = dau.into();
    bv["byteLength"] = (du.len() * 4).into();
    if dich_dinh {
        bv["target"] = 34962.into();
    }
    let iv = day(g, "bufferViews", bv)?;
    let mut acc = Value::Null;
    acc["bufferView"] = iv.into();
    acc["componentType"] = 5126.into();
    acc["count"] = (if vec3 { du.len() / 3 } else { du.len() }).into();
    acc["type"] = (if vec3 { "VEC3" } else { "SCALAR" }).into();
    if vec3 {
        let v: Vec<Vec3> = du.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect();
        let (lo, hi) = min_max(&v);
        (acc["min"], acc["max"]) = (lo, hi);
    } else {
        let (lo, hi) = du.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        (acc["min"], acc["max"]) = (Value::from(vec![lo as f64]), Value::from(vec![hi as f64]));
    }
    let ia = day(g, "accessors", acc)?;
    g.json["buffers"][0]["byteLength"] = g.bin.len().into();
    Ok(ia)
}

/// Dạng (b): thêm morph target POSITION (một delta mỗi núm) vào primitive 0 của mesh 0, `extras.targetNames`,
/// `weights` mặc định, và kênh hoạt ảnh weights (STEP, một khoá ở t = 0) vào hoạt ảnh 0 (hoặc hoạt ảnh mới).
pub fn them_morph(g: &mut GlbTho, ten: &[&str], delta: &[Vec<Vec3>], muc: f32) -> Kq<()> {
    let mut targets = Vec::new();
    for d in delta {
        let phang: Vec<f32> = d.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        let a = them_f32(g, &phang, true, true)?;
        let mut t = Value::Null;
        t["POSITION"] = a.into();
        targets.push(t);
    }
    g.json["meshes"][0]["primitives"][0]["targets"] = Value::from(targets);
    g.json["meshes"][0]["extras"]["targetNames"] = Value::from(ten.iter().map(|s| Value::from(*s)).collect::<Vec<_>>());
    g.json["meshes"][0]["weights"] = Value::from(vec![muc as f64; ten.len()]);
    let nut = g.json["nodes"].as_array().and_then(|v| v.iter().position(|n| n["mesh"].as_u64() == Some(0))).ok_or("không có nút trỏ mesh 0")?;
    let vao = them_f32(g, &[0.0], false, false)?;
    let ra = them_f32(g, &vec![muc; ten.len()], false, false)?;
    if g.json["animations"].as_array().is_none_or(|v| v.is_empty()) {
        let mut h = Value::Null;
        h["name"] = "mat_cuoi".into();
        h["samplers"] = Value::from(Vec::<Value>::new());
        h["channels"] = Value::from(Vec::<Value>::new());
        day(g, "animations", h)?;
    }
    let h = &mut g.json["animations"][0];
    let mut s = Value::Null;
    (s["input"], s["output"], s["interpolation"]) = (vao.into(), ra.into(), "STEP".into());
    let ds = h["samplers"].as_array_mut().ok_or("animations[0].samplers hỏng")?;
    ds.push(s);
    let is = ds.len() - 1;
    let mut c = Value::Null;
    c["sampler"] = is.into();
    c["target"]["node"] = nut.into();
    c["target"]["path"] = "weights".into();
    h["channels"].as_array_mut().ok_or("animations[0].channels hỏng")?.push(c);
    Ok(())
}
