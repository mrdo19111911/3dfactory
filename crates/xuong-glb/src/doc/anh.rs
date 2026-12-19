//! Ảnh nhúng của GLB: giữ nguyên byte PNG/JPEG (không giải mã), kiểm chữ ký đầu file.
//! Ảnh dùng uri (ngoài/data) hoặc sai chữ ký → bỏ + cảnh báo; bufferView vượt bộ đệm đã bị `kiem` chặn trước.
use super::Tep;
use crate::kieu::{Anh, LoiGlb};

/// Ảnh đã lọc + bảng texture → chỉ số trong `anh` (None = texture không có ảnh dùng được).
pub(crate) struct AnhDoc {
    pub anh: Vec<Anh>,
    pub tex_sang_anh: Vec<Option<u32>>,
}

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Mime theo chữ ký đầu file (None = không phải PNG/JPEG).
fn mime_that(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&PNG) {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else {
        None
    }
}

pub(crate) fn doc_anh(t: &Tep, canh_bao: &mut Vec<String>) -> Result<AnhDoc, LoiGlb> {
    let ds = t.json["images"].as_array().map_or(&[][..], Vec::as_slice);
    let mut anh: Vec<Anh> = Vec::new();
    let mut anh_sang_moi: Vec<Option<u32>> = vec![None; ds.len()];
    for (i, j) in ds.iter().enumerate() {
        let Some(bv) = j["bufferView"].as_u64() else {
            canh_bao.push(format!("ảnh {i}: dùng uri (ngoài/data), chưa hỗ trợ, bỏ qua"));
            continue;
        };
        let view = t.tai_lieu.views().nth(bv as usize).ok_or_else(|| LoiGlb::DauVaoSai(format!("ảnh {i}: bufferView {bv} ngoài mảng")))?;
        let bo = t.bo_dem.get(view.buffer().index()).ok_or_else(|| LoiGlb::DauVaoSai(format!("ảnh {i}: thiếu bộ đệm")))?;
        let byte = view
            .offset()
            .checked_add(view.length())
            .and_then(|c| bo.0.get(view.offset()..c))
            .ok_or_else(|| LoiGlb::DauVaoSai(format!("ảnh {i}: bufferView {bv} vượt ra ngoài bộ đệm")))?;
        let Some(mime) = mime_that(byte) else {
            canh_bao.push(format!("ảnh {i}: không phải PNG/JPEG (sai chữ ký đầu file), bỏ qua"));
            continue;
        };
        if j["mimeType"].as_str().is_some_and(|m| m != mime) {
            canh_bao.push(format!("ảnh {i}: mimeType ghi '{}' nhưng nội dung là {mime}, lấy theo nội dung", j["mimeType"].as_str().unwrap_or("")));
        }
        anh_sang_moi[i] = Some(anh.len() as u32);
        anh.push(Anh::Ma { byte: byte.to_vec(), mime: mime.to_owned() });
    }
    let mut tex_sang_anh = Vec::new();
    for (k, tx) in t.json["textures"].as_array().into_iter().flatten().enumerate() {
        let moi = match tx["source"].as_u64() {
            Some(s) => *anh_sang_moi
                .get(s as usize)
                .ok_or_else(|| LoiGlb::DauVaoSai(format!("texture {k} trỏ ảnh {s}, chỉ có {}", ds.len())))?,
            None => {
                canh_bao.push(format!("texture {k}: không có source (đuôi mở rộng?), bỏ qua"));
                None
            }
        };
        tex_sang_anh.push(moi);
    }
    Ok(AnhDoc { anh, tex_sang_anh })
}
