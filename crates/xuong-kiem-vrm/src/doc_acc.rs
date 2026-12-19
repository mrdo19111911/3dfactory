//! Đọc accessor glTF 2.0 từ `TaiLieu` (dùng chung cho các nhóm quy tắc). Hỗ trợ byteStride, normalized,
//! cột ma trận căn 4 byte, accessor không bufferView (toàn 0) và sparse. Chỉ đọc buffer 0 = chunk BIN của GLB.
//! Lỗi trả `LoiVrm` có đường dẫn "/accessors/<i>…": GLTF_CHI_SO, GLTF_VIEW_NGOAI_BUFFER, GLTF_ACCESSOR_NGOAI_BUFFER.
//! KHÔNG kiểm căn lề (việc của qt_gltf, mã GLTF_LECH_CAN) — ở đây đọc từng byte nên lệch căn vẫn đọc được.

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};
use serde_json::Value;

/// Số thành phần của `accessor.type`.
pub fn so_thanh_phan(kieu: &str) -> Option<usize> {
    Some(match kieu { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" | "MAT2" => 4, "MAT3" => 9, "MAT4" => 16, _ => return None })
}

/// Cỡ byte của `componentType` (5120 i8, 5121 u8, 5122 i16, 5123 u16, 5125 u32, 5126 f32).
pub fn co_thanh_phan(ct: u64) -> Option<usize> {
    Some(match ct { 5120 | 5121 => 1, 5122 | 5123 => 2, 5125 | 5126 => 4, _ => return None })
}

fn loi(ma: MaLoi, dd: String, mt: String) -> LoiVrm { LoiVrm::moi(ma, dd, mt) }

fn so(v: &Value, k: &str) -> Option<usize> { v.get(k).and_then(Value::as_u64).map(|x| x as usize) }

/// Đọc một thành phần tại `vt` (đã kiểm biên) thành f64, có chuẩn hoá nếu `chuan_hoa`.
fn mot_tp(b: &[u8], vt: usize, ct: u64, chuan_hoa: bool) -> f64 {
    let (v, mau) = match ct {
        5120 => (b[vt] as i8 as f64, 127.0),
        5121 => (b[vt] as f64, 255.0),
        5122 => (i16::from_le_bytes([b[vt], b[vt + 1]]) as f64, 32767.0),
        5123 => (u16::from_le_bytes([b[vt], b[vt + 1]]) as f64, 65535.0),
        5125 => return u32::from_le_bytes([b[vt], b[vt + 1], b[vt + 2], b[vt + 3]]) as f64,
        _ => return f32::from_le_bytes([b[vt], b[vt + 1], b[vt + 2], b[vt + 3]]) as f64,
    };
    if chuan_hoa { (v / mau).max(-1.0) } else { v }
}

/// Vị trí byte của thành phần thứ `k` trong một phần tử (cột ma trận căn 4 byte).
fn lech_tp(kieu: &str, k: usize, co: usize) -> usize {
    let hang = match kieu { "MAT2" => 2, "MAT3" => 3, "MAT4" => 4, _ => return k * co };
    let buoc_cot = (hang * co).div_ceil(4) * 4;
    (k / hang) * buoc_cot + (k % hang) * co
}

/// Cỡ byte một phần tử khi không có byteStride (ma trận: số cột × cột đã căn 4 byte).
pub fn co_phan_tu(kieu: &str, co: usize) -> usize {
    let n = so_thanh_phan(kieu).unwrap_or(1);
    match kieu {
        "MAT2" | "MAT3" | "MAT4" => {
            let hang = (n as f64).sqrt() as usize;
            hang * (hang * co).div_ceil(4) * 4
        }
        _ => n * co,
    }
}

/// Lấy lát byte của bufferView `iv` (đã kiểm nằm trong BIN).
fn lat_view<'a>(tl: &'a TaiLieu, iv: usize) -> Result<(&'a [u8], Option<usize>), LoiVrm> {
    let dd = format!("/bufferViews/{iv}");
    let bv = tl.json.get("bufferViews").and_then(|a| a.get(iv))
        .ok_or_else(|| loi(MaLoi::GltfChiSo, dd.clone(), format!("bufferView {iv} không có")))?;
    if so(bv, "buffer") != Some(0) || tl.json.pointer("/buffers/0/uri").is_some() {
        return Err(loi(MaLoi::GltfChiSo, dd, "chỉ đọc được buffer 0 = chunk BIN".into()));
    }
    let dau = so(bv, "byteOffset").unwrap_or(0);
    let dai = so(bv, "byteLength").unwrap_or(0);
    match dau.checked_add(dai) {
        Some(cuoi) if cuoi <= tl.bin.len() => Ok((&tl.bin[dau..cuoi], so(bv, "byteStride"))),
        _ => Err(loi(MaLoi::GltfViewNgoaiBuffer, dd, format!("[{dau}, +{dai}) vượt BIN {} byte", tl.bin.len()))),
    }
}

/// Đọc `dem` phần tử liền nhau (hoặc theo stride) từ bufferView, trả mảng phẳng f64.
#[allow(clippy::too_many_arguments)]
fn doc_day(tl: &TaiLieu, iv: usize, lech: usize, dem: usize, kieu: &str, ct: u64, chuan_hoa: bool, dd: &str)
    -> Result<Vec<f64>, LoiVrm> {
    let (n, co) = (so_thanh_phan(kieu).unwrap_or(1), co_thanh_phan(ct).unwrap_or(4));
    let (lat, stride) = lat_view(tl, iv)?;
    let co_pt = co_phan_tu(kieu, co);
    let buoc = stride.unwrap_or(co_pt);
    if dem > 0 {
        let can = lech + buoc * (dem - 1) + co_pt;
        if can > lat.len() {
            return Err(loi(MaLoi::GltfAccessorNgoaiBuffer, dd.into(), format!("cần {can} byte, bufferView có {}", lat.len())));
        }
    }
    let mut ra = Vec::with_capacity(dem * n);
    for i in 0..dem {
        for k in 0..n { ra.push(mot_tp(lat, lech + i * buoc + lech_tp(kieu, k, co), ct, chuan_hoa)); }
    }
    Ok(ra)
}

/// Đọc accessor `ia` ra mảng phẳng f64 (count × số thành phần), đã áp normalized và sparse.
pub fn doc_f64(tl: &TaiLieu, ia: usize) -> Result<Vec<f64>, LoiVrm> {
    let dd = format!("/accessors/{ia}");
    let a = tl.json.get("accessors").and_then(|x| x.get(ia))
        .ok_or_else(|| loi(MaLoi::GltfChiSo, dd.clone(), format!("accessor {ia} không có")))?;
    let kieu = a.get("type").and_then(Value::as_str).unwrap_or("");
    let ct = a.get("componentType").and_then(Value::as_u64).unwrap_or(0);
    let (Some(n), Some(_)) = (so_thanh_phan(kieu), co_thanh_phan(ct)) else {
        return Err(loi(MaLoi::GltfChiSo, dd, format!("type '{kieu}' / componentType {ct} không hợp lệ")));
    };
    let dem = so(a, "count").unwrap_or(0);
    let chuan_hoa = a.get("normalized").and_then(Value::as_bool).unwrap_or(false);
    let mut ra = match so(a, "bufferView") {
        Some(iv) => doc_day(tl, iv, so(a, "byteOffset").unwrap_or(0), dem, kieu, ct, chuan_hoa, &dd)?,
        None => vec![0.0; dem * n],
    };
    if let Some(sp) = a.get("sparse") {
        let sd = so(sp, "count").unwrap_or(0);
        let (ci, cv) = (sp.get("indices").unwrap_or(&Value::Null), sp.get("values").unwrap_or(&Value::Null));
        let ct_i = ci.get("componentType").and_then(Value::as_u64).unwrap_or(5125);
        let dd_s = format!("{dd}/sparse");
        let iv_i = so(ci, "bufferView").ok_or_else(|| loi(MaLoi::GltfChiSo, dd_s.clone(), "thiếu indices.bufferView".into()))?;
        let iv_v = so(cv, "bufferView").ok_or_else(|| loi(MaLoi::GltfChiSo, dd_s.clone(), "thiếu values.bufferView".into()))?;
        let chi = doc_day(tl, iv_i, so(ci, "byteOffset").unwrap_or(0), sd, "SCALAR", ct_i, false, &dd_s)?;
        let gt = doc_day(tl, iv_v, so(cv, "byteOffset").unwrap_or(0), sd, kieu, ct, chuan_hoa, &dd_s)?;
        for (j, &c) in chi.iter().enumerate() {
            let c = c as usize;
            if c >= dem {
                return Err(loi(MaLoi::GltfChiSo, dd_s, format!("chỉ số sparse {c} ≥ count {dem}")));
            }
            ra[c * n..(c + 1) * n].copy_from_slice(&gt[j * n..(j + 1) * n]);
        }
    }
    Ok(ra)
}

/// Như `doc_f64` nhưng làm tròn ra u32 (dùng cho JOINTS_n, indices). Không dùng cho accessor normalized.
pub fn doc_u32(tl: &TaiLieu, ia: usize) -> Result<Vec<u32>, LoiVrm> {
    Ok(doc_f64(tl, ia)?.into_iter().map(|x| x.max(0.0) as u32).collect())
}

#[cfg(test)]
#[path = "doc_acc_thu.rs"]
mod thu;
