//! Tách vỏ GLB thành (JSON, BIN) theo glTF 2.0 mục "GLB File Format Specification". Viết tay, độc lập bộ ghi.

use crate::kieu::{LoiVrm, MaLoi, TaiLieu};

const MAGIC: u32 = 0x4654_6C67; // "glTF"
const LOAI_JSON: u32 = 0x4E4F_534A; // "JSON"
const LOAI_BIN: u32 = 0x004E_4942; // "BIN\0"

fn u32_tai(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn loi(ma: MaLoi, mo_ta: impl Into<String>) -> LoiVrm {
    LoiVrm::moi(ma, "", mo_ta)
}

/// Tách GLB. Chunk đầu bắt buộc là JSON; chunk thứ hai nếu là BIN thì lấy; chunk lạ phía sau bỏ qua (đặc tả cho phép).
pub fn tach(b: &[u8]) -> Result<TaiLieu, LoiVrm> {
    if b.len() < 12 {
        return Err(loi(MaLoi::GltfDoDai, format!("tệp chỉ {} byte (< 12)", b.len())));
    }
    if u32_tai(b, 0) != MAGIC {
        return Err(loi(MaLoi::GltfMagic, "4 byte đầu không phải 'glTF'"));
    }
    let phien_ban = u32_tai(b, 4);
    if phien_ban != 2 {
        return Err(loi(MaLoi::GltfMagic, format!("version GLB = {phien_ban}, cần 2")));
    }
    let do_dai = u32_tai(b, 8) as usize;
    if do_dai != b.len() {
        return Err(loi(MaLoi::GltfDoDai, format!("header ghi {do_dai} byte, tệp có {}", b.len())));
    }
    let mut vi_tri = 12;
    let mut json = None;
    let mut bin = Vec::new();
    let mut thu_tu = 0;
    while vi_tri < b.len() {
        if vi_tri + 8 > b.len() {
            return Err(loi(MaLoi::GltfChunk, format!("đầu chunk {thu_tu} bị cắt cụt")));
        }
        let dai = u32_tai(b, vi_tri) as usize;
        let loai = u32_tai(b, vi_tri + 4);
        let dau = vi_tri + 8;
        let cuoi = dau.checked_add(dai).filter(|&c| c <= b.len());
        let Some(cuoi) = cuoi else {
            return Err(loi(MaLoi::GltfChunk, format!("chunk {thu_tu} dài {dai} vượt cuối tệp")));
        };
        if dai % 4 != 0 {
            return Err(loi(MaLoi::GltfChunk, format!("chunk {thu_tu} dài {dai}, không căn 4 byte")));
        }
        match (thu_tu, loai) {
            (0, LOAI_JSON) => json = Some(&b[dau..cuoi]),
            (0, _) => return Err(loi(MaLoi::GltfChunk, "chunk đầu không phải JSON")),
            (1, LOAI_BIN) => bin = b[dau..cuoi].to_vec(),
            (_, LOAI_JSON) => return Err(loi(MaLoi::GltfChunk, "có hơn một chunk JSON")),
            (_, LOAI_BIN) => return Err(loi(MaLoi::GltfChunk, "chunk BIN không đứng ngay sau JSON")),
            _ => {}
        }
        vi_tri = cuoi;
        thu_tu += 1;
    }
    let Some(json_byte) = json else {
        return Err(loi(MaLoi::GltfChunk, "không có chunk JSON"));
    };
    let chu = std::str::from_utf8(json_byte).map_err(|e| loi(MaLoi::GltfJson, format!("JSON không phải UTF-8: {e}")))?;
    let json = serde_json::from_str(chu).map_err(|e| loi(MaLoi::GltfJson, format!("JSON hỏng: {e}")))?;
    Ok(TaiLieu { json, bin })
}

#[cfg(test)]
mod thu {
    use super::*;

    fn glb(json: &str, bin: &[u8]) -> Vec<u8> {
        let mut j = json.as_bytes().to_vec();
        while j.len() % 4 != 0 { j.push(b' '); }
        let tong = 12 + 8 + j.len() + if bin.is_empty() { 0 } else { 8 + bin.len() };
        let mut v = Vec::new();
        for x in [MAGIC, 2, tong as u32, j.len() as u32, LOAI_JSON] { v.extend(x.to_le_bytes()); }
        v.extend(&j);
        if !bin.is_empty() {
            for x in [bin.len() as u32, LOAI_BIN] { v.extend(x.to_le_bytes()); }
            v.extend(bin);
        }
        v
    }

    #[test]
    fn tach_duoc_json_va_bin() {
        let tl = tach(&glb("{\"asset\":{\"version\":\"2.0\"}}", &[1, 2, 3, 4])).unwrap();
        assert_eq!(tl.json["asset"]["version"], "2.0");
        assert_eq!(tl.bin, vec![1, 2, 3, 4]);
    }

    #[test]
    fn bat_loi_vo() {
        let mut b = glb("{}", &[]);
        assert_eq!(tach(&b[..8]).unwrap_err().ma, MaLoi::GltfDoDai);
        b[0] = b'x';
        assert_eq!(tach(&b).unwrap_err().ma, MaLoi::GltfMagic);
        let mut c = glb("{}", &[]);
        c.push(0);
        assert_eq!(tach(&c).unwrap_err().ma, MaLoi::GltfDoDai);
        assert_eq!(tach(&glb("{oops", &[])).unwrap_err().ma, MaLoi::GltfJson);
    }
}
