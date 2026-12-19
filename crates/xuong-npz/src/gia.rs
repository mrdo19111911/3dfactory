//! Ghi npy/npz TRONG BỘ NHỚ — dữ liệu giả cho test (crate khác cũng dùng được).
//! Định dạng giống numpy: header v1, little-endian, thứ tự C; zip64 như `np.savez`.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::kieu::{DuLieu, MangNd};

/// Ghép header dict tuỳ ý + dữ liệu thô thành npy v1 (đệm header tới bội 64 như numpy).
/// Dùng để dựng cả file hỏng cho test, ví dụ `{'descr': '>f8', ...}`.
pub fn npy_tu_header(header: &str, du_lieu: &[u8]) -> Vec<u8> {
    let mut h = header.to_string();
    let dai_tho = 10 + h.len() + 1;
    h.push_str(&" ".repeat((64 - dai_tho % 64) % 64));
    h.push('\n');
    let mut b = Vec::with_capacity(10 + h.len() + du_lieu.len());
    b.extend_from_slice(b"\x93NUMPY\x01\x00");
    b.extend_from_slice(&(h.len() as u16).to_le_bytes());
    b.extend_from_slice(h.as_bytes());
    b.extend_from_slice(du_lieu);
    b
}

/// Chuỗi shape kiểu Python: `()`, `(3,)`, `(2, 3)`.
fn chuoi_hinh(hinh: &[usize]) -> String {
    match hinh {
        [] => "()".into(),
        [a] => format!("({a},)"),
        _ => format!("({})", hinh.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")),
    }
}

/// descr và byte dữ liệu little-endian của một mảng.
fn ma_hoa(d: &DuLieu) -> (String, Vec<u8>) {
    fn noi<T: Copy, const N: usize>(v: &[T], f: fn(T) -> [u8; N]) -> Vec<u8> {
        v.iter().flat_map(|&x| f(x)).collect()
    }
    match d {
        DuLieu::Bool(v) => ("|b1".into(), v.iter().map(|&x| x as u8).collect()),
        DuLieu::I8(v) => ("|i1".into(), v.iter().map(|&x| x as u8).collect()),
        DuLieu::I32(v) => ("<i4".into(), noi(v, i32::to_le_bytes)),
        DuLieu::I64(v) => ("<i8".into(), noi(v, i64::to_le_bytes)),
        DuLieu::F32(v) => ("<f4".into(), noi(v, f32::to_le_bytes)),
        DuLieu::F64(v) => ("<f8".into(), noi(v, f64::to_le_bytes)),
        DuLieu::Chuoi(v) => {
            // numpy: độ rộng = chuỗi dài nhất (tối thiểu 1), đệm NUL.
            let rong = v.iter().map(|s| s.chars().count()).max().unwrap_or(0).max(1);
            let mut b = Vec::with_capacity(v.len() * rong * 4);
            for s in v {
                let n = s.chars().count();
                b.extend(s.chars().flat_map(|c| (c as u32).to_le_bytes()));
                b.extend(std::iter::repeat_n(0u8, (rong - n) * 4));
            }
            (format!("<U{rong}"), b)
        }
    }
}

/// Mã hoá một mảng thành file npy (v1).
pub fn npy_bytes(m: &MangNd) -> Vec<u8> {
    let (descr, b) = ma_hoa(&m.du_lieu);
    let h = format!("{{'descr': '{descr}', 'fortran_order': False, 'shape': {}, }}", chuoi_hinh(&m.hinh));
    npy_tu_header(&h, &b)
}

/// Mã hoá nhiều mảng thành npz (mỗi khoá thành `<khoa>.npy`); `nen` = deflate, không thì stored.
/// Mọi mục ghi zip64 như `np.savez` (force_zip64).
pub fn npz_bytes(mang: &[(&str, MangNd)], nen: bool) -> Vec<u8> {
    let cach = if nen { CompressionMethod::Deflated } else { CompressionMethod::Stored };
    let tc = SimpleFileOptions::default().compression_method(cach).large_file(true);
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    for (k, m) in mang {
        z.start_file(format!("{k}.npy"), tc).expect("ghi zip trong bộ nhớ không lỗi");
        z.write_all(&npy_bytes(m)).expect("ghi zip trong bộ nhớ không lỗi");
    }
    z.finish().expect("đóng zip trong bộ nhớ không lỗi").into_inner()
}
