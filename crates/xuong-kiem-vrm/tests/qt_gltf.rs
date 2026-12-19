//! Test nhóm glTF lõi (XUAT-4.2): mẫu đúng 0 lỗi, mẫu hỏng đúng mã, mỗi quy tắc một ca phá, 200 lần sửa ngẫu nhiên.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use xuong_kiem_vrm::gia::{mau, tai_lieu_dung};
use xuong_kiem_vrm::gia_bin::{VT_KHOP, VT_TRONG_SO};
use xuong_kiem_vrm::kieu::{kiem_nhom, LoiVrm, MaLoi, Nhom, TaiLieu};

fn loi_gltf(tl: &TaiLieu) -> Vec<LoiVrm> { kiem_nhom(tl, Nhom::Gltf) }

/// Sửa mẫu đúng bằng `f`, kiểm nhóm glTF.
fn sua(f: impl FnOnce(&mut TaiLieu)) -> Vec<LoiVrm> {
    let mut tl = tai_lieu_dung();
    f(&mut tl);
    loi_gltf(&tl)
}

/// Đặt giá trị tại JSON pointer (khoá chưa có thì thêm).
fn dat(tl: &mut TaiLieu, con_tro: &str, v: Value) {
    if let Some(x) = tl.json.pointer_mut(con_tro) { *x = v; return; }
    let (cha, khoa) = con_tro.rsplit_once('/').unwrap();
    tl.json.pointer_mut(cha).unwrap()[khoa] = v;
}

/// Đúng MỘT lỗi, đúng mã, đúng đường dẫn.
fn mot_loi(ds: &[LoiVrm], ma: MaLoi, dd: &str) {
    assert_eq!(ds.len(), 1, "{ds:#?}");
    assert_eq!((ds[0].ma, ds[0].duong_dan.as_str()), (ma, dd), "{ds:#?}");
}

/// Thêm một hoạt ảnh: input thời gian `t` (3 khoá, f32 nối cuối BIN), output = accessor 0 (VEC3 × 3).
fn them_hoat_anh(tl: &mut TaiLieu, t: [f32; 3]) {
    let dau = tl.bin.len();
    t.iter().for_each(|x| tl.bin.extend(x.to_le_bytes()));
    tl.json["buffers"][0]["byteLength"] = json!(tl.bin.len());
    let views = tl.json["bufferViews"].as_array_mut().unwrap();
    views.push(json!({ "buffer": 0, "byteOffset": dau, "byteLength": 12 }));
    let iv = views.len() - 1;
    let accs = tl.json["accessors"].as_array_mut().unwrap();
    accs.push(json!({ "bufferView": iv, "componentType": 5126, "count": 3, "type": "SCALAR", "min": [t[0]], "max": [t[2]] }));
    let ia = accs.len() - 1;
    tl.json["animations"] = json!([{ "samplers": [{ "input": ia, "output": 0 }],
        "channels": [{ "sampler": 0, "target": { "node": 16, "path": "translation" } }] }]);
}

#[test]
fn a_mau_dung_0_loi() {
    assert_eq!(loi_gltf(&tai_lieu_dung()), vec![]);
    assert_eq!(sua(|tl| them_hoat_anh(tl, [0.0, 0.5, 1.0])), vec![]);
}

#[test]
fn b_bay_mau_dung_ma_nhom_gltf() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let co: BTreeSet<MaLoi> = loi_gltf(&tl).iter().map(|l| l.ma).collect();
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().filter(|x| x.nhom() == Nhom::Gltf).collect();
        assert_eq!(co, can, "mẫu {}", m.ten);
    }
}

#[test]
fn c1_phien_ban() {
    mot_loi(&sua(|tl| dat(tl, "/asset/version", json!("1.0"))), MaLoi::GltfPhienBan, "/asset/version");
    mot_loi(&sua(|tl| { tl.json.as_object_mut().unwrap().remove("asset"); }), MaLoi::GltfPhienBan, "/asset/version");
}

#[test]
fn c2_chi_so() {
    mot_loi(&sua(|tl| dat(tl, "/nodes/15/mesh", json!(7))), MaLoi::GltfChiSo, "/nodes/15/mesh");
    mot_loi(&sua(|tl| dat(tl, "/skins/0/joints/1", json!("a"))), MaLoi::GltfChiSo, "/skins/0/joints/1");
    mot_loi(&sua(|tl| dat(tl, "/bufferViews/3/buffer", json!(1))), MaLoi::GltfChiSo, "/bufferViews/3/buffer");
    mot_loi(&sua(|tl| dat(tl, "/meshes/0/primitives/0/targets/0/POSITION", json!(-1))),
            MaLoi::GltfChiSo, "/meshes/0/primitives/0/targets/0/POSITION");
}

#[test]
fn c3_view_ngoai_buffer() {
    mot_loi(&sua(|tl| dat(tl, "/bufferViews/4/byteLength", json!(200))), MaLoi::GltfViewNgoaiBuffer, "/bufferViews/4");
    mot_loi(&sua(|tl| dat(tl, "/buffers/0/byteLength", json!(300))), MaLoi::GltfViewNgoaiBuffer, "/buffers/0/byteLength");
}

#[test]
fn c4_accessor_ngoai_buffer() {
    // Trọng số lệch 4 byte → phần tử cuối vượt bufferView 48 byte (và không đọc trọng số nữa).
    mot_loi(&sua(|tl| dat(tl, "/accessors/2/byteOffset", json!(4))), MaLoi::GltfAccessorNgoaiBuffer, "/accessors/2");
    mot_loi(&sua(|tl| dat(tl, "/accessors/0/count", json!(u64::MAX))), MaLoi::GltfAccessorNgoaiBuffer, "/accessors/0");
}

#[test]
fn c5_lech_can() {
    // indices u16: lệch 1 byte (count 2 để vẫn nằm trong bufferView).
    mot_loi(&sua(|tl| { dat(tl, "/accessors/5/byteOffset", json!(1)); dat(tl, "/accessors/5/count", json!(2)); }),
            MaLoi::GltfLechCan, "/accessors/5/byteOffset");
    mot_loi(&sua(|tl| dat(tl, "/bufferViews/0/byteStride", json!(6))), MaLoi::GltfLechCan, "/bufferViews/0/byteStride");
    // JOINTS_0 u8: lệch 1 hợp cỡ thành phần nhưng thuộc tính đỉnh phải bội 4.
    mot_loi(&sua(|tl| { dat(tl, "/accessors/1/byteOffset", json!(1)); dat(tl, "/accessors/1/count", json!(2)); }),
            MaLoi::GltfLechCan, "/accessors/1/byteOffset");
}

#[test]
fn c6_joint_vuot() {
    let dd = "/meshes/0/primitives/0/attributes/JOINTS_0";
    mot_loi(&sua(|tl| tl.bin[VT_KHOP + 5] = 2), MaLoi::GltfJointVuot, dd);
    mot_loi(&sua(|tl| dat(tl, "/skins/0/joints", json!([0]))), MaLoi::GltfJointVuot, dd);
}

#[test]
fn c7_tong_trong_so() {
    // Đỉnh 2 toàn 0.
    let ds = sua(|tl| tl.bin[VT_TRONG_SO + 32..VT_TRONG_SO + 36].copy_from_slice(&0f32.to_le_bytes()));
    mot_loi(&ds, MaLoi::GltfTongTrongSo, "/meshes/0/primitives/0");
    // Lệch 1e-3 vẫn đạt.
    assert_eq!(sua(|tl| tl.bin[VT_TRONG_SO + 16..VT_TRONG_SO + 20].copy_from_slice(&0.501f32.to_le_bytes())), vec![]);
}

#[test]
fn c8_cay_nut() {
    mot_loi(&sua(|tl| dat(tl, "/nodes/15/children", json!([15]))), MaLoi::GltfNutVong, "/nodes/15/children/0");
    mot_loi(&sua(|tl| dat(tl, "/nodes/15/children", json!([5]))), MaLoi::GltfNutNhieuCha, "/nodes/5");
}

#[test]
fn c9_thoi_gian() {
    mot_loi(&sua(|tl| them_hoat_anh(tl, [0.0, 1.0, 1.0])), MaLoi::GltfThoiGian, "/animations/0/samplers/0");
}

/// Mọi JSON pointer (trừ gốc) trong `v`.
fn con_tro(v: &Value, dd: String, ra: &mut Vec<String>) {
    let con: Vec<(String, &Value)> = match v {
        Value::Object(o) => o.iter().map(|(k, x)| (k.replace('~', "~0").replace('/', "~1"), x)).collect(),
        Value::Array(a) => a.iter().enumerate().map(|(i, x)| (i.to_string(), x)).collect(),
        _ => vec![],
    };
    for (k, x) in con {
        let p = format!("{dd}/{k}");
        ra.push(p.clone());
        con_tro(x, p, ra);
    }
}

#[test]
fn d_200_lan_sua_ngau_nhien_khong_panic() {
    let mut hat: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut rnd = move |n: usize| {
        hat = hat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((hat >> 33) as usize) % n.max(1)
    };
    let thay = [json!("x"), json!(-1), json!(1e300), json!(u64::MAX), Value::Null, json!([]), json!({}), json!(true),
                json!(3), json!(0), json!([1, 2])];
    for _ in 0..200 {
        let mut tl = tai_lieu_dung();
        for _ in 0..1 + rnd(3) {
            let mut ds = Vec::new();
            con_tro(&tl.json, String::new(), &mut ds);
            let p = ds[rnd(ds.len())].clone();
            let (cha, khoa) = p.rsplit_once('/').unwrap();
            let gt = thay[rnd(thay.len())].clone();
            match tl.json.pointer_mut(cha).unwrap() {
                Value::Object(o) if rnd(3) == 0 => { o.remove(&khoa.replace("~1", "/").replace("~0", "~")); }
                cha => *cha.pointer_mut(&format!("/{khoa}")).unwrap() = gt,
            }
        }
        if rnd(4) == 0 { let i = rnd(tl.bin.len()); tl.bin[i] = rnd(256) as u8; }
        let _ = loi_gltf(&tl);
    }
    for j in [json!(null), json!([1]), json!("x"), json!({ "nodes": 5, "accessors": [7], "bufferViews": [[]] })] {
        let _ = loi_gltf(&TaiLieu { json: j, bin: vec![] });
    }
}
