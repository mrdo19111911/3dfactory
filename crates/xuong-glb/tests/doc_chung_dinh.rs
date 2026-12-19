//! Hai primitive của một lưới trỏ cùng accessor đỉnh: chỉ có một bộ đỉnh, tam giác vẫn đúng chỗ.
use serde_json::json;
use xuong_glb::gia::{CHI_SO_DA, DINH_DA};
use xuong_glb::kieu::{doc, BoDem, Dich, KieuPhan};

#[test]
fn primitive_chung_accessor_khong_nhan_ban_dinh() {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&DINH_DA, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let khac = bo.them_f32(&DINH_DA, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let cs: Vec<_> = CHI_SO_DA.chunks(3).map(|t| bo.them_u16(t, KieuPhan::Scalar, Some(Dich::ChiSo), false).unwrap()).collect();
    let p = |vt: u32, cs: u32| json!({ "attributes": { "POSITION": vt }, "indices": cs });
    let js = json!({
        "asset": { "version": "2.0" }, "scene": 0, "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0 }],
        "meshes": [{ "primitives": [p(vt, cs[0]), p(vt, cs[1]), p(khac, cs[1])] }],
    });
    let nv = doc(&bo.dong_goi(js).unwrap()).unwrap().nhan_vat;
    assert_eq!(nv.dinh.len(), 8, "bộ chung đọc một lần, bộ khác đọc riêng");
    assert_eq!(nv.tam, [[0, 1, 2], [2, 1, 3], [6, 5, 7]]);
    assert_eq!(nv.nhom.len(), 3);
}
