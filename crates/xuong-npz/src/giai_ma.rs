//! Giải mã phần dữ liệu npy theo `descr` (xem bảng dtype ở `kieu`).

use crate::kieu::{DuLieu, LoiNpz};

/// Byte order, loại ('b','i','u','f','U','S') và số đơn vị (byte, hoặc ký tự với 'U') của descr.
fn tach_descr(descr: &str) -> Result<(char, char, usize), LoiNpz> {
    let sai = |m: &str| LoiNpz::Dtype(descr.to_string(), m.to_string());
    let mut c = descr.chars();
    let thu_tu = c.next().ok_or_else(|| sai("descr rỗng"))?;
    if !"<>|=".contains(thu_tu) {
        return Err(sai("thiếu ký tự byte order (<, >, |, =)"));
    }
    let loai = c.next().ok_or_else(|| sai("thiếu loại"))?;
    let co: usize = c.as_str().parse().map_err(|_| sai("kích thước không phải số"))?;
    Ok((thu_tu, loai, co))
}

/// Đọc từng phần tử N byte little-endian.
fn le<const N: usize, T>(b: &[u8], f: fn([u8; N]) -> T) -> Vec<T> {
    b.as_chunks::<N>().0.iter().map(|&c| f(c)).collect()
}

/// Giải mã `n` phần tử; số byte phải khớp đúng.
pub(crate) fn giai_ma(descr: &str, n: usize, b: &[u8]) -> Result<DuLieu, LoiNpz> {
    let sai = |m: &str| LoiNpz::Dtype(descr.to_string(), m.to_string());
    let (thu_tu, loai, co) = tach_descr(descr)?;
    let byte_mot = if loai == 'U' { co.checked_mul(4).ok_or_else(|| sai("quá lớn"))? } else { co };
    if thu_tu == '>' && byte_mot > 1 && loai != 'S' {
        return Err(sai("byte order big-endian (>) không hỗ trợ, chỉ đọc little-endian (<)"));
    }
    let can = n.checked_mul(byte_mot).ok_or_else(|| sai("số byte tràn usize"))?;
    if b.len() != can {
        return Err(LoiNpz::SaiCo(can, b.len()));
    }
    Ok(match (loai, co) {
        ('b', 1) => DuLieu::Bool(b.iter().map(|&x| x != 0).collect()),
        ('i', 1) => DuLieu::I8(b.iter().map(|&x| x as i8).collect()),
        ('u', 1) => DuLieu::I32(b.iter().map(|&x| x as i32).collect()),
        ('i', 2) => DuLieu::I32(le(b, |x| i16::from_le_bytes(x) as i32)),
        ('u', 2) => DuLieu::I32(le(b, |x| u16::from_le_bytes(x) as i32)),
        ('i', 4) => DuLieu::I32(le(b, i32::from_le_bytes)),
        ('u', 4) => DuLieu::I64(le(b, |x| u32::from_le_bytes(x) as i64)),
        ('i', 8) => DuLieu::I64(le(b, i64::from_le_bytes)),
        ('u', 8) => {
            let v = le(b, u64::from_le_bytes);
            let mut ra = Vec::with_capacity(v.len());
            for x in v {
                ra.push(i64::try_from(x).map_err(|_| sai(&format!("giá trị {x} vượt i64")))?);
            }
            DuLieu::I64(ra)
        }
        ('f', 4) => DuLieu::F32(le(b, f32::from_le_bytes)),
        ('f', 8) => DuLieu::F64(le(b, f64::from_le_bytes)),
        ('U', _) => DuLieu::Chuoi(chuoi_utf32(b, byte_mot, n).map_err(|m| sai(&m))?),
        ('S', _) => DuLieu::Chuoi(chuoi_byte(b, co, n)),
        _ => return Err(sai("loại/kích thước này không hỗ trợ")),
    })
}

/// `<U n`: mỗi phần tử n ký tự UTF-32LE, đệm NUL ở cuối (cắt bỏ).
fn chuoi_utf32(b: &[u8], byte_mot: usize, n: usize) -> Result<Vec<String>, String> {
    if byte_mot == 0 {
        return Ok(vec![String::new(); n]);
    }
    b.chunks_exact(byte_mot)
        .map(|o| {
            let mut s = String::with_capacity(byte_mot / 4);
            for &c in o.as_chunks::<4>().0 {
                let ma = u32::from_le_bytes(c);
                s.push(char::from_u32(ma).ok_or_else(|| format!("mã ký tự {ma:#x} không hợp lệ"))?);
            }
            Ok(s.trim_end_matches('\0').to_string())
        })
        .collect()
}

/// `S n` / `|S n`: byte, đệm NUL cuối (cắt bỏ); byte không phải UTF-8 được thay ký tự �.
fn chuoi_byte(b: &[u8], co: usize, n: usize) -> Vec<String> {
    if co == 0 {
        return vec![String::new(); n];
    }
    b.chunks_exact(co)
        .map(|o| {
            let het = o.iter().rposition(|&x| x != 0).map_or(0, |p| p + 1);
            String::from_utf8_lossy(&o[..het]).into_owned()
        })
        .collect()
}
