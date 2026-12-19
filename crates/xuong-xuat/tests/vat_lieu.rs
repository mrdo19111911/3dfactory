//! XUAT-2.9: vật liệu + ảnh. (1) Vật liệu mặc định trùng `materials[0]` của GLB Python golden đủ 11 ca;
//! (2) ảnh nhúng: crate `gltf` đọc ra từng byte đúng, ảnh trùng chỉ ghi một lần, PNG khứ hồi từng điểm ảnh;
//! (3) trường hợp lỗi.

mod xuat_b_chung;

use serde_json::json;
use xuong_anh::png::doc_png;
use xuong_glb::kieu::{tach, BoDem};
use xuong_kieu::kieu::{Anh, AnhRgba8, CheDoAlpha, MoTaVatLieu};
use xuong_xuat::kieu::LoiXuat;
use xuong_xuat::vat_lieu::{chuan_bi_anh, json, mac_dinh, them_vao_dem};
use xuat_b_chung::{byte_glb, CA};

fn so_json(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("không phải số: {v}"))
}

#[test]
fn mac_dinh_khop_python_moi_ca() {
    let mut da_chay = 0;
    let vl = json(&[], &[], &[]).unwrap();
    assert_eq!((vl.materials.len(), vl.textures.len(), vl.images.len(), vl.samplers.len()), (1, 0, 0, 0));
    let mine = &vl.materials[0];
    for ca in CA {
        let glb = tach(&byte_glb(ca)).unwrap();
        let py = &glb.json["materials"][0];
        assert_eq!(glb.json["materials"].as_array().unwrap().len(), 1, "{ca}: số vật liệu");
        assert_eq!(mine["name"], py["name"], "{ca}: tên");
        assert_eq!(mine["doubleSided"], py["doubleSided"], "{ca}: doubleSided");
        let (a, b) = (&mine["pbrMetallicRoughness"], &py["pbrMetallicRoughness"]);
        let mut lech = (so_json(&a["metallicFactor"]) - so_json(&b["metallicFactor"])).abs();
        lech = lech.max((so_json(&a["roughnessFactor"]) - so_json(&b["roughnessFactor"])).abs());
        for k in 0..4 {
            lech = lech.max((so_json(&a["baseColorFactor"][k]) - so_json(&b["baseColorFactor"][k])).abs());
        }
        println!("DO vat_lieu_{ca}={lech:.3e}");
        assert!(lech <= 1e-6, "{ca}: hệ số lệch {lech}");
        assert!(py["pbrMetallicRoughness"].get("baseColorTexture").is_none());
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
    assert_eq!(da_chay, CA.len());
    let m = mac_dinh();
    assert_eq!((m.ten.as_str(), m.mau_goc, m.kim_loai, m.nham), ("da", [0.80, 0.62, 0.52, 1.0], 0.0, 0.6));
}

fn anh_tho(r: u32, c: u32, hat: u8) -> AnhRgba8 {
    let dl = (0..r * c * 4).map(|i| (i as u8).wrapping_mul(7).wrapping_add(hat)).collect();
    AnhRgba8 { rong: r, cao: c, dl, srgb: true }
}

/// GLB chỉ có vật liệu + ảnh (BIN = các ảnh) để gltf crate đọc.
fn glb_vat_lieu(vl: &[MoTaVatLieu], anh: &[xuong_xuat::kieu::AnhMa]) -> (Vec<u8>, Vec<u32>) {
    let mut dem = BoDem::moi();
    let view = them_vao_dem(&mut dem, anh).unwrap();
    let mime: Vec<&str> = anh.iter().map(|a| a.mime.as_str()).collect();
    let j = json(vl, &view, &mime).unwrap();
    let doc = json!({ "asset": { "version": "2.0" }, "materials": j.materials, "textures": j.textures,
                      "samplers": j.samplers, "images": j.images });
    (dem.dong_goi(doc).unwrap(), view)
}

#[test]
fn anh_nhung_dung_tung_byte_va_ghi_mot_lan() {
    let a0 = anh_tho(8, 4, 1);
    let a1 = anh_tho(5, 5, 9);
    let ma = chuan_bi_anh(&[Anh::Tho(a0.clone()), Anh::Tho(a1.clone())], 4096).unwrap();
    assert_eq!(ma[0].mime, "image/png");
    // Ảnh 2 = đúng byte ảnh 0 (kiểu Ma), ảnh 3 = ảnh 1 thô → trùng byte với ảnh 1.
    let vao = [Anh::Tho(a0.clone()), Anh::Tho(a1.clone()), Anh::Ma { byte: ma[0].byte.clone(), mime: "image/png".into() }, Anh::Tho(a1.clone())];
    let ma = chuan_bi_anh(&vao, 4096).unwrap();
    let vl = [
        MoTaVatLieu { ten: "a".into(), anh_mau: Some(0), anh_phap: Some(1), ..Default::default() },
        MoTaVatLieu { ten: "b".into(), anh_mau: Some(2), anh_kim_nham: Some(3), alpha: CheDoAlpha::Cat(0.4), hai_mat: true, ..Default::default() },
    ];
    let (glb, view) = glb_vat_lieu(&vl, &ma);
    assert_eq!(view[0], view[2], "ảnh trùng byte phải dùng chung bufferView");
    assert_eq!(view[1], view[3]);
    assert_ne!(view[0], view[1]);
    let (doc, buf) = {
        let g = gltf::Gltf::from_slice(&glb).expect("gltf crate đọc được");
        let b = gltf::import_buffers(&g.document, None, g.blob.clone()).unwrap();
        (g.document, b)
    };
    assert_eq!(doc.images().len(), 2, "ảnh trùng chỉ ghi một lần");
    assert_eq!(doc.textures().len(), 2);
    assert_eq!(doc.samplers().len(), 1);
    let bytes_anh = |i: usize| -> Vec<u8> {
        match doc.images().nth(i).unwrap().source() {
            gltf::image::Source::View { view, mime_type } => {
                assert_eq!(mime_type, "image/png");
                buf[0][view.offset()..view.offset() + view.length()].to_vec()
            }
            gltf::image::Source::Uri { .. } => panic!("ảnh phải nhúng"),
        }
    };
    let mut sai_byte = 0;
    for (i, goc) in [&ma[0], &ma[1]].into_iter().enumerate() {
        sai_byte += usize::from(bytes_anh(i) != goc.byte);
    }
    println!("DO anh_byte_sai={sai_byte}");
    assert_eq!(sai_byte, 0, "byte ảnh đọc lại phải đúng từng byte");
    // PNG khứ hồi từng điểm ảnh.
    assert_eq!(doc_png(&bytes_anh(0)).unwrap(), a0);
    assert_eq!(doc_png(&bytes_anh(1)).unwrap(), a1);
    let m: Vec<_> = doc.materials().collect();
    let tex = |t: gltf::texture::Info| t.texture().source().index();
    let pbr = m[0].pbr_metallic_roughness();
    assert_eq!(tex(pbr.base_color_texture().unwrap()), 0);
    assert_eq!(m[0].normal_texture().unwrap().texture().source().index(), 1);
    let pbr1 = m[1].pbr_metallic_roughness();
    assert_eq!(tex(pbr1.base_color_texture().unwrap()), 0, "ảnh 2 trùng ảnh 0");
    assert_eq!(pbr1.metallic_roughness_texture().unwrap().texture().source().index(), 1, "ảnh 3 trùng ảnh 1");
    assert!(m[1].double_sided());
    assert_eq!((m[1].alpha_mode(), m[1].alpha_cutoff()), (gltf::material::AlphaMode::Mask, Some(0.4)));
    assert_eq!(m[0].name(), Some("a"));
}

#[test]
fn thu_nho_khi_vuot_canh_toi_da() {
    let to = anh_tho(64, 32, 3);
    let ma = chuan_bi_anh(&[Anh::Tho(to.clone())], 16).unwrap();
    let nho = doc_png(&ma[0].byte).unwrap();
    assert_eq!((nho.rong, nho.cao), (16, 8));
    let giu = chuan_bi_anh(&[Anh::Tho(to.clone())], 64).unwrap();
    assert_eq!(doc_png(&giu[0].byte).unwrap(), to);
}

#[test]
fn loi_va_mac_dinh() {
    let sai = |r: Result<_, LoiXuat>| assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))), "kỳ vọng DauVaoSai");
    sai(json(&[MoTaVatLieu { anh_mau: Some(3), ..Default::default() }], &[0], &["image/png"]).map(|_| ()));
    sai(json(&[], &[0, 1], &["image/png"]).map(|_| ()));
    sai(json(&[MoTaVatLieu { nham: f32::NAN, ..Default::default() }], &[], &[]).map(|_| ()));
    sai(chuan_bi_anh(&[Anh::Ma { byte: vec![1, 2, 3], mime: "image/gif".into() }], 64).map(|_| ()));
    let hong = xuong_xuat::kieu::AnhMa { byte: vec![1, 2, 3, 4], mime: "image/png".into() };
    let mut dem = BoDem::moi();
    assert!(matches!(them_vao_dem(&mut dem, &[hong]), Err(LoiXuat::Glb(_))), "chữ ký PNG sai phải bị tầng GLB từ chối");
    // vat_lieu rỗng → "da"; ảnh không ai dùng không vào images.
    let r = json(&[], &[7], &["image/png"]).unwrap();
    assert_eq!(r.materials[0]["name"], "da");
    assert!(r.images.is_empty() && r.textures.is_empty() && r.samplers.is_empty());
}
