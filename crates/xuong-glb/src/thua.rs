//! Accessor THƯA (sparse) VEC3 f32 cho nút gạt: ghi và đọc ra mảng đặc (XUAT-1.5).
//! - Ghi: accessor nền KHÔNG bufferView (toàn 0), `count = so_phan_tu`, `sparse { count, indices
//!   { bufferView, componentType }, values { bufferView } }`. Kiểu chỉ số nhỏ nhất đủ chứa chỉ số LỚN NHẤT
//!   (u8 ≤ 255, u16 ≤ 65535, còn lại u32). Hai bufferView căn 4 (`dem::them_view`), không `target`.
//!   `min_max` tính trên mảng đặc tương đương (gồm cả ô 0 nếu còn đỉnh không đụng).
//!   Cỡ BIN tăng thêm ≤ n_khác0 × 16 + 6 byte (đệm căn 4).
//! - Kiểm khi ghi: chỉ số tăng ngặt, < so_phan_tu, cùng độ dài giá trị; NaN/inf → `KhongHuuHan`
//!   (vị trí trong mảng phẳng 3k+j). Nút gạt RỖNG (0 phần tử khác 0) → `DauVaoSai` — người gọi tự bỏ nút
//!   gạt đó (glTF cấm `sparse.count = 0`); BoDem không bị thay đổi khi trả Err.
//! - Đọc: accessor VEC3 f32 đặc thường, hoặc thưa có/không bufferView nền; chỉ số u8/u16/u32.
//!   Mọi chỉ số/độ dài/offset được kiểm → Err (`Doc`), không panic.
use crate::dem::{them_view, FLOAT, UBYTE, UINT, USHORT};
use crate::kieu::{BoDem, GlbTho, LoiGlb, Value, Vec3};
use serde_json::json;

fn sai(m: impl Into<String>) -> LoiGlb { LoiGlb::Doc(format!("accessor thưa: {}", m.into())) }

/// Kiểm đầu vào ghi.
fn kiem_ghi(so_phan_tu: u32, chi_so: &[u32], gia_tri: &[Vec3]) -> Result<(), LoiGlb> {
    if chi_so.is_empty() {
        return Err(LoiGlb::DauVaoSai("nút gạt rỗng (0 phần tử khác 0): glTF cấm sparse.count = 0".into()));
    }
    if chi_so.len() != gia_tri.len() {
        return Err(LoiGlb::DauVaoSai(format!("{} chỉ số nhưng {} giá trị", chi_so.len(), gia_tri.len())));
    }
    if let Some(k) = chi_so.windows(2).position(|w| w[1] <= w[0]) {
        return Err(LoiGlb::DauVaoSai(format!("chỉ số thưa không tăng ngặt ở vị trí {}", k + 1)));
    }
    if let Some(&cuoi) = chi_so.last().filter(|&&c| c >= so_phan_tu) {
        return Err(LoiGlb::DauVaoSai(format!("chỉ số {cuoi} ≥ số phần tử {so_phan_tu}")));
    }
    match gia_tri.iter().flat_map(|v| v.to_array()).position(|x| !x.is_finite()) {
        Some(vi_tri) => Err(LoiGlb::KhongHuuHan { vi_tri }),
        None => Ok(()),
    }
}

/// Mã hoá chỉ số bằng kiểu nhỏ nhất đủ chứa chỉ số lớn nhất (phần tử cuối). Trả (componentType, byte).
fn ma_hoa_chi_so(chi_so: &[u32]) -> (u32, Vec<u8>) {
    let (ma, co) = match *chi_so.last().unwrap_or(&0) {
        0..=0xFF => (UBYTE, 1),
        0x100..=0xFFFF => (USHORT, 2),
        _ => (UINT, 4),
    };
    let mut byte = Vec::with_capacity(chi_so.len() * co);
    chi_so.iter().for_each(|i| byte.extend_from_slice(&i.to_le_bytes()[..co]));
    (ma, byte)
}

/// Min/max từng thành phần trên mảng đặc tương đương (thêm ô 0 nếu còn phần tử không đụng).
fn min_max_dac(gia_tri: &[Vec3], co_o_khong: bool) -> (Value, Value) {
    let (mut mn, mut mx) = gia_tri.iter().fold((gia_tri[0], gia_tri[0]), |(a, b), v| (a.min(*v), b.max(*v)));
    if co_o_khong {
        (mn, mx) = (mn.min(Vec3::ZERO), mx.max(Vec3::ZERO));
    }
    let js = |a: Vec3| Value::Array(a.to_array().iter().map(|&x| Value::from(x as f64)).collect());
    (js(mn), js(mx))
}

pub(crate) fn them_thua(bo: &mut BoDem, n: u32, chi_so: &[u32], gia_tri: &[Vec3], mm: bool) -> Result<u32, LoiGlb> {
    kiem_ghi(n, chi_so, gia_tri)?;
    let (ma, byte_cs) = ma_hoa_chi_so(chi_so);
    let mut byte_gt = Vec::with_capacity(gia_tri.len() * 12);
    gia_tri.iter().flat_map(|v| v.to_array()).for_each(|x| byte_gt.extend_from_slice(&x.to_le_bytes()));
    // Kiểm cỡ trước để hai view được thêm trọn vẹn hoặc không thêm gì.
    let cuoi = bo.bin.len() + byte_cs.len() + byte_gt.len() + 6; // + tối đa 6 byte đệm căn 4
    if cuoi > u32::MAX as usize {
        return Err(LoiGlb::QuaLon(format!("BIN sẽ dài {cuoi} byte (> 4 GiB)")));
    }
    let v_cs = them_view(bo, &byte_cs, None)?;
    let v_gt = them_view(bo, &byte_gt, None)?;
    let mut ac = json!({
        "componentType": FLOAT, "count": n, "type": "VEC3",
        "sparse": {
            "count": chi_so.len(),
            "indices": { "bufferView": v_cs, "componentType": ma },
            "values": { "bufferView": v_gt },
        },
    });
    if mm {
        let (mn, mx) = min_max_dac(gia_tri, chi_so.len() < n as usize);
        ac["min"] = mn;
        ac["max"] = mx;
    }
    bo.acc.push(ac);
    Ok(bo.acc.len() as u32 - 1)
}

/// Số nguyên không âm bắt buộc ở khoá `khoa`.
fn so(v: &Value, khoa: &str) -> Result<usize, LoiGlb> {
    let x = v.get(khoa).ok_or_else(|| sai(format!("thiếu '{khoa}'")))?;
    x.as_u64().map(|n| n as usize).ok_or_else(|| sai(format!("'{khoa}' không phải số nguyên ≥ 0")))
}

/// Như `so` nhưng khoá vắng → `mac_dinh`.
fn so_tuy(v: &Value, khoa: &str, mac_dinh: usize) -> Result<usize, LoiGlb> {
    if v.get(khoa).is_none() { Ok(mac_dinh) } else { so(v, khoa) }
}

/// Byte của bufferView số `i` (đã kiểm nằm trong BIN) và byteStride (nếu có).
fn lay_view(glb: &GlbTho, i: usize) -> Result<(&[u8], Option<usize>), LoiGlb> {
    let v = glb.json.get("bufferViews").and_then(|a| a.get(i)).ok_or_else(|| sai(format!("không có bufferView {i}")))?;
    if so(v, "buffer")? != 0 {
        return Err(sai(format!("bufferView {i} không trỏ buffer 0 (BIN của GLB)")));
    }
    let dau = so_tuy(v, "byteOffset", 0)?;
    let dai = so(v, "byteLength")?;
    let cuoi = dau.checked_add(dai).filter(|&c| c <= glb.bin.len());
    let cuoi = cuoi.ok_or_else(|| sai(format!("bufferView {i} tràn BIN ({dau}+{dai} > {})", glb.bin.len())))?;
    let buoc = if v.get("byteStride").is_some() { Some(so(v, "byteStride")?) } else { None };
    Ok((&glb.bin[dau..cuoi], buoc))
}

/// Cắt `can` byte từ `byteOffset` của `v` trong view `v.bufferView`.
fn cat<'a>(glb: &'a GlbTho, v: &Value, can: usize, ten: &str) -> Result<&'a [u8], LoiGlb> {
    let (byte, _) = lay_view(glb, so(v, "bufferView")?)?;
    let dau = so_tuy(v, "byteOffset", 0)?;
    let cuoi = dau.checked_add(can).filter(|&c| c <= byte.len());
    let cuoi = cuoi.ok_or_else(|| sai(format!("{ten}: cần {can} byte từ {dau}, view chỉ có {}", byte.len())))?;
    Ok(&byte[dau..cuoi])
}

fn vec3_tu(b: &[u8]) -> Vec3 {
    let f = |k: usize| f32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
    Vec3::new(f(0), f(4), f(8))
}

/// Trần `count` của accessor KHÔNG có view nền (2^22 phần tử ≈ 50 MB Vec3; đủ cho người thật 36 030 đỉnh): JSON hỏng không làm cạn RAM.
const TRAN_DEM_KHONG_NEN: usize = 1 << 22;

/// Mảng nền: từ bufferView (có byteStride) hoặc toàn 0. Kiểm cỡ TRƯỚC khi cấp phát.
fn doc_nen(glb: &GlbTho, ac: &Value, dem: usize) -> Result<Vec<Vec3>, LoiGlb> {
    let Some(bv) = ac.get("bufferView") else {
        if dem > TRAN_DEM_KHONG_NEN {
            return Err(LoiGlb::QuaLon(format!("accessor thưa count {dem} > trần {TRAN_DEM_KHONG_NEN}")));
        }
        return Ok(vec![Vec3::ZERO; dem]);
    };
    let bv = bv.as_u64().ok_or_else(|| sai("'bufferView' không phải số nguyên"))? as usize;
    let (byte, buoc) = lay_view(glb, bv)?;
    let buoc = buoc.unwrap_or(12);
    if buoc < 12 { return Err(sai(format!("byteStride {buoc} < 12"))); }
    let dau = so_tuy(ac, "byteOffset", 0)?;
    let can = (dem - 1).checked_mul(buoc).and_then(|x| x.checked_add(dau)?.checked_add(12));
    if can.is_none_or(|c| c > byte.len()) {
        return Err(sai(format!("nền cần {dem} phần tử bước {buoc} từ {dau}, view có {} byte", byte.len())));
    }
    Ok((0..dem).map(|k| vec3_tu(&byte[dau + k * buoc..])).collect())
}

/// Đè phần thưa lên mảng nền.
fn ap_thua(glb: &GlbTho, sp: &Value, ra: &mut [Vec3]) -> Result<(), LoiGlb> {
    let k = so(sp, "count")?;
    if k == 0 || k > ra.len() {
        return Err(sai(format!("sparse.count {k} phải trong 1..={}", ra.len())));
    }
    let ix = sp.get("indices").ok_or_else(|| sai("thiếu sparse.indices"))?;
    let vl = sp.get("values").ok_or_else(|| sai("thiếu sparse.values"))?;
    let co = match so(ix, "componentType")? as u32 {
        UBYTE => 1,
        USHORT => 2,
        UINT => 4,
        m => return Err(sai(format!("componentType chỉ số {m} (chỉ 5121/5123/5125)"))),
    };
    let b_ix = cat(glb, ix, k * co, "indices")?;
    let b_vl = cat(glb, vl, k * 12, "values")?;
    let mut truoc: Option<usize> = None;
    for (j, b) in b_ix.chunks_exact(co).enumerate() {
        let i = match co {
            1 => b[0] as usize,
            2 => u16::from_le_bytes([b[0], b[1]]) as usize,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize,
        };
        if i >= ra.len() {
            return Err(sai(format!("chỉ số {i} ≥ count {}", ra.len())));
        }
        if truoc.is_some_and(|t| i <= t) {
            return Err(sai(format!("chỉ số không tăng ngặt ở vị trí {j}")));
        }
        truoc = Some(i);
        ra[i] = vec3_tu(&b_vl[j * 12..]);
    }
    Ok(())
}

pub(crate) fn thua_thanh_dac(glb: &GlbTho, accessor: u32) -> Result<Vec<Vec3>, LoiGlb> {
    let ac = glb.json.get("accessors").and_then(|a| a.get(accessor as usize));
    let ac = ac.ok_or_else(|| sai(format!("không có accessor {accessor}")))?;
    if so(ac, "componentType")? != FLOAT as usize || ac.get("type").and_then(Value::as_str) != Some("VEC3") {
        return Err(sai(format!("accessor {accessor} không phải VEC3 f32")));
    }
    let dem = so(ac, "count")?;
    if dem == 0 {
        return Err(sai("count = 0"));
    }
    let mut ra = doc_nen(glb, ac, dem)?;
    if let Some(sp) = ac.get("sparse") {
        ap_thua(glb, sp, &mut ra)?;
    }
    Ok(ra)
}
