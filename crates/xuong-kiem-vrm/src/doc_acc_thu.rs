//! Test cho `doc_acc` (dữ liệu tự dựng, không dùng bộ ghi).

use super::*;
use serde_json::json;

fn tl(json: Value, bin: Vec<u8>) -> TaiLieu { TaiLieu { json, bin } }

fn f32_byte(x: &[f32]) -> Vec<u8> { x.iter().flat_map(|v| v.to_le_bytes()).collect() }

#[test]
fn doc_vec3_f32() {
    let t = tl(json!({"buffers":[{"byteLength":24}],
        "bufferViews":[{"buffer":0,"byteLength":24}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":2,"type":"VEC3"}]}),
        f32_byte(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
    assert_eq!(doc_f64(&t, 0).unwrap(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn doc_u8_chuan_hoa_co_stride() {
    let bin = vec![255, 0, 0, 0, 9, 9, 9, 9, 0, 255, 51, 0];
    let t = tl(json!({"buffers":[{"byteLength":12}],
        "bufferViews":[{"buffer":0,"byteLength":12,"byteStride":8}],
        "accessors":[{"bufferView":0,"componentType":5121,"normalized":true,"count":2,"type":"VEC4"}]}), bin);
    let v = doc_f64(&t, 0).unwrap();
    assert_eq!(v.len(), 8);
    assert!((v[0] - 1.0).abs() < 1e-12 && (v[5] - 1.0).abs() < 1e-12 && (v[6] - 0.2).abs() < 1e-12);
    assert_eq!(doc_u32(&tl(json!({"buffers":[{"byteLength":12}],
        "bufferViews":[{"buffer":0,"byteLength":12}],
        "accessors":[{"bufferView":0,"componentType":5121,"count":3,"type":"VEC4"}]}), vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]), 0)
        .unwrap()[11], 12);
}

#[test]
fn ma_tran_u8_can_cot() {
    // MAT2 u8: mỗi cột 2 byte + 2 byte đệm → phần tử 8 byte.
    let bin = vec![1, 2, 0, 0, 3, 4, 0, 0];
    let t = tl(json!({"buffers":[{"byteLength":8}], "bufferViews":[{"buffer":0,"byteLength":8}],
        "accessors":[{"bufferView":0,"componentType":5121,"count":1,"type":"MAT2"}]}), bin);
    assert_eq!(doc_f64(&t, 0).unwrap(), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(co_phan_tu("MAT2", 1), 8);
    assert_eq!(co_phan_tu("MAT4", 4), 64);
}

#[test]
fn bat_vuot_bien() {
    let t = tl(json!({"buffers":[{"byteLength":8}],
        "bufferViews":[{"buffer":0,"byteLength":8},{"buffer":0,"byteOffset":4,"byteLength":8}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"SCALAR"},
                     {"bufferView":1,"componentType":5126,"count":1,"type":"SCALAR"}]}), vec![0; 8]);
    assert_eq!(doc_f64(&t, 0).unwrap_err().ma, MaLoi::GltfAccessorNgoaiBuffer);
    assert_eq!(doc_f64(&t, 1).unwrap_err().ma, MaLoi::GltfViewNgoaiBuffer);
    assert_eq!(doc_f64(&t, 5).unwrap_err().ma, MaLoi::GltfChiSo);
}

#[test]
fn sparse_ghi_de() {
    let mut bin = vec![2u8, 0, 0, 0]; // chỉ số u16 = 2, đệm 2 byte
    bin.extend(f32_byte(&[7.0, 8.0]));
    let t = tl(json!({"buffers":[{"byteLength":12}],
        "bufferViews":[{"buffer":0,"byteLength":2},{"buffer":0,"byteOffset":4,"byteLength":8}],
        "accessors":[{"componentType":5126,"count":3,"type":"VEC2",
            "sparse":{"count":1,"indices":{"bufferView":0,"componentType":5123},"values":{"bufferView":1}}}]}), bin);
    assert_eq!(doc_f64(&t, 0).unwrap(), vec![0.0, 0.0, 0.0, 0.0, 7.0, 8.0]);
}
