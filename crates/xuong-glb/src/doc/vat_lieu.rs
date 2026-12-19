//! Vật liệu PBR → `MoTaVatLieu` (XUAT-8.2). Chỉ số vật liệu trong kết quả = chỉ số `materials[]` của glTF.
//! Ảnh (`anh.rs`) giữ nguyên byte PNG/JPEG. Chỉ số texture đọc từ JSON thô và tự kiểm: crate gltf `unwrap`
//! khi texture/ảnh thiếu trường, nên không đi qua `Texture::source()`.
use super::anh::{doc_anh, AnhDoc};
use super::Tep;
use crate::kieu::{Anh, LoiGlb, MoTaVatLieu, Value};
use xuong_kieu::kieu::CheDoAlpha;

/// Đọc vật liệu + ảnh. `anh` chỉ chứa ảnh dùng được; `anh_mau`/`anh_phap`/`anh_kim_nham` trỏ vào danh sách này.
pub(crate) fn doc_vat_lieu(t: &Tep, canh_bao: &mut Vec<String>) -> Result<(Vec<MoTaVatLieu>, Vec<Anh>), LoiGlb> {
    let AnhDoc { anh, tex_sang_anh } = doc_anh(t, canh_bao)?;
    let ds = t.json["materials"].as_array().map_or(&[][..], Vec::as_slice);
    let mut ra = Vec::with_capacity(ds.len());
    for (i, vl) in t.tai_lieu.materials().enumerate() {
        let j = ds.get(i).unwrap_or(&Value::Null);
        let pbr = vl.pbr_metallic_roughness();
        let mut m = MoTaVatLieu { ten: vl.name().unwrap_or("").to_owned(), ..Default::default() };
        let mau = pbr.base_color_factor();
        if mau.iter().all(|x| x.is_finite()) {
            m.mau_goc = mau;
        } else {
            canh_bao.push(format!("vật liệu {i}: baseColorFactor có NaN/inf, dùng trắng"));
        }
        let huu_han = |x: f32, mac: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { mac };
        m.kim_loai = huu_han(pbr.metallic_factor(), 0.0);
        m.nham = huu_han(pbr.roughness_factor(), 0.5);
        m.alpha = match vl.alpha_mode() {
            gltf::material::AlphaMode::Opaque => CheDoAlpha::Duc,
            gltf::material::AlphaMode::Mask => CheDoAlpha::Cat(huu_han(vl.alpha_cutoff().unwrap_or(0.5), 0.5)),
            gltf::material::AlphaMode::Blend => CheDoAlpha::Tron,
        };
        m.hai_mat = vl.double_sided();
        let pj = &j["pbrMetallicRoughness"];
        m.anh_mau = anh_cua(&pj["baseColorTexture"], &tex_sang_anh, i, "baseColorTexture")?;
        m.anh_kim_nham = anh_cua(&pj["metallicRoughnessTexture"], &tex_sang_anh, i, "metallicRoughnessTexture")?;
        m.anh_phap = anh_cua(&j["normalTexture"], &tex_sang_anh, i, "normalTexture")?;
        ra.push(m);
    }
    Ok((ra, anh))
}

/// Chỉ số ảnh (trong danh sách đã lọc) của một `textureInfo`; không có → None; chỉ số texture ngoài mảng → Err;
/// texture trỏ ảnh không dùng được (đã cảnh báo ở `doc_anh`) → None.
fn anh_cua(info: &Value, tex_sang_anh: &[Option<u32>], vl: usize, vi_tri: &str) -> Result<Option<u32>, LoiGlb> {
    if info.is_null() {
        return Ok(None);
    }
    let k = info["index"].as_u64().ok_or_else(|| LoiGlb::DauVaoSai(format!("vật liệu {vl}: {vi_tri}.index thiếu hoặc không phải số nguyên")))?;
    match tex_sang_anh.get(k as usize) {
        Some(a) => Ok(*a),
        None => Err(LoiGlb::DauVaoSai(format!("vật liệu {vl}: {vi_tri} trỏ texture {k}, chỉ có {}", tex_sang_anh.len()))),
    }
}
