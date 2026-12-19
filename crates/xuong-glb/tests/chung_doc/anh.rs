//! PNG 4×4 RGBA dựng tay (deflate dạng "stored", không nén) để thử đọc ảnh nhúng: có CRC32 + Adler32 đúng.
#![allow(dead_code)]

fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn adler32(b: &[u8]) -> u32 {
    let (mut a, mut s) = (1u32, 0u32);
    for &x in b {
        a = (a + x as u32) % 65521;
        s = (s + a) % 65521;
    }
    (s << 16) | a
}

fn khoi(ra: &mut Vec<u8>, loai: &[u8; 4], du: &[u8]) {
    ra.extend_from_slice(&(du.len() as u32).to_be_bytes());
    let mut c = loai.to_vec();
    c.extend_from_slice(du);
    ra.extend_from_slice(&c);
    ra.extend_from_slice(&crc32(&c).to_be_bytes());
}

/// Điểm ảnh (x, y) của ảnh thử: RGBA tất định theo `hat`.
pub fn diem(hat: u8, x: u8, y: u8) -> [u8; 4] {
    [hat.wrapping_add(x * 40), hat.wrapping_add(y * 50), x * 16 + y, 255 - y * 3]
}

/// PNG 4×4 RGBA: 16 điểm ảnh theo `diem(hat, x, y)`.
pub fn png_4x4(hat: u8) -> Vec<u8> {
    let mut tho = Vec::new();
    for y in 0..4u8 {
        tho.push(0); // bộ lọc None
        for x in 0..4u8 {
            tho.extend_from_slice(&diem(hat, x, y));
        }
    }
    let mut z = vec![0x78, 0x01, 0x01];
    z.extend_from_slice(&(tho.len() as u16).to_le_bytes());
    z.extend_from_slice(&(!(tho.len() as u16)).to_le_bytes());
    z.extend_from_slice(&tho);
    z.extend_from_slice(&adler32(&tho).to_be_bytes());
    let mut ra = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    khoi(&mut ra, b"IHDR", &[0, 0, 0, 4, 0, 0, 0, 4, 8, 6, 0, 0, 0]);
    khoi(&mut ra, b"IDAT", &z);
    khoi(&mut ra, b"IEND", &[]);
    ra
}

/// Đọc lại điểm ảnh từ PNG do `png_4x4` dựng (giải stored-block); None nếu không đúng dạng.
pub fn doc_diem(png: &[u8]) -> Option<Vec<[u8; 4]>> {
    let i = png.windows(4).position(|w| w == b"IDAT")?;
    let n = u32::from_be_bytes(png[i - 4..i].try_into().ok()?) as usize;
    let z = png.get(i + 4..i + 4 + n)?;
    let du = z.get(7..7 + 68)?;
    Some((0..16).map(|k| { let (y, x) = (k / 4, k % 4); let o = y * 17 + 1 + x * 4; [du[o], du[o + 1], du[o + 2], du[o + 3]] }).collect())
}

/// Byte giả JPEG (chỉ cần chữ ký FF D8 FF): crate không giải mã nên chỉ kiểm giữ nguyên byte.
pub fn jpeg_gia() -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00];
    v.extend((0..37u8).map(|i| i.wrapping_mul(7)));
    v.extend_from_slice(&[0xFF, 0xD9]);
    v
}
