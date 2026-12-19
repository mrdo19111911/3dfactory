//! GLB mẫu cho test đọc UV/vật liệu/ảnh/mảnh: dựng bằng chính phần GHI của `xuong-glb` (`BoDem`, `them_anh`).
//! 5 nút: gốc "goc" (TRS) có hai con "a" (mesh 0: hai primitive) và "b" (mesh 1, scale âm → định thức < 0),
//! nút gốc "c" (mesh 2: không UV, không vật liệu, có tam giác suy biến), nút "ngoai" ngoài scene.
#![allow(dead_code)]
use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};
use xuong_glb::kieu::{BoDem, Dich, KieuPhan};

pub const DINH_A: [f32; 9] = [0., 0., 0., 1., 0., 0., 0., 1., 0.];
pub const UV_A: [f32; 6] = [0., 0., 1., 0., 0., 1.];
pub const DINH_A2: [f32; 12] = [0., 0., 0., 1., 0., 0., 0., 1., 0., 1., 1., 0.];
pub const UV_A2: [f32; 8] = [0.25, 0.5, 0.75, 0.5, 0.25, 1.5, -0.5, 0.125];
pub const CS_A2: [u16; 6] = [0, 1, 2, 2, 1, 3];
pub const DINH_B: [f32; 9] = [0., 0., 0., 2., 0., 0., 0., 0., 2.];
pub const UV_B: [f32; 6] = [0.5, 0.5, 0.25, 0.75, 0.125, 0.0625];
pub const DINH_C: [f32; 9] = [0., 0., 0., 1., 0., 1., 0., 2., 0.];
pub const CS_C: [u32; 6] = [0, 1, 2, 0, 0, 0];

/// Phép biến đổi thế giới mong đợi của hai nút con của "goc": (a, b).
pub fn the_gioi_ab() -> (Mat4, Mat4) {
    let goc = Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(1., 2., 3.));
    (goc, goc * Mat4::from_scale_rotation_translation(Vec3::new(-1., 1., 1.), Quat::IDENTITY, Vec3::new(0., 0., 1.)))
}

/// Phần JSON (đã có accessor/bufferView do `BoDem` điền khi đóng gói) + bộ đệm: để test hỏng sửa JSON rồi đóng gói lại.
pub fn dung(png: &[u8], jpeg: &[u8]) -> (BoDem, Value) {
    let mut bo = BoDem::moi();
    let v3 = |bo: &mut BoDem, d: &[f32]| bo.them_f32(d, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let (pa, pa2, pb, pc) = (v3(&mut bo, &DINH_A), v3(&mut bo, &DINH_A2), v3(&mut bo, &DINH_B), v3(&mut bo, &DINH_C));
    let v2 = |bo: &mut BoDem, d: &[f32]| bo.them_f32(d, KieuPhan::Vec2, Some(Dich::Dinh), false).unwrap();
    let (ua, ua2, ub) = (v2(&mut bo, &UV_A), v2(&mut bo, &UV_A2), v2(&mut bo, &UV_B));
    let cs_a = bo.them_u16(&[0, 1, 2], KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    let cs_a2 = bo.them_u16(&CS_A2, KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    let cs_c = bo.them_u32(&CS_C, KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap();
    let (va, vb) = (bo.them_anh(png, "image/png").unwrap(), bo.them_anh(jpeg, "image/jpeg").unwrap());
    let js = json!({
        "asset": { "version": "2.0" }, "scene": 0, "scenes": [{ "nodes": [0, 3] }],
        "nodes": [
            { "name": "goc", "translation": [1., 2., 3.], "rotation": [0., 0., Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).z, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).w],
              "scale": [2., 2., 2.], "children": [1, 2] },
            { "name": "a", "mesh": 0 },
            { "name": "b", "mesh": 1, "scale": [-1., 1., 1.], "translation": [0., 0., 1.] },
            { "name": "c", "mesh": 2, "translation": [5., 0., 0.] },
            { "name": "ngoai", "mesh": 0, "translation": [9., 9., 9.] },
        ],
        "meshes": [
            { "primitives": [
                { "attributes": { "POSITION": pa, "TEXCOORD_0": ua }, "indices": cs_a, "material": 0 },
                { "attributes": { "POSITION": pa2, "TEXCOORD_0": ua2 }, "indices": cs_a2, "material": 1 } ] },
            { "primitives": [{ "attributes": { "POSITION": pb, "TEXCOORD_0": ub }, "material": 0 }] },
            { "primitives": [{ "attributes": { "POSITION": pc }, "indices": cs_c }] },
        ],
        "materials": [
            { "name": "do", "pbrMetallicRoughness": { "baseColorFactor": [0.5, 0.25, 0.125, 0.75], "baseColorTexture": { "index": 0 },
              "metallicFactor": 0.25, "roughnessFactor": 0.75 }, "alphaMode": "MASK", "alphaCutoff": 0.4, "doubleSided": true },
            { "name": "xanh", "pbrMetallicRoughness": { "metallicRoughnessTexture": { "index": 1 } },
              "normalTexture": { "index": 2 }, "alphaMode": "BLEND" },
        ],
        "textures": [{ "source": 0 }, { "source": 1 }, { "source": 0 }],
        "images": [{ "bufferView": va, "mimeType": "image/png" }, { "bufferView": vb, "mimeType": "image/jpeg" }],
    });
    (bo, js)
}

pub fn glb(png: &[u8], jpeg: &[u8]) -> Vec<u8> {
    let (bo, js) = dung(png, jpeg);
    bo.dong_goi(js).unwrap()
}
