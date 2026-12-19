//! Test nhóm humanoid (XUAT-4.3): mẫu đúng, mẫu hỏng của `gia::mau()`, mỗi quy tắc một ca phá, 200 lần sửa ngẫu nhiên.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use xuong_kiem_vrm::gia::{mau, tai_lieu_dung};
use xuong_kiem_vrm::kieu::{kiem_nhom, LoiVrm, MaLoi, Nhom, TaiLieu};
use xuong_kiem_vrm::qt_humanoid::{ten_xuong, XUONG_BAT_BUOC};

const HB: &str = "/extensions/VRMC_vrm/humanoid/humanBones";

fn kiem_hum(j: Value) -> Vec<LoiVrm> {
    kiem_nhom(&TaiLieu { json: j, bin: tai_lieu_dung().bin }, Nhom::Humanoid)
}

fn ma(ds: &[LoiVrm]) -> BTreeSet<MaLoi> { ds.iter().map(|l| l.ma).collect() }

/// Sửa JSON đúng bằng hàm `f` rồi kiểm; khẳng định chỉ ra đúng mã `can`, trả danh sách lỗi.
fn pha(f: impl FnOnce(&mut Value), can: MaLoi) -> Vec<LoiVrm> {
    let mut j = tai_lieu_dung().json;
    f(&mut j);
    let ds = kiem_hum(j);
    assert_eq!(ma(&ds), BTreeSet::from([can]), "{ds:#?}");
    ds
}

fn hb(j: &mut Value) -> &mut serde_json::Map<String, Value> {
    j.pointer_mut(HB).unwrap().as_object_mut().unwrap()
}

/// Thêm nút con của `cha` với dịch `t`, trả chỉ số.
fn them_nut(j: &mut Value, cha: usize, t: [f64; 3]) -> usize {
    let nut = j["nodes"].as_array_mut().unwrap();
    nut.push(json!({ "translation": t }));
    let i = nut.len() - 1;
    let c = nut[cha].as_object_mut().unwrap().entry("children").or_insert(json!([]));
    c.as_array_mut().unwrap().push(json!(i));
    i
}

#[test]
fn bang_55_ten_khong_trung() {
    let s: BTreeSet<&str> = ten_xuong().collect();
    assert_eq!(s.len(), 55);
    assert!(XUONG_BAT_BUOC.iter().all(|t| s.contains(t)));
}

#[test]
fn mau_dung_0_loi() {
    assert_eq!(kiem_hum(tai_lieu_dung().json), vec![]);
}

#[test]
fn mau_gia_dung_ma_nhom_humanoid() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let co = ma(&kiem_nhom(&tl, Nhom::Humanoid));
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().filter(|c| c.nhom() == Nhom::Humanoid).collect();
        assert_eq!(co, can, "mẫu {}", m.ten);
    }
}

#[test]
fn thieu_tung_xuong_bat_buoc() {
    for t in XUONG_BAT_BUOC {
        let ds = pha(|j| { hb(j).remove(t); }, MaLoi::HumThieuXuong);
        assert_eq!(ds.len(), 1, "{t}");
        assert_eq!(ds[0].duong_dan, format!("{HB}/{t}"));
    }
}

#[test]
fn thieu_humanoid_va_khong_co_vrm() {
    let ds = pha(|j| { j["extensions"]["VRMC_vrm"].as_object_mut().unwrap().remove("humanoid"); },
                 MaLoi::HumThieuHumanoid);
    assert_eq!(ds[0].duong_dan, "/extensions/VRMC_vrm/humanoid");
    pha(|j| j["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"] = json!([1]), MaLoi::HumThieuHumanoid);
    let mut j = tai_lieu_dung().json;
    j["extensions"].as_object_mut().unwrap().remove("VRMC_vrm");
    assert_eq!(kiem_hum(j), vec![]);
}

#[test]
fn ten_la_co_escape() {
    let ds = pha(|j| { hb(j).insert("tail/x".into(), json!({"node": 15})); }, MaLoi::HumTenLa);
    assert_eq!(ds[0].duong_dan, format!("{HB}/tail~1x"));
}

#[test]
fn node_ngoai_pham_vi_hoac_sai_kieu() {
    let ds = pha(|j| hb(j)["leftHand"] = json!({"node": 99}), MaLoi::HumNodeKhongCo);
    assert_eq!(ds[0].duong_dan, format!("{HB}/leftHand/node"));
    pha(|j| hb(j)["head"] = json!({"node": "2"}), MaLoi::HumNodeKhongCo);
    pha(|j| hb(j)["spine"] = json!(7), MaLoi::HumNodeKhongCo);
}

#[test]
fn trung_node() {
    let ds = pha(|j| hb(j)["rightHand"] = json!({"node": 5}), MaLoi::HumTrungNode);
    assert_eq!(ds.len(), 1);
}

#[test]
fn dao_cha_con() {
    pha(|j| { hb(j)["leftUpperArm"] = json!({"node": 4}); hb(j)["leftLowerArm"] = json!({"node": 3}); },
        MaLoi::HumSaiPhanCap);
    // Chân trái gắn vào spine thay vì hips.
    pha(|j| {
        j["nodes"][0]["children"] = json!([1, 12]);
        j["nodes"][1]["children"] = json!([2, 3, 6, 9]);
    }, MaLoi::HumSaiPhanCap);
}

#[test]
fn xuong_phu_thuoc_va_tuy_chon() {
    // leftIndexIntermediate không có leftIndexProximal → sai.
    pha(|j| { let n = them_nut(j, 5, [0.05, 0.0, 0.0]); hb(j).insert("leftIndexIntermediate".into(), json!({"node": n})); },
        MaLoi::HumSaiPhanCap);
    // upperChest cần chest.
    pha(|j| { let n = them_nut(j, 1, [0.0, 0.1, 0.0]); hb(j).insert("upperChest".into(), json!({"node": n})); },
        MaLoi::HumSaiPhanCap);
    // Ngón và mắt đúng chỗ → 0 lỗi.
    let mut j = tai_lieu_dung().json;
    let p = them_nut(&mut j, 5, [0.05, 0.0, 0.0]);
    let q = them_nut(&mut j, p, [0.03, 0.0, 0.0]);
    let e = them_nut(&mut j, 2, [0.03, 0.1, 0.08]);
    hb(&mut j).insert("leftIndexProximal".into(), json!({"node": p}));
    hb(&mut j).insert("leftIndexIntermediate".into(), json!({"node": q}));
    hb(&mut j).insert("leftEye".into(), json!({"node": e}));
    assert_eq!(kiem_hum(j), vec![]);
}

#[test]
fn tu_the_a_khong_phai_t() {
    let (s, c) = (-25f64.to_radians().sin(), 25f64.to_radians().cos());
    let ds = pha(|j| j["nodes"][3]["rotation"] = json!([0.0, 0.0, s, c]), MaLoi::HumKhongTuTheT);
    assert_eq!(ds[0].duong_dan, format!("{HB}/leftUpperArm"));
    // Chân chĩa ngang.
    pha(|j| j["nodes"][10]["translation"] = json!([0.45, 0.0, 0.0]), MaLoi::HumKhongTuTheT);
    // Xoay nhẹ 2° vẫn đạt.
    let mut j = tai_lieu_dung().json;
    j["nodes"][3]["rotation"] = json!([0.0, 0.0, (-1f64).to_radians().sin(), 1f64.to_radians().cos()]);
    assert_eq!(kiem_hum(j), vec![]);
}

#[test]
fn quay_lung_sai_huong() {
    let ds = pha(|j| j["nodes"][0]["rotation"] = json!([0.0, 1.0, 0.0, 0.0]), MaLoi::HumSaiHuong);
    assert_eq!(ds[0].duong_dan, format!("{HB}/leftUpperArm"));
    // Mắt ra sau đầu.
    pha(|j| { let e = them_nut(j, 2, [0.03, 0.1, -0.08]); hb(j).insert("leftEye".into(), json!({"node": e})); },
        MaLoi::HumSaiHuong);
}

#[test]
fn matrix_thay_trs_van_dung() {
    let mut j = tai_lieu_dung().json;
    let n = j["nodes"][0].as_object_mut().unwrap();
    n.remove("translation");
    n.insert("matrix".into(), json!([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1]));
    assert_eq!(kiem_hum(j.clone()), vec![]);
    j["nodes"][0]["matrix"] = json!([-1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -1, 0, 0, 1, 0, 1]);
    assert_eq!(ma(&kiem_hum(j)), BTreeSet::from([MaLoi::HumSaiHuong]));
}

fn moi_con_tro(v: &Value, dd: String, ra: &mut Vec<String>) {
    match v {
        Value::Object(o) => for (k, x) in o { moi_con_tro(x, format!("{dd}/{}", k.replace('~', "~0").replace('/', "~1")), ra) },
        Value::Array(a) => for (i, x) in a.iter().enumerate() { moi_con_tro(x, format!("{dd}/{i}"), ra) },
        _ => {}
    }
    ra.push(dd);
}

#[test]
fn sua_ngau_nhien_200_lan_khong_panic() {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut r = move |n: usize| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as usize % n };
    let rac = [json!(null), json!(-1), json!(1e300), json!(u64::MAX), json!("x"), json!([]), json!({}),
               json!([0.0, 0.0, 0.0, 0.0]), json!([1, 2]), json!({"node": 3}), json!(0), json!(true)];
    for _ in 0..200 {
        let mut j = tai_lieu_dung().json;
        for _ in 0..1 + r(3) {
            let mut ds = Vec::new();
            moi_con_tro(&j, String::new(), &mut ds);
            let ds: Vec<_> = ds.into_iter().filter(|d| d.starts_with("/nodes") || d.starts_with("/extensions/VRMC_vrm")).collect();
            if ds.is_empty() { break; }
            if let Some(o) = j.pointer_mut(&ds[r(ds.len())]) { *o = rac[r(rac.len())].clone(); }
        }
        let _ = kiem_hum(j);
    }
}
