//! Test nhóm quy tắc biểu cảm (XUAT-4.4): mẫu đúng, mẫu hỏng của `gia::mau()`, phá từng quy tắc, sửa ngẫu nhiên.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use xuong_kiem_vrm::gia::{mau, tai_lieu_dung, NUT_LUOI};
use xuong_kiem_vrm::kieu::{kiem_nhom, LoiVrm, MaLoi, Nhom, TaiLieu};

const BC: &str = "/extensions/VRMC_vrm/expressions";
const VUI: &str = "/extensions/VRMC_vrm/expressions/preset/happy";
const BIND: &str = "/extensions/VRMC_vrm/expressions/preset/happy/morphTargetBinds/0";

fn ma_cua(ds: &[LoiVrm]) -> BTreeSet<MaLoi> {
    ds.iter().map(|l| l.ma).collect()
}

fn dat(g: &mut Value, con_tro: &str, gia_tri: Option<Value>) {
    let (cha, khoa) = con_tro.rsplit_once('/').unwrap();
    let o = g.pointer_mut(cha).unwrap().as_object_mut().unwrap();
    match gia_tri {
        Some(v) => { o.insert(khoa.to_string(), v); }
        None => { o.remove(khoa); }
    }
}

/// Sửa mẫu đúng (đặt/xoá theo lượt) rồi kiểm nhóm biểu cảm.
fn sua<S: AsRef<str>>(ds: &[(S, Option<Value>)]) -> Vec<LoiVrm> {
    let mut tl = tai_lieu_dung();
    ds.iter().for_each(|(p, v)| dat(&mut tl.json, p.as_ref(), v.clone()));
    kiem_nhom(&tl, Nhom::BieuCam)
}

/// Phá đúng một quy tắc → đúng một lỗi, đúng mã, đúng đường dẫn.
fn mot_loi<S: AsRef<str>>(ds: &[(S, Option<Value>)], ma: MaLoi, dd: &str) {
    let r = sua(ds);
    let ten: Vec<&str> = ds.iter().map(|(p, _)| p.as_ref()).collect();
    assert_eq!(r.len(), 1, "{ten:?}: {r:?}");
    assert_eq!((r[0].ma, r[0].duong_dan.as_str()), (ma, dd), "{ten:?}");
}

#[test]
fn mau_dung_0_loi() {
    assert_eq!(kiem_nhom(&tai_lieu_dung(), Nhom::BieuCam), vec![]);
}

#[test]
fn mau_hong_trong_gia() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().filter(|x| x.nhom() == Nhom::BieuCam).collect();
        assert_eq!(ma_cua(&kiem_nhom(&tl, Nhom::BieuCam)), can, "mẫu {}", m.ten);
    }
    let tl = TaiLieu::tu_byte(&mau()[5].byte).unwrap();
    assert_eq!(kiem_nhom(&tl, Nhom::BieuCam)[0].duong_dan, format!("{BIND}/weight"));
}

#[test]
fn q1_ten_la() {
    let vui = tai_lieu_dung().json.pointer(VUI).unwrap().clone();
    let la = format!("{BC}/preset/smile");
    mot_loi(&[(&la, Some(vui.clone()))], MaLoi::BcTenLa, &la);
    // Tên có ký tự đặc biệt → con trỏ thoát "~1".
    let mut tl = tai_lieu_dung();
    tl.json.pointer_mut(&format!("{BC}/preset")).unwrap()["a/b"] = vui.clone();
    let r = kiem_nhom(&tl, Nhom::BieuCam);
    assert_eq!((r.len(), r[0].duong_dan.as_str()), (1, &*format!("{BC}/preset/a~1b")));
    // custom trùng preset → lỗi; custom tên tự do → không lỗi.
    let c = format!("{BC}/custom/blink");
    mot_loi(&[(&c, Some(json!({})))], MaLoi::BcTenLa, &c);
    assert!(sua(&[(&format!("{BC}/custom/nhay_mat"), Some(vui))]).is_empty());
}

#[test]
fn q2_bind_node() {
    let dd = format!("{BIND}/node");
    mot_loi(&[(&dd, Some(json!(0)))], MaLoi::BcBindNode, &dd); // hips: không có mesh
    mot_loi(&[(&dd, Some(json!(99)))], MaLoi::BcBindNode, &dd);
    mot_loi(&[(&dd, Some(json!("than")))], MaLoi::BcBindNode, &dd);
    mot_loi(&[(&dd, None)], MaLoi::BcBindNode, &dd);
    mot_loi(&[(&format!("/nodes/{NUT_LUOI}/mesh"), Some(json!(3)))], MaLoi::BcBindNode, &dd);
}

#[test]
fn q3_bind_target() {
    let dd = format!("{BIND}/index");
    mot_loi(&[(&dd, Some(json!(1)))], MaLoi::BcBindTarget, &dd);
    mot_loi(&[(&dd, Some(json!(-1)))], MaLoi::BcBindTarget, &dd);
    mot_loi(&[(&dd, None)], MaLoi::BcBindTarget, &dd);
    mot_loi(&[("/meshes/0/primitives/0/targets", None)], MaLoi::BcBindTarget, &dd);
}

#[test]
fn q4_weight() {
    let dd = format!("{BIND}/weight");
    for v in [json!(1.5), json!(-0.01), json!("1"), json!(null)] {
        mot_loi(&[(&dd, Some(v))], MaLoi::BcWeight, &dd);
    }
    mot_loi(&[(&dd, None)], MaLoi::BcWeight, &dd);
    for v in [json!(0), json!(0.0), json!(1)] { assert!(sua(&[(&dd, Some(v))]).is_empty()); }
}

#[test]
fn q5_ghi_de() {
    for k in ["overrideBlink", "overrideLookAt", "overrideMouth"] {
        let dd = format!("{VUI}/{k}");
        mot_loi(&[(&dd, Some(json!("Block")))], MaLoi::BcGhiDe, &dd);
        mot_loi(&[(&dd, Some(json!(1)))], MaLoi::BcGhiDe, &dd);
        for v in ["none", "block", "blend"] { assert!(sua(&[(&dd, Some(json!(v)))]).is_empty()); }
    }
}

#[test]
fn q6_vat_lieu() {
    let mau_vl = format!("{VUI}/materialColorBinds");
    let tex = format!("{VUI}/textureTransformBinds");
    let co_vl = (String::from("/materials"), Some(json!([{ "name": "da" }])));
    let dung = json!([{ "material": 0, "type": "rimColor", "targetValue": [1, 0, 0, 1] }]);
    assert!(sua(&[co_vl.clone(), (mau_vl.clone(), Some(dung.clone()))]).is_empty());
    mot_loi(&[(mau_vl.clone(), Some(dung))], MaLoi::BcVatLieu, &format!("{mau_vl}/0/material")); // không có materials
    mot_loi(&[co_vl.clone(), (mau_vl.clone(), Some(json!([{ "material": 0, "type": "baseColor" }])))],
            MaLoi::BcVatLieu, &format!("{mau_vl}/0/type"));
    mot_loi(&[co_vl.clone(), (mau_vl.clone(), Some(json!([{ "material": 0 }])))], MaLoi::BcVatLieu, &format!("{mau_vl}/0/type"));
    let tt = json!([{ "material": 0, "scale": [1, 1], "offset": [0, 0] }, { "material": 1 }]);
    mot_loi(&[co_vl.clone(), (tex.clone(), Some(tt))], MaLoi::BcVatLieu, &format!("{tex}/1/material"));
}

/// Sinh số ngẫu nhiên tất định (xorshift64).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn cac_con_tro(v: &Value, dd: String, ra: &mut Vec<String>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, x)| cac_con_tro(x, format!("{dd}/{k}"), ra)),
        Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| cac_con_tro(x, format!("{dd}/{i}"), ra)),
        _ => {}
    }
    ra.push(dd);
}

#[test]
fn sua_ngau_nhien_khong_panic() {
    let mut r = Ngau(0x2545_F491_4F6C_DD1D);
    let la = [json!(null), json!(-1), json!(1e300), json!(u64::MAX), json!("x"), json!([]), json!({}),
              json!(true), json!([{ "material": 0, "type": 1 }]), json!({ "a/b~": { "morphTargetBinds": [{}] } })];
    for _ in 0..200 {
        let mut tl = tai_lieu_dung();
        for _ in 0..1 + r.so(3) {
            let mut ds = Vec::new();
            cac_con_tro(tl.json.pointer(BC).unwrap_or(&Value::Null), BC.into(), &mut ds);
            ds.extend(["/nodes/15", "/nodes/15/mesh", "/meshes/0", "/meshes/0/primitives", "/materials"]
                .map(String::from));
            let p = &ds[r.so(ds.len())];
            if let Some(o) = tl.json.pointer_mut(p) { *o = la[r.so(la.len())].clone(); }
        }
        let _ = kiem_nhom(&tl, Nhom::BieuCam);
    }
}
