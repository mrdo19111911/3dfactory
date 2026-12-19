//! Vật liệu PBR metallic-roughness + ảnh (baseColor/normal/ORM), sampler, image.mimeType.
//! Mã hoá PNG dùng `xuong-anh` (KIEM-1.5); ảnh `Anh::Ma` ghi thẳng; ảnh trùng byte chỉ ghi MỘT lần.
//!
//! Sampler duy nhất: phóng LINEAR, thu nhỏ LINEAR_MIPMAP_LINEAR, lặp (REPEAT) hai trục. Mỗi ảnh được tham chiếu
//! có đúng một texture; ảnh không vật liệu nào dùng thì không vào `images`/`textures`.

use crate::kieu::{AnhMa, LoiXuat, VatLieuJson};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use xuong_glb::kieu::BoDem;
use xuong_kieu::kieu::{Anh, CheDoAlpha, MoTaVatLieu};

/// XUAT-2.9 — vật liệu mặc định khi gói không có vật liệu: tên "da", mau_goc (0.80, 0.62, 0.52, 1), kim loại 0,
/// nhám 0.6, một mặt (như Python `ghi_glb`). Đã viết thật.
pub fn mac_dinh() -> MoTaVatLieu {
    MoTaVatLieu { ten: "da".into(), mau_goc: [0.80, 0.62, 0.52, 1.0], nham: 0.6, ..Default::default() }
}

/// XUAT-2.9 — chuẩn bị ảnh để nhúng: `Ma` giữ nguyên byte (mime phải là png/jpeg); `Tho` thu nhỏ nếu cạnh >
/// `canh_toi_da` rồi mã hoá PNG. Pass: gltf crate đọc ra ảnh đúng từng byte.
pub fn chuan_bi_anh(anh: &[Anh], canh_toi_da: u32) -> Result<Vec<AnhMa>, LoiXuat> {
    anh.iter()
        .enumerate()
        .map(|(i, a)| match a {
            Anh::Ma { byte, mime } => {
                if mime != "image/png" && mime != "image/jpeg" {
                    return Err(LoiXuat::DauVaoSai(format!("ảnh {i}: mime '{mime}' (chỉ image/png, image/jpeg)")));
                }
                Ok(AnhMa { byte: byte.clone(), mime: mime.clone() })
            }
            Anh::Tho(t) => {
                let nho;
                let t = if t.rong.max(t.cao) > canh_toi_da {
                    nho = xuong_anh::mip::thu_nho(t, canh_toi_da);
                    &nho
                } else {
                    t
                };
                let byte = xuong_anh::png::ghi_png(t).map_err(|e| LoiXuat::DauVaoSai(format!("ảnh {i}: {e}")))?;
                Ok(AnhMa { byte, mime: "image/png".into() })
            }
        })
        .collect()
}

/// XUAT-2.9 (thêm) — nhúng các ảnh đã mã hoá vào `dem`, trả bufferView từng ảnh. Ảnh trùng byte + mime với ảnh
/// trước dùng lại bufferView cũ (chỉ ghi một lần). Lỗi tầng GLB (chữ ký PNG/JPEG sai) → `LoiXuat::Glb`.
pub fn them_vao_dem(dem: &mut BoDem, anh: &[AnhMa]) -> Result<Vec<u32>, LoiXuat> {
    let mut da_co: HashMap<(&str, &[u8]), u32> = HashMap::with_capacity(anh.len());
    let mut view = Vec::with_capacity(anh.len());
    for (i, a) in anh.iter().enumerate() {
        let khoa = (a.mime.as_str(), a.byte.as_slice());
        let v = match da_co.get(&khoa) {
            Some(&v) => v,
            None => {
                let v = dem.them_anh(&a.byte, &a.mime).map_err(|e| LoiXuat::Glb(format!("ảnh {i}: {e}")))?;
                da_co.insert(khoa, v);
                v
            }
        };
        view.push(v);
    }
    Ok(view)
}

/// Bảng tra texture: ảnh i → chỉ số texture; tạo lười, mỗi (bufferView) một image, mỗi image một texture.
struct BangAnh<'a> {
    view: &'a [u32],
    mime: &'a [&'a str],
    anh_cua_view: HashMap<u32, usize>,
    texture_cua_anh: HashMap<usize, usize>,
    out: VatLieuJson,
}

impl BangAnh<'_> {
    fn texture(&mut self, ten_vl: &str, loai: &str, i: Option<u32>) -> Result<Option<Value>, LoiXuat> {
        let Some(i) = i else { return Ok(None) };
        let i = i as usize;
        let (Some(&v), Some(&m)) = (self.view.get(i), self.mime.get(i)) else {
            return Err(LoiXuat::DauVaoSai(format!("vật liệu '{ten_vl}': {loai} trỏ ảnh {i}, chỉ có {}", self.view.len())));
        };
        let anh = *self.anh_cua_view.entry(v).or_insert_with(|| {
            self.out.images.push(json!({ "bufferView": v, "mimeType": m }));
            self.out.images.len() - 1
        });
        let t = *self.texture_cua_anh.entry(anh).or_insert_with(|| {
            self.out.textures.push(json!({ "sampler": 0, "source": anh }));
            self.out.textures.len() - 1
        });
        Ok(Some(json!({ "index": t })))
    }
}

fn so_huu_han(vl: &MoTaVatLieu) -> bool {
    vl.mau_goc.iter().chain([&vl.kim_loai, &vl.nham]).all(|x| x.is_finite())
}

fn mot_vat_lieu(vl: &MoTaVatLieu, b: &mut BangAnh) -> Result<Value, LoiXuat> {
    if !so_huu_han(vl) {
        return Err(LoiXuat::DauVaoSai(format!("vật liệu '{}': hệ số không hữu hạn", vl.ten)));
    }
    let f = |x: f32| json!(x as f64);
    let mut pbr = Map::new();
    pbr.insert("baseColorFactor".into(), Value::Array(vl.mau_goc.iter().map(|&x| f(x)).collect()));
    pbr.insert("metallicFactor".into(), f(vl.kim_loai));
    pbr.insert("roughnessFactor".into(), f(vl.nham));
    if let Some(t) = b.texture(&vl.ten, "anh_mau", vl.anh_mau)? {
        pbr.insert("baseColorTexture".into(), t);
    }
    if let Some(t) = b.texture(&vl.ten, "anh_kim_nham", vl.anh_kim_nham)? {
        pbr.insert("metallicRoughnessTexture".into(), t);
    }
    let mut o = Map::new();
    o.insert("name".into(), json!(vl.ten));
    o.insert("doubleSided".into(), json!(vl.hai_mat));
    o.insert("pbrMetallicRoughness".into(), Value::Object(pbr));
    if let Some(t) = b.texture(&vl.ten, "anh_phap", vl.anh_phap)? {
        o.insert("normalTexture".into(), t);
    }
    match vl.alpha {
        CheDoAlpha::Duc => {}
        CheDoAlpha::Cat(c) if c.is_finite() => {
            o.insert("alphaMode".into(), json!("MASK"));
            o.insert("alphaCutoff".into(), f(c));
        }
        CheDoAlpha::Cat(_) => return Err(LoiXuat::DauVaoSai(format!("vật liệu '{}': alphaCutoff không hữu hạn", vl.ten))),
        CheDoAlpha::Tron => {
            o.insert("alphaMode".into(), json!("BLEND"));
        }
    }
    Ok(Value::Object(o))
}

/// XUAT-2.9 — JSON materials/textures/samplers/images. `view_anh[i]` = bufferView của ảnh i (bo_glb đã thêm vào
/// BoDem), `mime[i]` tương ứng. Vật liệu trỏ ảnh không có → `DauVaoSai`. `vat_lieu` rỗng → dùng `mac_dinh()`.
/// Pass: gltf crate đọc ra ảnh đúng từng byte; không vật liệu → "da" (0.80, 0.62, 0.52, 1).
pub fn json(vat_lieu: &[MoTaVatLieu], view_anh: &[u32], mime: &[&str]) -> Result<VatLieuJson, LoiXuat> {
    if view_anh.len() != mime.len() {
        return Err(LoiXuat::DauVaoSai(format!("{} bufferView ảnh nhưng {} mime", view_anh.len(), mime.len())));
    }
    let mac = [mac_dinh()];
    let ds = if vat_lieu.is_empty() { &mac[..] } else { vat_lieu };
    let mut b = BangAnh {
        view: view_anh,
        mime,
        anh_cua_view: HashMap::new(),
        texture_cua_anh: HashMap::new(),
        out: VatLieuJson::default(),
    };
    for vl in ds {
        let j = mot_vat_lieu(vl, &mut b)?;
        b.out.materials.push(j);
    }
    let mut ra = b.out;
    if !ra.textures.is_empty() {
        ra.samplers.push(json!({ "magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497 }));
    }
    Ok(ra)
}
