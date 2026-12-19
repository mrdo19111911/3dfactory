//! BMP 24/32 bit không nén và PPM P6: đọc–ghi.
//! BMP 24 bit ghi giống hệt `xuong-xem` (`ve/chup.rs`) nên đọc được ảnh do cửa sổ xem chụp.
//! BMP 32 bit ghi kèm đầu V4 (BI_BITFIELDS, có mặt nạ alpha) để giữ alpha khi đọc lại.

use crate::kieu::{kiem_bat_bien, LoiAnh};
use xuong_kieu::vat_lieu::AnhRgba8;

fn u16_le(b: &[u8], i: usize) -> Result<u16, LoiAnh> {
    b.get(i..i + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| hong("đầu BMP cụt"))
}
fn u32_le(b: &[u8], i: usize) -> Result<u32, LoiAnh> {
    b.get(i..i + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| hong("đầu BMP cụt"))
}
fn hong(s: &str) -> LoiAnh {
    LoiAnh::Hong(s.into())
}

/// Ghi BMP; `bit` = 24 (bỏ alpha) hoặc 32 (giữ alpha). Dòng xếp từ dưới lên, điểm B G R (A).
pub fn ghi_bmp(a: &AnhRgba8, bit: u16) -> Result<Vec<u8>, LoiAnh> {
    kiem_bat_bien(a)?;
    if bit != 24 && bit != 32 {
        return Err(hong("BMP chỉ ghi 24 hoặc 32 bit"));
    }
    let bpp = bit as usize / 8;
    let (rong, cao) = (a.rong as usize, a.cao as usize);
    let dong = (rong * bpp).div_ceil(4) * 4;
    let dau_tt: u32 = if bit == 24 { 40 } else { 108 };
    let lech = 14 + dau_tt;
    let co = lech as usize + dong * cao;
    let mut ra = Vec::with_capacity(co);
    ra.extend_from_slice(b"BM");
    ra.extend_from_slice(&(co as u32).to_le_bytes());
    ra.extend_from_slice(&[0; 4]);
    ra.extend_from_slice(&lech.to_le_bytes());
    ra.extend_from_slice(&dau_tt.to_le_bytes());
    ra.extend_from_slice(&(a.rong as i32).to_le_bytes());
    ra.extend_from_slice(&(a.cao as i32).to_le_bytes());
    ra.extend_from_slice(&1u16.to_le_bytes());
    ra.extend_from_slice(&bit.to_le_bytes());
    ra.extend_from_slice(&(if bit == 24 { 0u32 } else { 3 }).to_le_bytes());
    ra.extend_from_slice(&((dong * cao) as u32).to_le_bytes());
    ra.extend_from_slice(&[0x13, 0x0B, 0, 0, 0x13, 0x0B, 0, 0]); // 72 dpi
    ra.extend_from_slice(&[0; 8]);
    if bit == 32 {
        for m in [0x00FF_0000u32, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000] {
            ra.extend_from_slice(&m.to_le_bytes());
        }
        ra.extend_from_slice(b"BGRs"); // LCS_sRGB (ghi ngược theo little-endian)
        ra.resize(ra.len() + 48, 0); // điểm cuối + gamma: bỏ qua
    }
    for y in (0..cao).rev() {
        let d = &a.dl[y * rong * 4..(y + 1) * rong * 4];
        for p in d.as_chunks::<4>().0 {
            ra.extend_from_slice(&[p[2], p[1], p[0]]);
            if bit == 32 {
                ra.push(p[3]);
            }
        }
        ra.resize(ra.len() + dong - rong * bpp, 0);
    }
    Ok(ra)
}

/// Đọc BMP 24/32 bit không nén (BI_RGB, hoặc BI_BITFIELDS với mặt nạ BGRA chuẩn).
/// 32 bit BI_RGB mà mọi byte alpha = 0 được coi là ảnh đục (alpha 255).
pub fn doc_bmp(b: &[u8]) -> Result<AnhRgba8, LoiAnh> {
    if b.len() < 26 || &b[..2] != b"BM" {
        return Err(hong("thiếu chữ ký BM"));
    }
    let lech = u32_le(b, 10)? as usize;
    let dau_tt = u32_le(b, 14)?;
    if dau_tt < 40 {
        return Err(hong("đầu BMP kiểu cũ không hỗ trợ"));
    }
    let rong_i = u32_le(b, 18)? as i32;
    let cao_i = u32_le(b, 22)? as i32;
    let bit = u16_le(b, 28)?;
    let nen = u32_le(b, 30)?;
    if rong_i <= 0 || cao_i == 0 || cao_i == i32::MIN {
        return Err(hong("cỡ BMP sai"));
    }
    if bit != 24 && bit != 32 {
        return Err(LoiAnh::Hong(format!("BMP {bit} bit chưa hỗ trợ (chỉ 24/32)")));
    }
    let co_alpha = match nen {
        0 => false,
        3 if bit == 32 => {
            let mn = [u32_le(b, 54)?, u32_le(b, 58)?, u32_le(b, 62)?];
            if mn != [0x00FF_0000, 0x0000_FF00, 0x0000_00FF] {
                return Err(hong("mặt nạ BI_BITFIELDS không chuẩn"));
            }
            dau_tt >= 56 && u32_le(b, 66)? == 0xFF00_0000
        }
        _ => return Err(LoiAnh::Hong(format!("BMP nén kiểu {nen} chưa hỗ trợ"))),
    };
    let (rong, cao) = (rong_i as usize, cao_i.unsigned_abs() as usize);
    let bpp = bit as usize / 8;
    let dong = (rong.checked_mul(bpp).ok_or_else(|| hong("cỡ BMP quá lớn"))?).div_ceil(4) * 4;
    let can = dong.checked_mul(cao).and_then(|v| v.checked_add(lech));
    if can.is_none_or(|c| c > b.len()) {
        return Err(hong("dữ liệu điểm ảnh BMP bị cắt cụt"));
    }
    let mut dl = Vec::with_capacity(rong * cao * 4);
    for y in 0..cao {
        let nguon_y = if cao_i > 0 { cao - 1 - y } else { y };
        let d = &b[lech + nguon_y * dong..lech + nguon_y * dong + rong * bpp];
        for p in d.chunks_exact(bpp) {
            let al = if bpp == 4 { p[3] } else { 255 };
            dl.extend_from_slice(&[p[2], p[1], p[0], al]);
        }
    }
    if bit == 32 && !co_alpha && dl.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        dl.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
    }
    Ok(AnhRgba8 { rong: rong as u32, cao: cao as u32, dl, srgb: true })
}

/// Ghi PPM P6 (bỏ alpha).
pub fn ghi_ppm(a: &AnhRgba8) -> Result<Vec<u8>, LoiAnh> {
    kiem_bat_bien(a)?;
    let mut ra = format!("P6\n{} {}\n255\n", a.rong, a.cao).into_bytes();
    ra.reserve(a.dl.len() / 4 * 3);
    for p in a.dl.as_chunks::<4>().0 {
        ra.extend_from_slice(&p[..3]);
    }
    Ok(ra)
}

/// Đọc một số ASCII trong đầu PPM, bỏ khoảng trắng và chú thích `#`.
fn so_ppm(b: &[u8], i: &mut usize) -> Result<usize, LoiAnh> {
    loop {
        match b.get(*i) {
            Some(c) if c.is_ascii_whitespace() => *i += 1,
            Some(b'#') => {
                while b.get(*i).is_some_and(|&c| c != b'\n') {
                    *i += 1;
                }
            }
            Some(_) => break,
            None => return Err(hong("đầu PPM cụt")),
        }
    }
    let bd = *i;
    while b.get(*i).is_some_and(|c| c.is_ascii_digit()) {
        *i += 1;
    }
    // số dài hơn 10 chữ số → Err (không cắt rồi đọc phần còn lại thành số kế tiếp)
    if *i - bd > 10 {
        return Err(hong("số trong đầu PPM quá dài (> 10 chữ số)"));
    }
    std::str::from_utf8(&b[bd..*i])
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| hong("số trong đầu PPM sai"))
}

/// Đọc PPM P6 8 bit (maxval 1..=255, giãn về 0..255); alpha = 255.
pub fn doc_ppm(b: &[u8]) -> Result<AnhRgba8, LoiAnh> {
    if b.len() < 2 || &b[..2] != b"P6" {
        return Err(hong("thiếu chữ ký P6"));
    }
    let mut i = 2;
    let (rong, cao, max) = (so_ppm(b, &mut i)?, so_ppm(b, &mut i)?, so_ppm(b, &mut i)?);
    if !(1..=255).contains(&max) || rong == 0 || cao == 0 {
        return Err(hong("đầu PPM sai (maxval phải 1..=255, cỡ > 0)"));
    }
    if !b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        return Err(hong("thiếu khoảng trắng sau đầu PPM"));
    }
    i += 1;
    let n = rong.checked_mul(cao).and_then(|v| v.checked_mul(3)).ok_or_else(|| hong("cỡ PPM quá lớn"))?;
    let d = i.checked_add(n).and_then(|c| b.get(i..c)).ok_or_else(|| hong("dữ liệu điểm ảnh PPM bị cắt cụt"))?;
    let gian = |v: u8| ((v as usize * 255 + max / 2) / max).min(255) as u8;
    let mut dl = Vec::with_capacity(n / 3 * 4);
    for p in d.as_chunks::<3>().0 {
        dl.extend_from_slice(&[gian(p[0]), gian(p[1]), gian(p[2]), 255]);
    }
    Ok(AnhRgba8 { rong: rong as u32, cao: cao as u32, dl, srgb: true })
}
