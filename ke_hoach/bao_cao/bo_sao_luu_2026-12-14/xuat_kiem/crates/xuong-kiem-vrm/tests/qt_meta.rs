//! Test nhóm quy tắc meta (XUAT-4.4): mẫu đúng, mẫu hỏng của `gia::mau()`, phá từng quy tắc, sửa ngẫu nhiên.

use serde_json::{json, Value};
use std::collections::BTreeSet;
use xuong_kiem_vrm::gia::{mau, tai_lieu_dung};
use xuong_kiem_vrm::kieu::{kiem_nhom, LoiVrm, MaLoi, Nhom, TaiLieu};

const META: &str = "/extensions/VRMC_vrm/meta";

fn ma_cua(ds: &[LoiVrm]) -> BTreeSet<MaLoi> {
    ds.iter().map(|l| l.ma).collect()
}

/// Sửa mẫu đúng: đặt `gia_tri` tại con trỏ (cha phải là object có sẵn); `None` = xoá khoá.
fn sua(con_tro: &str, gia_tri: Option<Value>) -> Vec<LoiVrm> {
    let mut tl = tai_lieu_dung();
    dat(&mut tl.json, con_tro, gia_tri);
    kiem_nhom(&tl, Nhom::Meta)
}

fn dat(g: &mut Value, con_tro: &str, gia_tri: Option<Value>) {
    let (cha, khoa) = con_tro.rsplit_once('/').unwrap();
    let o = g.pointer_mut(cha).unwrap().as_object_mut().unwrap();
    match gia_tri {
        Some(v) => { o.insert(khoa.to_string(), v); }
        None => { o.remove(khoa); }
    }
}

/// Phá đúng một quy tắc → đúng một lỗi, đúng mã, đúng đường dẫn.
fn mot_loi(con_tro: &str, gia_tri: Option<Value>, ma: MaLoi, dd: &str) {
    let ds = sua(con_tro, gia_tri);
    assert_eq!(ds.len(), 1, "{con_tro}: {ds:?}");
    assert_eq!((ds[0].ma, ds[0].duong_dan.as_str()), (ma, dd), "{con_tro}");
}

#[test]
fn mau_dung_0_loi() {
    assert_eq!(kiem_nhom(&tai_lieu_dung(), Nhom::Meta), vec![]);
}

#[test]
fn mau_hong_trong_gia() {
    for m in mau() {
        let tl = TaiLieu::tu_byte(&m.byte).unwrap();
        let can: BTreeSet<MaLoi> = m.ky_vong.iter().copied().filter(|x| x.nhom() == Nhom::Meta).collect();
        assert_eq!(ma_cua(&kiem_nhom(&tl, Nhom::Meta)), can, "mẫu {}", m.ten);
    }
    let tl = TaiLieu::tu_byte(&mau()[4].byte).unwrap();
    assert_eq!(kiem_nhom(&tl, Nhom::Meta)[0].duong_dan, format!("{META}/commercialUsage"));
}

#[test]
fn q1_thieu_vrm() {
    mot_loi("/extensions/VRMC_vrm", None, MaLoi::MetaThieuVrm, "/extensions/VRMC_vrm");
    mot_loi("/extensions/VRMC_vrm", Some(json!([])), MaLoi::MetaThieuVrm, "/extensions/VRMC_vrm");
    mot_loi("/extensionsUsed", Some(json!(["VRMC_springBone"])), MaLoi::MetaThieuVrm, "/extensionsUsed");
    mot_loi("/extensionsUsed", None, MaLoi::MetaThieuVrm, "/extensionsUsed");
}

#[test]
fn q2_phien_ban() {
    let dd = "/extensions/VRMC_vrm/specVersion";
    mot_loi(dd, Some(json!("0.0")), MaLoi::MetaPhienBan, dd);
    mot_loi(dd, Some(json!(1.0)), MaLoi::MetaPhienBan, dd);
    mot_loi(dd, None, MaLoi::MetaPhienBan, dd);
}

#[test]
fn q3_thieu_truong() {
    for k in ["name", "authors", "licenseUrl"] {
        let dd = format!("{META}/{k}");
        mot_loi(&dd, None, MaLoi::MetaThieuTruong, &dd);
    }
    mot_loi(&format!("{META}/authors"), Some(json!([])), MaLoi::MetaThieuTruong, &format!("{META}/authors"));
    mot_loi(META, None, MaLoi::MetaThieuTruong, META);
}

#[test]
fn q4_enum_sai() {
    for (k, v) in [("avatarPermission", "ai"), ("commercialUsage", "banLau"), ("creditNotation", "Required"),
                   ("modification", "free")] {
        let dd = format!("{META}/{k}");
        mot_loi(&dd, Some(json!(v)), MaLoi::MetaEnumSai, &dd);
    }
    // Giá trị hợp lệ khác và vắng mặt đều không lỗi.
    assert!(sua(&format!("{META}/modification"), Some(json!("allowModificationRedistribution"))).is_empty());
    assert!(sua(&format!("{META}/avatarPermission"), None).is_empty());
}

#[test]
fn q5_kieu_sai() {
    let ca = [("allowRedistribution", json!("false")), ("allowExcessivelySexualUsage", json!(0)),
              ("version", json!(1)), ("contactInformation", json!([])), ("references", json!("url")),
              ("name", json!(5)), ("commercialUsage", json!(1)), ("authors", json!("ai"))];
    for (k, v) in ca {
        let dd = format!("{META}/{k}");
        mot_loi(&dd, Some(v), MaLoi::MetaKieuSai, &dd);
    }
    mot_loi(&format!("{META}/references"), Some(json!(["a", 2])), MaLoi::MetaKieuSai, &format!("{META}/references/1"));
    mot_loi(&format!("{META}/authors"), Some(json!(["a", null])), MaLoi::MetaKieuSai, &format!("{META}/authors/1"));
    mot_loi(META, Some(json!("meta")), MaLoi::MetaKieuSai, META);
    assert!(sua(&format!("{META}/references"), Some(json!(["https://a", "b"]))).is_empty());
}

#[test]
fn q6_anh_dai_dien() {
    let dd = format!("{META}/thumbnailImage");
    mot_loi(&dd, Some(json!(0)), MaLoi::MetaAnhDaiDien, &dd); // mẫu không có ảnh nào
    mot_loi(&dd, Some(json!(-1)), MaLoi::MetaAnhDaiDien, &dd);
    let mut tl = tai_lieu_dung();
    tl.json["images"] = json!([{ "uri": "a.png" }]);
    dat(&mut tl.json, &dd, Some(json!(0)));
    assert_eq!(kiem_nhom(&tl, Nhom::Meta), vec![]);
    dat(&mut tl.json, &dd, Some(json!(1)));
    assert_eq!(ma_cua(&kiem_nhom(&tl, Nhom::Meta)), [MaLoi::MetaAnhDaiDien].into());
}

/// Sinh số ngẫu nhiên tất định (xorshift64).
struct Ngau(u64);
impl Ngau {
    fn so(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Mọi con trỏ trong cây `v` (kể cả phần tử mảng).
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
    let mut r = Ngau(0x9E37_79B9_7F4A_7C15);
    let la = [json!(null), json!(-1), json!(1e300), json!("x"), json!([]), json!({}), json!(true), json!([1, "a"])];
    for _ in 0..200 {
        let mut tl = tai_lieu_dung();
        for _ in 0..1 + r.so(3) {
            let mut ds = Vec::new();
            cac_con_tro(tl.json.pointer("/extensions").unwrap_or(&Value::Null), "/extensions".into(), &mut ds);
            ds.extend(["/extensionsUsed", "/images"].map(String::from));
            let p = &ds[r.so(ds.len())];
            if let Some(o) = tl.json.pointer_mut(p) { *o = la[r.so(la.len())].clone(); }
        }
        let _ = kiem_nhom(&tl, Nhom::Meta);
    }
}
