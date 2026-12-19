//! Ghi/đọc PNG bằng crate `png`. Ghi luôn RGBA8; đọc mọi kiểu (RGBA/RGB/xám/xám+alpha/bảng màu, 1–16 bit)
//! rồi đổi về RGBA8.
//!
//! Quy ước cờ `srgb`: ảnh sRGB ghi kèm khối `sRGB`; ảnh tuyến tính ghi khối `gAMA` = 1,0. Khi đọc, ảnh chỉ
//! được coi là tuyến tính nếu không có khối `sRGB` và có `gAMA` = 1,0 (ảnh ngoài mặc định là sRGB).

use crate::kieu::{kiem_bat_bien, LoiAnh};
use ::png::{BitDepth, ColorType, Compression, Decoder, Encoder, ScaledFloat, SrgbRenderingIntent};
use ::png::Transformations;
use std::io::Cursor;
use xuong_kieu::vat_lieu::{Anh, AnhRgba8};

/// Chữ ký 8 byte đầu mọi tệp PNG.
pub const CHU_KY_PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Mã hoá ảnh RGBA8 thành byte PNG (nén nhanh).
pub fn ghi_png(a: &AnhRgba8) -> Result<Vec<u8>, LoiAnh> {
    kiem_bat_bien(a)?;
    if a.rong == 0 || a.cao == 0 {
        return Err(LoiAnh::Png("PNG không chứa được ảnh rỗng (rộng hoặc cao = 0)".into()));
    }
    let mut ra = Vec::new();
    {
        let mut ma = Encoder::new(&mut ra, a.rong, a.cao);
        ma.set_color(ColorType::Rgba);
        ma.set_depth(BitDepth::Eight);
        ma.set_compression(Compression::Fast);
        if a.srgb {
            ma.set_source_srgb(SrgbRenderingIntent::Perceptual);
        } else {
            ma.set_source_gamma(ScaledFloat::new(1.0));
        }
        let mut ghi = ma.write_header().map_err(|e| LoiAnh::Png(e.to_string()))?;
        ghi.write_image_data(&a.dl).map_err(|e| LoiAnh::Png(e.to_string()))?;
        ghi.finish().map_err(|e| LoiAnh::Png(e.to_string()))?;
    }
    Ok(ra)
}

/// Trần số điểm ảnh khi đọc PNG: 2^28 điểm (≈ 268 triệu, 16384², RGBA8 = 1 GiB). Ảnh lớn hơn coi là hỏng/gian.
pub const TRAN_DIEM_PNG: u64 = 1 << 28;
/// Tỉ lệ nén tối đa của deflate (≈ 1032:1): dữ liệu giải nén không thể dài hơn số byte nén × tỉ lệ này.
pub const TI_LE_NEN_TOI_DA: usize = 1032;

/// Kiểm cỡ khai trong IHDR TRƯỚC khi cấp phát bộ đệm: chặn tệp nhỏ khai cỡ khổng lồ (bom bộ nhớ).
/// Từ chối khi rộng·cao > `TRAN_DIEM_PNG`, hoặc khi dữ liệu thô cần (`raw_bytes`, chưa biến đổi) vượt
/// `số byte tệp × TI_LE_NEN_TOI_DA` — không dòng deflate nào nở được nhiều như vậy.
fn kiem_co_khai(info: &::png::Info, so_byte: usize) -> Result<(), LoiAnh> {
    let diem = info.width as u64 * info.height as u64;
    if diem > TRAN_DIEM_PNG {
        return Err(LoiAnh::Hong(format!(
            "PNG khai {}×{} = {diem} điểm, vượt trần {TRAN_DIEM_PNG}",
            info.width, info.height
        )));
    }
    // diem ≤ 2^28 nên raw_bytes ≤ 2^28·8 + cao, không tràn usize 64 bit
    let tho = info.raw_bytes();
    if so_byte.checked_mul(TI_LE_NEN_TOI_DA).is_some_and(|tran| tho > tran) {
        return Err(LoiAnh::Hong(format!(
            "PNG cần {tho} byte giải nén nhưng tệp chỉ {so_byte} byte (vượt tỉ lệ nén {TI_LE_NEN_TOI_DA}:1)"
        )));
    }
    Ok(())
}

/// Giải mã byte PNG thành RGBA8. Tệp hỏng/cắt cụt → `Err`, không panic.
pub fn doc_png(byte: &[u8]) -> Result<AnhRgba8, LoiAnh> {
    if byte.len() < 8 || byte[..8] != CHU_KY_PNG {
        return Err(LoiAnh::Hong("thiếu chữ ký PNG".into()));
    }
    let mut gm = Decoder::new(Cursor::new(byte));
    gm.set_transformations(Transformations::normalize_to_color8());
    let mut doc = gm.read_info().map_err(|e| LoiAnh::Png(e.to_string()))?;
    kiem_co_khai(doc.info(), byte.len())?;
    let co = doc
        .output_buffer_size()
        .ok_or_else(|| LoiAnh::Png("ảnh quá lớn".into()))?;
    let mut buf = vec![0u8; co];
    let tt = doc.next_frame(&mut buf).map_err(|e| LoiAnh::Png(e.to_string()))?;
    // đọc tới IEND để tệp cụt phần đuôi cũng bị bắt
    doc.finish().map_err(|e| LoiAnh::Png(e.to_string()))?;
    let (rong, cao) = (tt.width, tt.height);
    let info = doc.info();
    let tuyen_tinh = info.srgb.is_none()
        && info.gama_chunk.is_some_and(|g| (g.into_scaled() as i64 - 100_000).abs() <= 100);
    let n = rong as usize * cao as usize;
    let dong = tt.line_size;
    let dl = doi_rgba8(&buf, tt.color_type, n, rong as usize, dong)?;
    Ok(AnhRgba8 { rong, cao, dl, srgb: !tuyen_tinh })
}

/// Đổi dữ liệu 8 bit đã giải mã (từng dòng dài `dong` byte) sang RGBA8 liền.
fn doi_rgba8(
    buf: &[u8],
    mau: ColorType,
    n: usize,
    rong: usize,
    dong: usize,
) -> Result<Vec<u8>, LoiAnh> {
    let kenh = match mau {
        ColorType::Grayscale => 1,
        ColorType::GrayscaleAlpha => 2,
        ColorType::Rgb => 3,
        ColorType::Rgba => 4,
        ColorType::Indexed => return Err(LoiAnh::Png("bảng màu chưa được mở rộng".into())),
    };
    if rong == 0 {
        return Ok(Vec::new());
    }
    let mut ra = Vec::with_capacity(n * 4);
    for d in buf.chunks(dong).take(n / rong) {
        let d = d.get(..rong * kenh).ok_or_else(|| LoiAnh::Png("dòng ảnh thiếu byte".into()))?;
        for p in d.chunks_exact(kenh) {
            let px = match kenh {
                1 => [p[0], p[0], p[0], 255],
                2 => [p[0], p[0], p[0], p[1]],
                3 => [p[0], p[1], p[2], 255],
                _ => [p[0], p[1], p[2], p[3]],
            };
            ra.extend_from_slice(&px);
        }
    }
    if ra.len() != n * 4 {
        return Err(LoiAnh::Png("thiếu dữ liệu điểm ảnh".into()));
    }
    Ok(ra)
}

/// Lấy điểm ảnh RGBA8 từ `Anh` (thô → sao chép; PNG → giải mã; JPEG → `Err`, chưa hỗ trợ).
pub fn ra_rgba8(anh: &Anh) -> Result<AnhRgba8, LoiAnh> {
    match anh {
        Anh::Tho(a) => {
            kiem_bat_bien(a)?;
            Ok(a.clone())
        }
        Anh::Ma { byte, mime } if mime == "image/png" => doc_png(byte),
        Anh::Ma { mime, .. } => Err(LoiAnh::Hong(format!("chưa giải mã được kiểu {mime}"))),
    }
}

/// Mã hoá ảnh thô thành `Anh::Ma` PNG (để nhúng vào GLB).
pub fn thanh_png(a: &AnhRgba8) -> Result<Anh, LoiAnh> {
    Ok(Anh::Ma { byte: ghi_png(a)?, mime: "image/png".into() })
}
