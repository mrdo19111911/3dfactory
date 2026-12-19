//! Đọc cây HIERARCHY của BVH (CHANNELS, End Site, khớp lồng), tách từ `bvh_doc` (chỉ dời chỗ mã).

use super::{kenh_tu, la, loi, BoTach};
use crate::kieu::{KenhBvh, LoiDong, NutBvh, V3};

/// CHANNELS n k1..kn (các kênh nằm cùng dòng với CHANNELS).
fn doc_kenh(t: &mut BoTach, d: usize) -> Result<Vec<KenhBvh>, LoiDong> {
    let (dn, w) = t.can("số kênh")?;
    let n: usize = w.parse().map_err(|_| loi(dn, format!("số kênh hỏng '{w}'")))?;
    if n > 6 {
        return Err(loi(dn, format!("số kênh {n} > 6")));
    }
    let mut kenh = Vec::with_capacity(n);
    for i in 0..n {
        match t.xem() {
            Some((dw, w)) if dw == d => match kenh_tu(w) {
                Some(k) => {
                    kenh.push(k);
                    t.tiep();
                }
                None => return Err(loi(dw, format!("kênh lạ '{w}'"))),
            },
            _ => return Err(loi(d, format!("CHANNELS khai {n} kênh nhưng chỉ có {i}"))),
        }
    }
    if let Some((dw, w)) = t.xem() {
        if dw == d && kenh_tu(w).is_some() {
            return Err(loi(d, format!("CHANNELS khai {n} kênh nhưng có nhiều hơn")));
        }
    }
    Ok(kenh)
}

/// End Site { OFFSET x y z }
fn doc_cuoi(t: &mut BoTach) -> Result<V3, LoiDong> {
    t.doi("Site")?;
    t.doi("{")?;
    t.doi("OFFSET")?;
    let v = t.v3()?;
    t.doi("}")?;
    Ok(v)
}

/// Độ sâu lồng khớp tối đa (chặn tràn ngăn xếp do đệ quy; bộ xương thật chỉ vài chục tầng).
const SAU_TOI_DA: usize = 256;

/// Đọc một khớp sau từ ROOT/JOINT ở dòng `dong_tu`: tên (các từ còn lại cùng dòng), `{`, thân, `}`.
/// `sau` = độ sâu của khớp này (ROOT = 1).
pub(super) fn doc_khop(t: &mut BoTach, ds: &mut Vec<NutBvh>, cha: Option<usize>, dong_tu: usize, sau: usize) -> Result<(), LoiDong> {
    let mut ten = String::new();
    while let Some((d, w)) = t.xem() {
        if d != dong_tu || w == "{" {
            break;
        }
        if !ten.is_empty() {
            ten.push(' ');
        }
        ten.push_str(w);
        t.tiep();
    }
    if ten.is_empty() {
        return Err(loi(dong_tu, "khớp thiếu tên"));
    }
    match t.tiep() {
        Some((_, "{")) => {}
        Some((d, w)) => return Err(loi(d, format!("thiếu '{{' sau khớp '{ten}', gặp '{w}'"))),
        None => return Err(loi(t.so_dong, format!("hết file, thiếu '{{' sau khớp '{ten}'"))),
    }
    let so = ds.len();
    ds.push(NutBvh { ten, cha, lech: V3::ZERO, kenh: Vec::new(), cuoi: None });
    loop {
        let (d, w) = t.tiep().ok_or_else(|| loi(t.so_dong, format!("hết file, thiếu '}}' đóng khớp '{}'", ds[so].ten)))?;
        if w == "}" {
            return Ok(());
        } else if la(w, "OFFSET") {
            ds[so].lech = t.v3()?;
        } else if la(w, "CHANNELS") {
            ds[so].kenh = doc_kenh(t, d)?;
        } else if la(w, "JOINT") {
            if sau >= SAU_TOI_DA {
                return Err(loi(d, format!("JOINT lồng quá {SAU_TOI_DA} tầng")));
            }
            doc_khop(t, ds, Some(so), d, sau + 1)?;
        } else if la(w, "End") {
            ds[so].cuoi = Some(doc_cuoi(t)?);
        } else if la(w, "MOTION") {
            return Err(loi(d, format!("thiếu '}}' đóng khớp '{}' trước MOTION", ds[so].ten)));
        } else {
            return Err(loi(d, format!("từ lạ '{w}' trong khớp '{}'", ds[so].ten)));
        }
    }
}
