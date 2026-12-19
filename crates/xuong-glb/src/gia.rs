//! Dữ liệu giả: ba GLB nhỏ dựng bằng `BoDem` để thử độc lập (crate gltf phải đọc Ok).
//! - `glb_tam_giac`: 1 tam giác, đúng 1 accessor (POSITION, không chỉ số).
//! - `glb_da_hai_xuong`: hình chữ nhật 4 đỉnh, chỉ số u16, skin 2 xương (JOINTS_0 u8, WEIGHTS_0 f32, IBM MAT4).
//! - `glb_hinh_bien_dang`: 1 tam giác, chỉ số u32, 1 nút gạt ĐẶC "phong" (extras.targetNames).
use crate::kieu::{BoDem, Dich, KieuPhan, Value};
use serde_json::json;

/// Đỉnh tam giác (x, y, z phẳng).
pub const DINH_TAM_GIAC: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
/// Đỉnh hình chữ nhật 1 × 2 m của GLB có da.
pub const DINH_DA: [f32; 12] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 1.0, 2.0, 0.0];
pub const CHI_SO_DA: [u16; 6] = [0, 1, 2, 2, 1, 3];
pub const KHOP_DA: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0];
pub const TRONG_SO_DA: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0];
/// Delta của nút gạt "phong": chỉ đỉnh 2 nhô ra +z 0,5 m.
pub const DELTA_PHONG: [f32; 9] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5];
pub const CHI_SO_HINH: [u32; 3] = [0, 1, 2];

fn tai_san() -> Value {
    json!({ "version": "2.0", "generator": "xuong-glb gia" })
}

/// Ma trận 4×4 cột chính: tịnh tiến (x, y, z).
fn tinh_tien(x: f32, y: f32, z: f32) -> [f32; 16] {
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0]
}

/// GLB 1 tam giác, 1 accessor.
pub fn glb_tam_giac() -> Vec<u8> {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&DINH_TAM_GIAC, KieuPhan::Vec3, Some(Dich::Dinh), true).expect("gia: POSITION");
    let js = json!({
        "asset": tai_san(), "scene": 0, "scenes": [{ "nodes": [0] }],
        "nodes": [{ "name": "tam_giac", "mesh": 0 }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": vt } }] }],
    });
    bo.dong_goi(js).expect("gia: đóng gói tam giác")
}

/// GLB có da: nút 0 = lưới + skin, nút 1 "goc" (gốc), nút 2 "con" cao 1 m.
pub fn glb_da_hai_xuong() -> Vec<u8> {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&DINH_DA, KieuPhan::Vec3, Some(Dich::Dinh), true).expect("gia: POSITION");
    let khop = bo.them_u8(&KHOP_DA, KieuPhan::Vec4, Some(Dich::Dinh), false).expect("gia: JOINTS_0");
    let ts = bo.them_f32(&TRONG_SO_DA, KieuPhan::Vec4, Some(Dich::Dinh), false).expect("gia: WEIGHTS_0");
    let cs = bo.them_u16(&CHI_SO_DA, KieuPhan::Scalar, Some(Dich::ChiSo), false).expect("gia: chỉ số");
    let mut ibm = tinh_tien(0.0, 0.0, 0.0).to_vec();
    ibm.extend_from_slice(&tinh_tien(0.0, -1.0, 0.0));
    let nb = bo.them_f32(&ibm, KieuPhan::Mat4, None, false).expect("gia: IBM");
    let js = json!({
        "asset": tai_san(), "scene": 0, "scenes": [{ "nodes": [0, 1] }],
        "nodes": [
            { "name": "luoi", "mesh": 0, "skin": 0 },
            { "name": "goc", "children": [2] },
            { "name": "con", "translation": [0.0, 1.0, 0.0] },
        ],
        "skins": [{ "joints": [1, 2], "inverseBindMatrices": nb, "skeleton": 1 }],
        "meshes": [{ "primitives": [{
            "attributes": { "POSITION": vt, "JOINTS_0": khop, "WEIGHTS_0": ts }, "indices": cs,
        }] }],
    });
    bo.dong_goi(js).expect("gia: đóng gói da")
}

/// GLB 1 tam giác + 1 nút gạt đặc.
pub fn glb_hinh_bien_dang() -> Vec<u8> {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&DINH_TAM_GIAC, KieuPhan::Vec3, Some(Dich::Dinh), true).expect("gia: POSITION");
    let cs = bo.them_u32(&CHI_SO_HINH, KieuPhan::Scalar, Some(Dich::ChiSo), false).expect("gia: chỉ số");
    let dt = bo.them_f32(&DELTA_PHONG, KieuPhan::Vec3, Some(Dich::Dinh), true).expect("gia: delta");
    let js = json!({
        "asset": tai_san(), "scene": 0, "scenes": [{ "nodes": [0] }],
        "nodes": [{ "name": "mat", "mesh": 0 }],
        "meshes": [{
            "primitives": [{ "attributes": { "POSITION": vt }, "indices": cs, "targets": [{ "POSITION": dt }] }],
            "weights": [0.0], "extras": { "targetNames": ["phong"] },
        }],
    });
    bo.dong_goi(js).expect("gia: đóng gói nút gạt")
}

/// Ba GLB giả kèm tên (để test lặp).
pub fn ba_glb_gia() -> [(&'static str, Vec<u8>); 3] {
    [("tam_giac", glb_tam_giac()), ("da_hai_xuong", glb_da_hai_xuong()), ("hinh_bien_dang", glb_hinh_bien_dang())]
}
