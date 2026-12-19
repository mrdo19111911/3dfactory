//! XUAT-8.2, ca hỏng: texture/ảnh/bufferView/TEXCOORD sai → `Err` (không panic); ảnh sai chữ ký → cảnh báo;
//! cắt cụt và lật byte tất định trên GLB có UV + vật liệu + ảnh: không panic, mọi lỗi là `Err`.
mod chung_doc;
use chung_doc::anh::{jpeg_gia, png_4x4};
use chung_doc::vl::{dung, glb};
use serde_json::Value;
use xuong_glb::kieu::{doc, doc_bo, tach, LoiGlb};

/// GLB mẫu đã sửa JSON bằng `sua`.
fn sua_glb(sua: impl FnOnce(&mut Value)) -> Vec<u8> {
    let g = glb(&png_4x4(7), &jpeg_gia());
    let mut t = tach(&g).unwrap();
    sua(&mut t.json);
    t.dong_goi().unwrap()
}

fn phai_loi(ten: &str, byte: &[u8]) {
    for (cach, r) in [("doc_bo", doc_bo(byte).map(|_| ())), ("doc", doc(byte).map(|_| ()))] {
        match r {
            Err(e) => println!("DO hong_{ten}_{cach}=Err ({e})"),
            Ok(()) => panic!("{ten}: {cach} phải Err"),
        }
    }
}

#[test]
fn texture_tro_anh_ngoai_mang() {
    phai_loi("texture_anh_ngoai", &sua_glb(|j| j["textures"][1]["source"] = 9.into()));
}

#[test]
fn vat_lieu_tro_texture_ngoai_mang() {
    phai_loi("vat_lieu_texture_ngoai", &sua_glb(|j| j["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["index"] = 7.into()));
    phai_loi("normal_texture_ngoai", &sua_glb(|j| j["materials"][1]["normalTexture"]["index"] = 3.into()));
}

#[test]
fn anh_tro_buffer_view_ngoai_mang_hoac_vuot_bin() {
    phai_loi("anh_view_ngoai_mang", &sua_glb(|j| j["images"][0]["bufferView"] = 999.into()));
    let so_view = |j: &Value| j["bufferViews"].as_array().unwrap().len();
    let g = glb(&png_4x4(7), &jpeg_gia());
    let mut t = tach(&g).unwrap();
    let v = t.json["images"][0]["bufferView"].as_u64().unwrap() as usize;
    assert!(v < so_view(&t.json));
    t.json["bufferViews"][v]["byteLength"] = 100_000_000u64.into();
    phai_loi("anh_view_vuot_bin", &t.dong_goi().unwrap());
    let mut t = tach(&g).unwrap();
    t.json["bufferViews"][v]["byteOffset"] = 4_000_000_000u64.into();
    phai_loi("anh_view_lech_vuot_bin", &t.dong_goi().unwrap());
}

#[test]
fn texcoord_sai_count_hoac_kieu() {
    let (bo, mut js) = dung(&png_4x4(7), &jpeg_gia());
    // Accessor UV có 2 phần tử cho primitive 3 đỉnh.
    let ngan = {
        let mut b = bo;
        let i = b.them_f32(&[0., 0., 1., 1.], xuong_glb::kieu::KieuPhan::Vec2, None, false).unwrap();
        js["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = i.into();
        b.dong_goi(js.clone()).unwrap()
    };
    phai_loi("texcoord_sai_count", &ngan);
    // TEXCOORD_0 trỏ accessor VEC3 (sai kiểu) → Err; trỏ accessor ngoài mảng → Err.
    phai_loi("texcoord_sai_kieu", &sua_glb(|j| j["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = j["meshes"][0]["primitives"][0]["attributes"]["POSITION"].clone()));
    phai_loi("texcoord_ngoai_mang", &sua_glb(|j| j["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = 99.into()));
}

#[test]
fn nut_tu_chua_chinh_minh_la_loi() {
    phai_loi("nut_vong", &sua_glb(|j| j["nodes"][1]["children"] = serde_json::json!([0])));
}

#[test]
fn anh_sai_chu_ky_chi_canh_bao() {
    // Mime ghi sai nhưng nội dung JPEG thật → lấy theo nội dung, có cảnh báo.
    let bo = doc_bo(&sua_glb(|j| j["images"][1]["mimeType"] = "image/png".into())).unwrap();
    assert!(bo.canh_bao.iter().any(|c| c.contains("mimeType")), "{:?}", bo.canh_bao);
    assert_eq!(bo.anh.len(), 2);
    // Byte không phải PNG/JPEG → bỏ ảnh, vật liệu mất ảnh tương ứng, không Err.
    let g = glb(&png_4x4(7), &jpeg_gia());
    let mut t = tach(&g).unwrap();
    let v = t.json["images"][0]["bufferView"].as_u64().unwrap() as usize;
    let dau = t.json["bufferViews"][v]["byteOffset"].as_u64().unwrap() as usize;
    t.bin[dau] = 0x00; // phá chữ ký PNG
    let b = doc_bo(&t.dong_goi().unwrap()).unwrap();
    assert_eq!(b.anh.len(), 1);
    assert_eq!(b.vat_lieu[0].anh_mau, None, "ảnh 0 bị bỏ nên baseColorTexture → None");
    assert_eq!(b.vat_lieu[1].anh_kim_nham, Some(0), "JPEG còn lại dồn lên chỉ số 0");
    assert!(b.canh_bao.iter().any(|c| c.contains("chữ ký")));
}

#[test]
fn cat_cut_va_lat_byte_khong_panic() {
    let g = glb(&png_4x4(7), &jpeg_gia());
    let (mut loi, mut ok) = (0usize, 0usize);
    for n in (0..g.len()).step_by(3) {
        for r in [doc_bo(&g[..n]).map(|_| ()), doc(&g[..n]).map(|_| ())] {
            if r.is_err() { loi += 1 } else { ok += 1 }
        }
    }
    // Lật byte: xor 0xFF / 0x01 ở mọi vị trí thứ 2 (JSON + BIN); kết quả bất kỳ nhưng không panic.
    for i in (0..g.len()).step_by(2) {
        for x in [0xFFu8, 0x01] {
            let mut h = g.clone();
            h[i] ^= x;
            for r in [doc_bo(&h).map(|_| ()), doc(&h).map(|_| ())] {
                if r.is_err() { loi += 1 } else { ok += 1 }
            }
        }
    }
    println!("DO fuzz_khong_panic loi={loi} ok={ok}");
    assert!(loi > 0 && matches!(doc_bo(&[]), Err(LoiGlb::QuaNgan { .. } | LoiGlb::SaiMagic(_) | LoiGlb::Doc(_) | LoiGlb::JsonHong(_))));
}
