//! Test đơn vị đóng gói (XUAT-1.3): header, đệm, căn 4, điền accessors/bufferViews/buffers.
use super::{dong_goi_byte, KIEU_BIN, KIEU_JSON, MAGIC};
use crate::kieu::{BoDem, KieuPhan, LoiGlb};
use serde_json::json;

fn u32_tai(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}

#[test]
fn header_va_chunk_dung() {
    for dai_js in 1..=9usize {
        for dai_bin in 0..=9usize {
            let js = vec![b'1'; dai_js];
            let bin: Vec<u8> = (1..=dai_bin as u8).collect();
            let g = dong_goi_byte(&js, &bin).unwrap();
            assert_eq!(u32_tai(&g, 0), MAGIC);
            assert_eq!(u32_tai(&g, 4), 2);
            assert_eq!(u32_tai(&g, 8) as usize, g.len(), "header.length = cỡ file");
            assert_eq!(g.len() % 4, 0);
            let l0 = u32_tai(&g, 12) as usize;
            assert_eq!(l0 % 4, 0);
            assert_eq!(u32_tai(&g, 16), KIEU_JSON);
            assert_eq!(&g[20..20 + dai_js], &js[..]);
            assert!(g[20 + dai_js..20 + l0].iter().all(|&c| c == b' '), "JSON đệm dấu cách");
            if dai_bin == 0 {
                assert_eq!(g.len(), 20 + l0, "BIN rỗng → không có chunk BIN");
                continue;
            }
            let d = 20 + l0;
            let l1 = u32_tai(&g, d) as usize;
            assert_eq!(l1 % 4, 0);
            assert_eq!(u32_tai(&g, d + 4), KIEU_BIN);
            assert_eq!(&g[d + 8..d + 8 + dai_bin], &bin[..]);
            assert!(g[d + 8 + dai_bin..].iter().all(|&c| c == 0), "BIN đệm 0");
            assert_eq!(d + 8 + l1, g.len());
        }
    }
}

#[test]
fn dien_accessor_view_buffer_nhu_python() {
    let mut bo = BoDem::moi();
    bo.them_f32(&[1.0, 2.0, 3.0], KieuPhan::Vec3, None, true).unwrap();
    bo.them_u8(&[1, 2, 3], KieuPhan::Scalar, None, false).unwrap();
    let co_bin = bo.co_bin();
    let g = bo.dong_goi(json!({ "asset": { "version": "2.0" }, "accessors": ["cu"] })).unwrap();
    let t = crate::tach::tach(&g).unwrap();
    assert_eq!(t.json["accessors"].as_array().unwrap().len(), 2, "đè accessors cũ như Python");
    assert_eq!(t.json["bufferViews"].as_array().unwrap().len(), 2);
    assert_eq!(t.json["buffers"], json!([{ "byteLength": co_bin }]));
    assert_eq!(t.json["accessors"][0]["max"], json!([1.0, 2.0, 3.0]));
    assert_eq!(t.bin.len(), co_bin);
}

#[test]
fn json_khong_phai_object_va_rong() {
    assert!(matches!(BoDem::moi().dong_goi(json!([1, 2])), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(dong_goi_byte(b"", b"x"), Err(LoiGlb::DauVaoSai(_))));
    let g = BoDem::moi().dong_goi(json!({ "asset": { "version": "2.0" } })).unwrap();
    let t = crate::tach::tach(&g).unwrap();
    assert!(t.json.get("buffers").is_none() && t.bin.is_empty());
    assert!(gltf::Gltf::from_slice(&g).is_ok(), "GLB không BIN vẫn hợp lệ");
}

#[test]
fn json_utf8_giu_nguyen() {
    let g = BoDem::moi().dong_goi(json!({ "asset": { "version": "2.0", "generator": "xưởng" } })).unwrap();
    let t = crate::tach::tach(&g).unwrap();
    assert_eq!(t.json["asset"]["generator"], "xưởng");
}
