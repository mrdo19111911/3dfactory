//! Tách GLB 2.0 → (JSON đã parse, BIN). Kiểm magic, phiên bản, độ dài, căn 4, kiểu chunk.
use crate::dong_goi::{KIEU_BIN, KIEU_JSON, MAGIC};
use crate::kieu::{GlbTho, LoiGlb};

/// Đọc u32 little-endian tại `i` (người gọi đã chắc đủ byte).
fn u32_tai(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Một chunk: (kiểu, khoảng byte dữ liệu). Kiểm đủ 8 byte đầu chunk, độ dài căn 4, không tràn file.
fn doc_chunk(b: &[u8], dau: usize, so: usize) -> Result<(u32, std::ops::Range<usize>), LoiGlb> {
    if dau + 8 > b.len() {
        return Err(LoiGlb::ChunkTran { chunk: so });
    }
    let dai = u32_tai(b, dau);
    let kieu = u32_tai(b, dau + 4);
    if dai % 4 != 0 {
        return Err(LoiGlb::KhongCan4 { chunk: so, dai });
    }
    let cuoi = (dau + 8).checked_add(dai as usize).filter(|&c| c <= b.len());
    match cuoi {
        Some(c) => Ok((kieu, dau + 8..c)),
        None => Err(LoiGlb::ChunkTran { chunk: so }),
    }
}

/// Kiểm header 12 byte; trả độ dài tổng.
fn kiem_header(b: &[u8]) -> Result<usize, LoiGlb> {
    if b.len() < 12 {
        return Err(LoiGlb::QuaNgan { can: 12, co: b.len() });
    }
    let magic = u32_tai(b, 0);
    if magic != MAGIC {
        return Err(LoiGlb::SaiMagic(magic));
    }
    let phien_ban = u32_tai(b, 4);
    if phien_ban != 2 {
        return Err(LoiGlb::SaiPhienBan(phien_ban));
    }
    let header = u32_tai(b, 8);
    if header as usize != b.len() {
        return Err(LoiGlb::SaiDoDai { header, thuc: b.len() });
    }
    if b.len() < 20 {
        return Err(LoiGlb::QuaNgan { can: 20, co: b.len() });
    }
    Ok(b.len())
}

pub(crate) fn tach(b: &[u8]) -> Result<GlbTho, LoiGlb> {
    let tong = kiem_header(b)?;
    let (kieu, vung_js) = doc_chunk(b, 12, 0)?;
    if kieu != KIEU_JSON {
        return Err(LoiGlb::SaiKieuChunk { chunk: 0, kieu });
    }
    let chu = std::str::from_utf8(&b[vung_js.clone()]).map_err(|e| LoiGlb::JsonHong(format!("không phải UTF-8: {e}")))?;
    let json = serde_json::from_str(chu).map_err(|e| LoiGlb::JsonHong(e.to_string()))?;
    let mut bin = Vec::new();
    if vung_js.end < tong {
        let (kieu, vung) = doc_chunk(b, vung_js.end, 1)?;
        if kieu != KIEU_BIN {
            return Err(LoiGlb::SaiKieuChunk { chunk: 1, kieu });
        }
        bin = b[vung].to_vec();
    }
    Ok(GlbTho { json, bin })
}

#[cfg(test)]
#[path = "tach_thu.rs"]
mod thu;
