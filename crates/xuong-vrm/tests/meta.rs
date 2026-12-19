//! XUAT-3.3 — `meta_json`: trường bắt buộc, enum ∈ tập đặc tả VRM 1.0, mặc định bảo thủ, giữ chỗ, khoá tuỳ chọn;
//! so phần tối thiểu với đáp án Python `xuong/vang/xuat/vrm_meta.json`.

use serde_json::Value;
use xuong_vrm::gia::them_vrm_gia;
use xuong_vrm::kieu::{GhiCong, LoiXuat, MetaVrm, QuyenAvatar, QuyenSua, SuDungThuongMai};
use xuong_vrm::meta::{canh_bao_meta, meta_json};

const KHOA_DAC_TA: [&str; 18] = [
    "name", "version", "authors", "copyrightInformation", "contactInformation", "references", "thirdPartyLicenses",
    "thumbnailImage", "licenseUrl", "avatarPermission", "allowExcessivelyViolentUsage", "allowExcessivelySexualUsage",
    "commercialUsage", "allowPoliticalOrReligiousUsage", "allowAntisocialOrHateUsage", "creditNotation",
    "allowRedistribution", "modification",
];

fn kiem_hop_le(m: &Value) {
    let o = m.as_object().expect("meta là object");
    for k in o.keys() {
        assert!(KHOA_DAC_TA.contains(&k.as_str()) || k == "otherLicenseUrl", "khoá lạ {k}");
    }
    assert!(!o["name"].as_str().unwrap().is_empty());
    assert!(!o["authors"].as_array().unwrap().is_empty());
    assert!(!o["licenseUrl"].as_str().unwrap().is_empty());
    let trong = |k: &str, tap: &[&str]| assert!(tap.contains(&o[k].as_str().unwrap()), "{k} = {}", o[k]);
    trong("avatarPermission", &["onlyAuthor", "onlySeparatelyLicensedPerson", "everyone"]);
    trong("commercialUsage", &["personalNonProfit", "personalProfit", "corporation"]);
    trong("creditNotation", &["required", "unnecessary"]);
    trong("modification", &["prohibited", "allowModification", "allowModificationRedistribution"]);
    for k in ["allowRedistribution", "allowExcessivelyViolentUsage", "allowExcessivelySexualUsage",
              "allowPoliticalOrReligiousUsage", "allowAntisocialOrHateUsage"] {
        assert!(o[k].is_boolean(), "{k}");
    }
}

#[test]
fn mac_dinh_bao_thu_va_giu_cho() {
    let md = MetaVrm::default();
    let m = meta_json(&md).expect("mặc định (còn giữ chỗ) vẫn ghi được");
    kiem_hop_le(&m);
    assert_eq!(m["avatarPermission"], "onlyAuthor");
    assert_eq!(m["commercialUsage"], "personalNonProfit");
    assert_eq!((m["modification"].as_str(), m["allowRedistribution"].as_bool()), (Some("prohibited"), Some(false)));
    assert!(md.con_giu_cho());
    let cb = canh_bao_meta(&md);
    println!("DO meta.canh_bao_giu_cho={}", cb.len());
    assert_eq!(cb.len(), 1);
    assert!(canh_bao_meta(&them_vrm_gia().meta).is_empty());
    // None → không có khoá tuỳ chọn.
    for k in ["version", "copyrightInformation", "contactInformation", "references", "thirdPartyLicenses", "otherLicenseUrl"] {
        assert!(m.get(k).is_none(), "{k}");
    }
}

#[test]
fn moi_enum_thuoc_tap_dac_ta() {
    let mut so = 0;
    for a in [QuyenAvatar::ChiTacGia, QuyenAvatar::NguoiCoGiayPhepRieng, QuyenAvatar::MoiNguoi] {
        for c in [SuDungThuongMai::CaNhanPhiLoiNhuan, SuDungThuongMai::CaNhanLoiNhuan, SuDungThuongMai::DoanhNghiep] {
            for g in [GhiCong::BatBuoc, GhiCong::KhongCan] {
                for s in [QuyenSua::Cam, QuyenSua::ChoSua, QuyenSua::ChoSuaVaPhanPhoi] {
                    let md = MetaVrm { avatar_permission: a, commercial_usage: c, credit_notation: g, modification: s,
                                       ..them_vrm_gia().meta };
                    kiem_hop_le(&meta_json(&md).unwrap());
                    so += 1;
                }
            }
        }
    }
    println!("DO meta.to_hop_enum={so}");
    assert_eq!(so, 54);
}

#[test]
fn rong_bat_buoc_la_loi_rong_tuy_chon_bo_khoa() {
    let goc = them_vrm_gia().meta;
    let sai = [
        MetaVrm { name: String::new(), ..goc.clone() },
        MetaVrm { authors: vec![], ..goc.clone() },
        MetaVrm { authors: vec!["a".into(), " ".into()], ..goc.clone() },
        MetaVrm { license_url: String::new(), ..goc.clone() },
    ];
    for m in &sai {
        assert!(matches!(meta_json(m), Err(LoiXuat::DauVaoSai(_))), "{m:?}");
    }
    let md = MetaVrm {
        version: Some("1.2".into()), copyright_information: Some(String::new()), contact_information: Some("x@y".into()),
        references: vec![String::new()], third_party_licenses: Some("  ".into()), other_license_url: Some("https://a".into()),
        ..goc
    };
    let m = meta_json(&md).unwrap();
    kiem_hop_le(&m);
    assert_eq!((m["version"].as_str(), m["contactInformation"].as_str()), (Some("1.2"), Some("x@y")));
    assert_eq!(m["otherLicenseUrl"], "https://a");
    for k in ["copyrightInformation", "references", "thirdPartyLicenses"] {
        assert!(m.get(k).is_none(), "{k} rỗng phải bỏ khoá");
    }
}

#[test]
fn chua_du_meta_python() {
    let p = xuong_vang::nap::thu_muc_goc().join("xuat").join("vrm_meta.json");
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("thiếu đáp án {}: {e}", p.display()));
    let g: Value = serde_json::from_str(&s).unwrap();
    let py = g["meta"].as_object().unwrap();
    let ten = py["name"].as_str().unwrap().to_string();
    let tg: Vec<String> = py["authors"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().into()).collect();
    let m = meta_json(&MetaVrm { name: ten, authors: tg, ..MetaVrm::default() }).unwrap();
    let lech = py.iter().filter(|(k, v)| m.get(*k) != Some(*v)).count();
    println!("DO meta.khoa_python_lech={lech} / {}", py.len());
    assert_eq!(lech, 0);
}
