//! Test nhóm quy tắc lò xo (XUAT-4.5): mẫu đúng, mẫu hỏng của `gia::mau()`, mỗi quy tắc một ca phá,
//! và 200 lần sửa ngẫu nhiên tất định không panic.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use xuong_kiem_vrm::gia::{mau, tai_lieu_dung};
use xuong_kiem_vrm::kieu::{kiem_nhom, LoiVrm, MaLoi, Nhom, TaiLieu};

const G: &str = "/extensions/VRMC_springBone";

fn lo_xo(tl: &TaiLieu) -> Vec<LoiVrm> {
    kiem_nhom(tl, Nhom::LoXo)
}

/// Mẫu đúng với `sua` áp lên JSON, trả danh sách lỗi nhóm lò xo.
fn sau_khi(sua: impl FnOnce(&mut Value)) -> Vec<LoiVrm> {
    let mut tl = tai_lieu_dung();
    sua(&mut tl.json);
    lo_xo(&tl)
}

/// Đặt giá trị tại con trỏ tương đối từ gốc lò xo.
fn dat(duong: &str, v: Value) -> Vec<LoiVrm> {
    sau_khi(|j| *j.pointer_mut(&format!("{G}{duong}")).expect("con trỏ có thật") = v)
}

/// Phải có đúng một lỗi, đúng mã và đúng đường dẫn.
fn mot_loi(ds: Vec<LoiVrm>, ma: MaLoi, duong: &str) {
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].ma, ma, "{ds:?}");
    assert_eq!(ds[0].duong_dan, format!("{G}{duong}"));
}

#[test]
fn mau_dung_0_loi_va_bo_extension_0_loi() {
    assert_eq!(lo_xo(&tai_lieu_dung()), vec![]);
    let ds = sau_khi(|j| { j["extensions"].as_object_mut().unwrap().remove("VRMC_springBone"); });
    assert_eq!(ds, vec![]);
}

#[test]
fn mau_hong_dung_ma_nhom_lo_xo() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let co: BTreeSet<MaLoi> = lo_xo(&tl).iter().map(|l| l.ma).collect();
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().filter(|c| c.nhom() == Nhom::LoXo).collect();
        assert_eq!(co, can, "mẫu {}", m.ten);
    }
}

#[test]
fn q1_phien_ban() {
    mot_loi(dat("/specVersion", json!("0.9")), MaLoi::LxPhienBan, "/specVersion");
    mot_loi(sau_khi(|j| j["extensions"]["VRMC_springBone"] = json!(5)), MaLoi::LxPhienBan, "");
}

#[test]
fn q2_joint_khong_phai_node() {
    mot_loi(dat("/springs/0/joints/1/node", json!(99)), MaLoi::LxJointKhongPhaiNode, "/springs/0/joints/1/node");
    mot_loi(dat("/springs/0/joints", json!([])), MaLoi::LxJointKhongPhaiNode, "/springs/0/joints");
}

#[test]
fn q3_hit_radius_am() {
    mot_loi(dat("/springs/0/joints/1/hitRadius", json!(-1)), MaLoi::LxHitRadiusAm, "/springs/0/joints/1/hitRadius");
}

#[test]
fn q4_tham_so() {
    let p = "/springs/0/joints/0";
    mot_loi(dat(&format!("{p}/stiffness"), json!(-0.1)), MaLoi::LxThamSo, &format!("{p}/stiffness"));
    mot_loi(dat(&format!("{p}/gravityPower"), json!(-2)), MaLoi::LxThamSo, &format!("{p}/gravityPower"));
    mot_loi(dat(&format!("{p}/dragForce"), json!(1.01)), MaLoi::LxThamSo, &format!("{p}/dragForce"));
    mot_loi(dat(&format!("{p}/dragForce"), json!("0.4")), MaLoi::LxThamSo, &format!("{p}/dragForce"));
    mot_loi(dat(&format!("{p}/gravityDir"), json!([0, -1])), MaLoi::LxThamSo, &format!("{p}/gravityDir"));
}

#[test]
fn q5_collider_group_sai() {
    mot_loi(dat("/springs/0/colliderGroups/0", json!(1)), MaLoi::LxColliderGroupSai, "/springs/0/colliderGroups/0");
}

#[test]
fn q6_collider_sai() {
    mot_loi(dat("/colliderGroups/0/colliders/0", json!(3)), MaLoi::LxColliderSai, "/colliderGroups/0/colliders/0");
}

#[test]
fn q7_collider_node() {
    mot_loi(dat("/colliders/0/node", json!(-1)), MaLoi::LxColliderNode, "/colliders/0/node");
}

#[test]
fn q8_hinh_dang() {
    mot_loi(dat("/colliders/0/shape/sphere/radius", json!(-0.1)), MaLoi::LxHinhDang, "/colliders/0/shape/sphere/radius");
    mot_loi(dat("/colliders/0/shape/sphere/offset", json!([0, 0])), MaLoi::LxHinhDang, "/colliders/0/shape/sphere/offset");
    mot_loi(dat("/colliders/0/shape", json!({})), MaLoi::LxHinhDang, "/colliders/0/shape");
    let hai = json!({"sphere": {"radius": 0.1}, "capsule": {"radius": 0.1, "tail": [0, 1, 0]}});
    mot_loi(dat("/colliders/0/shape", hai), MaLoi::LxHinhDang, "/colliders/0/shape");
    let cap = json!({"capsule": {"radius": 0.1, "offset": [0, 0, 0], "tail": [0, 1]}});
    mot_loi(dat("/colliders/0/shape", cap), MaLoi::LxHinhDang, "/colliders/0/shape/capsule/tail");
}

#[test]
fn q9_node_hai_chuoi() {
    // Chuỗi thứ hai dùng lại nút tóc 17.
    let ds = sau_khi(|j| {
        let s = &mut j["extensions"]["VRMC_springBone"]["springs"];
        let mut moi = s[0].clone();
        moi["joints"] = json!([{ "node": 17 }]);
        s.as_array_mut().unwrap().push(moi);
    });
    mot_loi(ds, MaLoi::LxNodeHaiChuoi, "/springs/1/joints/0/node");
    // Lặp trong cùng một chuỗi.
    mot_loi(dat("/springs/0/joints/1/node", json!(16)), MaLoi::LxNodeHaiChuoi, "/springs/0/joints/1/node");
}

#[test]
fn q10_center() {
    mot_loi(sau_khi(|j| j["extensions"]["VRMC_springBone"]["springs"][0]["center"] = json!(18)),
            MaLoi::LxCenter, "/springs/0/center");
    assert_eq!(sau_khi(|j| j["extensions"]["VRMC_springBone"]["springs"][0]["center"] = json!(2)), vec![]);
}

/// splitmix64 tất định.
fn ngau(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Mọi con trỏ (lá và nút trong) dưới `v`.
fn con_tro(v: &Value, p: String, ra: &mut Vec<String>) {
    match v {
        Value::Object(o) => for (k, c) in o { con_tro(c, format!("{p}/{k}"), ra) },
        Value::Array(a) => for (i, c) in a.iter().enumerate() { con_tro(c, format!("{p}/{i}"), ra) },
        _ => {}
    }
    ra.push(p);
}

#[test]
fn ngau_nhien_200_lan_khong_panic() {
    let goc = tai_lieu_dung();
    let mut ds = Vec::new();
    con_tro(goc.json.pointer(G).unwrap(), G.to_string(), &mut ds);
    ds.push("/nodes".into());
    let gia_tri = [json!(null), json!(-1), json!(1e9), json!(0.5), json!("x"), json!([]), json!({}),
                   json!([1, 2]), json!(true), json!(17), json!({"sphere": 1, "capsule": []})];
    let mut s = 42u64;
    for _ in 0..200 {
        let mut tl = goc.clone();
        for _ in 0..1 + ngau(&mut s) % 3 {
            let p = &ds[(ngau(&mut s) % ds.len() as u64) as usize];
            if let Some(o) = tl.json.pointer_mut(p) {
                *o = gia_tri[(ngau(&mut s) % gia_tri.len() as u64) as usize].clone();
            }
        }
        for l in lo_xo(&tl) {
            assert_eq!(l.ma.nhom(), Nhom::LoXo);
            assert!(l.duong_dan.starts_with(G), "{l:?}");
        }
    }
}
