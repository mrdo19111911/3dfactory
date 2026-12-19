//! Kiểm độc lập XUAT-8.1 vòng 1: chỉ số hỏng trong JSON (hoạt ảnh target.node/path, skin, scene, mesh...) phải
//! trả `Err`, KHÔNG panic; accessor không view không thưa = toàn 0 (loi3); ngân sách tổng cho `doc`;
//! trần khung × kênh tính trên cả tệp. Hai file tái hiện của người kiểm nằm trong `tests/du_lieu_hong/`.
mod chung_doc;
use chung_doc::Dung;
use serde_json::{json, Value};
use xuong_glb::kieu::{doc, doc_bo, tach, LoiGlb};

/// Hai hàm đọc đều phải Err (không panic); trả lời Err của `doc` để kiểm thông điệp nếu cần.
fn ca_phai_loi(ten: &str, byte: &[u8]) -> LoiGlb {
    let a = std::panic::catch_unwind(|| doc(byte).map(|_| ()));
    let b = std::panic::catch_unwind(|| doc_bo(byte).map(|_| ()));
    let (Ok(a), Ok(b)) = (a, b) else { panic!("{ten}: PANIC") };
    assert!(b.is_err(), "{ten}: doc_bo phải Err");
    a.expect_err(&format!("{ten}: doc phải Err"))
}

/// GLB giả: tam giác, skin hai xương, một hoạt ảnh translation lên xương con (nút 2).
fn glb_mau() -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let m = d.f32(&[0.0, 0.5, 1.0], 1, "SCALAR", "");
    let o = d.f32(&[0., 1., 0., 0., 2., 0., 0., 3., 0.], 3, "VEC3", "");
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0]}}],
"nodes":[{{"mesh":0,"skin":0}},{{"name":"a","children":[2]}},{{"name":"b","translation":[0,1,0]}}],
"skins":[{{"joints":[1,2]}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}],
"animations":[{{"samplers":[{{"input":{m},"output":{o}}}],"channels":[{{"sampler":0,"target":{{"node":2,"path":"translation"}}}}]}}]"#
    ))
}

fn sua(sua: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut t = tach(&glb_mau()).unwrap();
    sua(&mut t.json);
    t.dong_goi().unwrap()
}

#[test]
fn glb_mau_doc_duoc() {
    let kq = doc(&glb_mau()).expect("GLB mẫu hợp lệ");
    assert_eq!(kq.hoat_anh.len(), 1);
    assert!(doc_bo(&glb_mau()).is_ok());
}

#[test]
fn tep_tai_hien_cua_nguoi_kiem_tra_err() {
    // Lỗi 1: target.path = 'tSanslation' (kiem.rs:135); lỗi 2: target.node ngoài mảng (hoat_kenh.rs:79).
    ca_phai_loi("target_path", include_bytes!("du_lieu_hong/panic_target_path.glb"));
    ca_phai_loi("target_node", include_bytes!("du_lieu_hong/panic_target_node.glb"));
}

#[test]
fn target_path_hong_tra_err() {
    for p in [json!("tSanslation"), json!("Rotation"), json!(""), json!(5), json!(null)] {
        ca_phai_loi(&format!("path={p}"), &sua(|j| j["animations"][0]["channels"][0]["target"]["path"] = p));
    }
}

#[test]
fn target_node_ngoai_mang_tra_err() {
    for n in [json!(3), json!(255), json!(65536), json!(4294967295u64), json!(u64::MAX), json!(-1), json!(1e30)] {
        ca_phai_loi(&format!("node={n}"), &sua(|j| j["animations"][0]["channels"][0]["target"]["node"] = n));
    }
    ca_phai_loi("thiếu target.node", &sua(|j| _ = j["animations"][0]["channels"][0]["target"].as_object_mut().unwrap().remove("node")));
}

#[test]
fn moi_chi_so_ngoai_mang_tra_err() {
    let ca: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
        ("sampler kênh", Box::new(|j| j["animations"][0]["channels"][0]["sampler"] = json!(7))),
        ("sampler.input", Box::new(|j| j["animations"][0]["samplers"][0]["input"] = json!(99))),
        ("sampler.output", Box::new(|j| j["animations"][0]["samplers"][0]["output"] = json!(99))),
        ("skin.joints", Box::new(|j| j["skins"][0]["joints"] = json!([1, 99]))),
        ("skin.skeleton", Box::new(|j| j["skins"][0]["skeleton"] = json!(99))),
        ("skin.inverseBindMatrices", Box::new(|j| j["skins"][0]["inverseBindMatrices"] = json!(99))),
        ("node.mesh", Box::new(|j| j["nodes"][0]["mesh"] = json!(9))),
        ("node.skin", Box::new(|j| j["nodes"][0]["skin"] = json!(9))),
        ("node.children", Box::new(|j| j["nodes"][1]["children"] = json!([2, 77]))),
        ("scene.nodes", Box::new(|j| j["scenes"][0]["nodes"] = json!([88]))),
        ("scene", Box::new(|j| j["scene"] = json!(5))),
        ("primitive.material", Box::new(|j| j["meshes"][0]["primitives"][0]["material"] = json!(4))),
        ("primitive.indices", Box::new(|j| j["meshes"][0]["primitives"][0]["indices"] = json!(40))),
        ("primitive.POSITION", Box::new(|j| j["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(40))),
        ("primitive.target", Box::new(|j| j["meshes"][0]["primitives"][0]["targets"] = json!([{ "POSITION": 40 }]))),
        ("bufferView.buffer", Box::new(|j| j["bufferViews"][0]["buffer"] = json!(3))),
        ("accessor.bufferView", Box::new(|j| j["accessors"][0]["bufferView"] = json!(60))),
        ("texture.source", Box::new(|j| j["textures"] = json!([{ "source": 5 }]))),
    ];
    for (ten, f) in &ca {
        ca_phai_loi(ten, &sua(f));
    }
}

/// Loi3 (xem_gui_xuat.md mục 3): accessor KHÔNG bufferView, KHÔNG sparse = toàn 0 theo glTF → đọc được.
#[test]
fn loi3_khong_view_khong_thua_la_0() {
    let mut d = Dung::default();
    let vt = d.acc_tho(r#"{"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}"#.into());
    let g = d.glb(&format!(r#""nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}]"#));
    let kq = doc(&g).expect("doc: accessor không view = toàn 0");
    assert_eq!((kq.nhan_vat.dinh.len(), kq.nhan_vat.tam.len()), (3, 1));
    assert!(kq.nhan_vat.dinh.iter().all(|v| v.to_array() == [0.0, 0.0, 0.0]));
    let b = doc_bo(&g).expect("doc_bo: accessor không view = toàn 0");
    assert_eq!(b.manh[0].dinh.len(), 3);
}

/// Mục 4: `doc` dùng chung ngân sách 2^26 của `doc_bo`: 4 primitive dùng chung accessor 2^24 phần tử (file vài
/// trăm byte) phải bị chặn bằng Err thay vì cấp phát hàng GB.
#[test]
fn doc_co_ngan_sach_tong_dinh() {
    let mut d = Dung::default();
    let vt = d.acc_tho(r#"{"componentType":5126,"count":16777216,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}"#.into());
    let pri = format!(r#"{{"attributes":{{"POSITION":{vt}}}}}"#);
    let g = d.glb(&format!(r#""nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{pri},{pri},{pri},{pri}]}}]"#));
    let t = std::time::Instant::now();
    assert!(matches!(doc(&g), Err(LoiGlb::Doc(m)) if m.contains("ngân sách")), "doc phải vượt ngân sách");
    println!("DO doc_ngan_sach_ms={}", t.elapsed().as_millis());
}

/// GLB `so_hoat` hoạt ảnh, mỗi hoạt ảnh `so_kenh` kênh, cùng dùng một accessor mốc `so_khung` khung 30 fps.
/// Kênh trỏ nút không phải xương (bị bỏ qua) nên rẻ, nhưng vẫn được tính vào trần ô.
fn glb_nhieu_hoat(so_khung: usize, so_hoat: usize, so_kenh: usize) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let moc: Vec<f32> = (0..so_khung).map(|k| k as f32 / 30.0).collect();
    let m = d.f32(&moc, 1, "SCALAR", "");
    let o = d.f32(&vec![0.0; so_khung * 3], 3, "VEC3", "");
    let kenh: Vec<String> = (0..so_kenh).map(|_| r#"{"sampler":0,"target":{"node":0,"path":"translation"}}"#.into()).collect();
    let hoat = format!(r#"{{"samplers":[{{"input":{m},"output":{o}}}],"channels":[{}]}}"#, kenh.join(","));
    let ds = vec![hoat; so_hoat].join(",");
    d.glb(&format!(r#""nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}],"animations":[{ds}]"#))
}

/// Mục 5: trần 2e7 ô (khung × kênh) tính trên CẢ TỆP: mỗi hoạt ảnh 100 000 khung × 101 kênh = 1,01e7 ô (dưới
/// trần cũ tính từng hoạt ảnh); hai hoạt ảnh = 2,02e7 > 2e7 → Err, một hoạt ảnh vẫn Ok (glb_mau_doc_duoc).
#[test]
fn tran_khung_kenh_tinh_ca_tep() {
    let e = doc(&glb_nhieu_hoat(100_000, 2, 101)).unwrap_err();
    assert!(matches!(&e, LoiGlb::QuaLon(m) if m.contains("cả tệp")), "{e}");
}
