//! Crate gltf đọc 3 GLB giả: hợp lệ (có kiểm validate) và đọc lại đúng giá trị đỉnh/chỉ số/da/nút gạt.
use xuong_glb::gia::*;
use xuong_glb::kieu::{doc, tach, LoiGlb};

fn ba_so(v: &[f32]) -> Vec<[f32; 3]> {
    v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

#[test]
fn gltf_doc_ok_ca_ba() {
    for (ten, g) in ba_glb_gia() {
        let kq = gltf::Gltf::from_slice(&g);
        assert!(kq.is_ok(), "{ten}: {:?}", kq.err());
        let (tl, _, _) = gltf::import_slice(&g).unwrap_or_else(|e| panic!("{ten}: {e}"));
        assert_eq!(tl.meshes().count(), 1, "{ten}");
    }
}

#[test]
fn tam_giac_mot_accessor() {
    let g = glb_tam_giac();
    let (tl, bd, _) = gltf::import_slice(&g).unwrap();
    assert_eq!(tl.accessors().count(), 1);
    let p = tl.meshes().next().unwrap().primitives().next().unwrap();
    let r = p.reader(|b| Some(&bd[b.index()]));
    let dinh: Vec<[f32; 3]> = r.read_positions().unwrap().collect();
    assert_eq!(dinh, ba_so(&DINH_TAM_GIAC));
    assert!(r.read_indices().is_none());
    let bb = p.bounding_box();
    assert_eq!((bb.min, bb.max), ([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]));
}

#[test]
fn da_hai_xuong_doc_lai_dung() {
    let g = glb_da_hai_xuong();
    let (tl, bd, _) = gltf::import_slice(&g).unwrap();
    let p = tl.meshes().next().unwrap().primitives().next().unwrap();
    let r = p.reader(|b| Some(&bd[b.index()]));
    assert_eq!(r.read_positions().unwrap().collect::<Vec<_>>(), ba_so(&DINH_DA));
    let cs: Vec<u32> = r.read_indices().unwrap().into_u32().collect();
    assert_eq!(cs, CHI_SO_DA.iter().map(|&x| x as u32).collect::<Vec<_>>());
    let khop: Vec<[u16; 4]> = r.read_joints(0).unwrap().into_u16().collect();
    let khop_phang: Vec<u8> = khop.iter().flatten().map(|&x| x as u8).collect();
    assert_eq!(khop_phang, KHOP_DA.to_vec());
    let ts: Vec<f32> = r.read_weights(0).unwrap().into_f32().flatten().collect();
    assert_eq!(ts, TRONG_SO_DA.to_vec());
    let skin = tl.skins().next().unwrap();
    assert_eq!(skin.joints().map(|n| n.index()).collect::<Vec<_>>(), vec![1, 2]);
    let ibm: Vec<[[f32; 4]; 4]> = skin.reader(|b| Some(&bd[b.index()])).read_inverse_bind_matrices().unwrap().collect();
    assert_eq!(ibm.len(), 2);
    assert_eq!(ibm[1][3], [0.0, -1.0, 0.0, 1.0]);
}

#[test]
fn hinh_bien_dang_doc_lai_dung() {
    let g = glb_hinh_bien_dang();
    let (tl, bd, _) = gltf::import_slice(&g).unwrap();
    let luoi = tl.meshes().next().unwrap();
    assert_eq!(luoi.weights(), Some(&[0.0f32][..]));
    let p = luoi.primitives().next().unwrap();
    let r = p.reader(|b| Some(&bd[b.index()]));
    let cs: Vec<u32> = r.read_indices().unwrap().into_u32().collect();
    assert_eq!(cs, CHI_SO_HINH.to_vec());
    let mut muc = r.read_morph_targets();
    let (vt, _, _) = muc.next().unwrap();
    assert_eq!(vt.unwrap().collect::<Vec<_>>(), ba_so(&DELTA_PHONG));
    assert!(muc.next().is_none());
    let t = tach(&g).unwrap();
    assert_eq!(t.json["meshes"][0]["extras"]["targetNames"][0], "phong");
}

#[test]
fn doc_ba_glb_gia() {
    // XUAT-8.1 đã cài: `doc()` đọc được cả ba GLB giả, ra đúng số đỉnh/tam/xương/nút gạt; byte rác → Err.
    for (ten, g) in ba_glb_gia() {
        let kq = doc(&g).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let nv = &kq.nhan_vat;
        let (dinh, tam, xuong, hinh) = match ten {
            "tam_giac" => (3, 1, 0, 0),
            "da_hai_xuong" => (4, 2, 2, 0),
            _ => (3, 1, 0, 1),
        };
        assert_eq!((nv.dinh.len(), nv.tam.len(), nv.khung.so_xuong(), nv.hinh.len()), (dinh, tam, xuong, hinh), "{ten}");
        assert_eq!(nv.da.is_some(), xuong > 0, "{ten}: da");
    }
    let nv = doc(&glb_hinh_bien_dang()).unwrap().nhan_vat;
    assert_eq!((nv.hinh[0].ten.as_str(), nv.hinh[0].chi_so.clone()), ("phong", vec![2]));
    assert!(matches!(doc(b"khong phai glb"), Err(LoiGlb::JsonHong(_) | LoiGlb::Doc(_))));
}
