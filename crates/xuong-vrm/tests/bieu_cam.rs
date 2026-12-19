//! XUAT-3.4 — `bieu_cam_json`: 18 preset đều ≥1 bind, 52 ARKit trong custom, bind trỏ đúng chỉ số nút gạt, lỗi tên.

use serde_json::Value;
use xuong_vrm::bieu_cam::{bieu_cam_json, PRESET_VRM};
use xuong_vrm::gia::them_vrm_gia;
use xuong_vrm::kieu::{BieuCamVrm, CheDoChan, LoiXuat};

const ARKIT: [&str; 52] = [
    "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff",
    "cheekSquintLeft", "cheekSquintRight", "eyeBlinkLeft", "eyeBlinkRight", "eyeLookDownLeft", "eyeLookDownRight",
    "eyeLookInLeft", "eyeLookInRight", "eyeLookOutLeft", "eyeLookOutRight", "eyeLookUpLeft", "eyeLookUpRight",
    "eyeSquintLeft", "eyeSquintRight", "eyeWideLeft", "eyeWideRight", "jawForward", "jawLeft", "jawOpen", "jawRight",
    "mouthClose", "mouthDimpleLeft", "mouthDimpleRight", "mouthFrownLeft", "mouthFrownRight", "mouthFunnel",
    "mouthLeft", "mouthLowerDownLeft", "mouthLowerDownRight", "mouthPressLeft", "mouthPressRight", "mouthPucker",
    "mouthRight", "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper", "mouthSmileLeft",
    "mouthSmileRight", "mouthStretchLeft", "mouthStretchRight", "mouthUpperUpLeft", "mouthUpperUpRight", "noseSneerLeft",
    "noseSneerRight", "tongueOut",
];

fn bc(ten: &str, preset: bool, hinh: &[(&str, f32)]) -> BieuCamVrm {
    BieuCamVrm { ten: ten.into(), preset, hinh: hinh.iter().map(|(h, w)| (h.to_string(), *w)).collect(), ..Default::default() }
}

fn loi(r: Result<Value, LoiXuat>) -> bool {
    matches!(r, Err(LoiXuat::DauVaoSai(_)))
}

/// Mỗi preset bind nút gạt ARKit thứ i%52; mỗi ARKit là một custom bind chính nó; ten_hinh = 52 tên ARKit.
#[test]
fn day_du_18_preset_va_52_arkit() {
    let ten_hinh: Vec<String> = ARKIT.iter().map(|s| s.to_string()).collect();
    let mut ds: Vec<BieuCamVrm> = PRESET_VRM.iter().enumerate().map(|(i, p)| bc(p, true, &[(ARKIT[i], 1.0)])).collect();
    ds.extend(ARKIT.iter().map(|a| bc(a, false, &[(a, 0.5)])));
    let j = bieu_cam_json(&ds, &ten_hinh, 57).expect("ghi được");
    let (p, c) = (j["preset"].as_object().unwrap(), j["custom"].as_object().unwrap());
    let co_bind = |o: &Value| o["morphTargetBinds"].as_array().is_some_and(|b| !b.is_empty());
    let preset_co_bind = PRESET_VRM.iter().filter(|t| p.get(**t).is_some_and(co_bind)).count();
    let arkit_trong_custom = ARKIT.iter().filter(|t| c.contains_key(**t)).count();
    // Bind đúng chỉ số nút gạt: custom thứ k bind index k, node 57.
    let sai_chi_so = ARKIT
        .iter()
        .enumerate()
        .filter(|(k, a)| {
            let b = &c[**a]["morphTargetBinds"][0];
            b["index"] != *k as u64 || b["node"] != 57 || b["weight"] != 0.5
        })
        .count();
    println!("DO preset_co_bind={preset_co_bind}");
    println!("DO arkit_trong_custom={arkit_trong_custom}");
    println!("DO bind_sai_chi_so={sai_chi_so}");
    assert_eq!((preset_co_bind, arkit_trong_custom, sai_chi_so), (18, 52, 0));
    assert_eq!(p.len(), 18);
    assert_eq!(c.len(), 52);
    assert_eq!(p["happy"]["isBinary"], false);
    assert_eq!(p["happy"]["overrideBlink"], "none");
}

#[test]
fn co_che_do_chan_va_nhi_phan() {
    let mut b = bc("blink", true, &[("a", 1.0)]);
    b.la_nhi_phan = true;
    b.chan_chop = CheDoChan::Chan;
    b.chan_nhin = CheDoChan::Tron;
    let j = bieu_cam_json(&[b], &["a".to_string()], 3).unwrap();
    let o = &j["preset"]["blink"];
    assert_eq!((o["isBinary"].as_bool(), o["overrideBlink"].as_str()), (Some(true), Some("block")));
    assert_eq!((o["overrideLookAt"].as_str(), o["overrideMouth"].as_str()), (Some("blend"), Some("none")));
    // Biểu cảm không có bind: bỏ khoá morphTargetBinds nhưng vẫn ghi.
    let j2 = bieu_cam_json(&[bc("neutral", true, &[])], &[], 3).unwrap();
    assert!(j2["preset"]["neutral"].get("morphTargetBinds").is_none());
}

#[test]
fn loi_dau_vao() {
    let th: Vec<String> = vec!["a".into(), "b".into()];
    let mut dem = 0;
    let mut chi = |ok: bool| dem += usize::from(ok);
    chi(loi(bieu_cam_json(&[bc("happy", true, &[("khong_co", 1.0)])], &th, 0))); // tên hình không có
    chi(loi(bieu_cam_json(&[bc("haha", true, &[("a", 1.0)])], &th, 0))); // preset lạ
    chi(loi(bieu_cam_json(&[bc("happy", false, &[("a", 1.0)])], &th, 0))); // custom trùng preset
    chi(loi(bieu_cam_json(&[bc("x", false, &[("a", 1.5)])], &th, 0))); // trọng số > 1
    chi(loi(bieu_cam_json(&[bc("x", false, &[("a", f32::NAN)])], &th, 0))); // NaN
    chi(loi(bieu_cam_json(&[bc("x", false, &[("a", -0.1)])], &th, 0))); // âm
    chi(loi(bieu_cam_json(&[bc("x", false, &[]), bc("x", false, &[])], &th, 0))); // trùng tên
    chi(loi(bieu_cam_json(&[bc("x", false, &[("a", 1.0), ("a", 0.5)])], &th, 0))); // bind hai lần
    chi(loi(bieu_cam_json(&[bc(" ", false, &[])], &th, 0))); // tên rỗng
    println!("DO so_ca_loi_bat_duoc={dem}");
    assert_eq!(dem, 9);
}

#[test]
fn du_lieu_gia_cua_crate() {
    let them = them_vrm_gia();
    let ten_hinh: Vec<String> = ["mat_cuoi", "chop_mat", "mieng_a"].iter().map(|s| s.to_string()).collect();
    let j = bieu_cam_json(&them.bieu_cam, &ten_hinh, 57).unwrap();
    assert_eq!(j["preset"]["blink"]["morphTargetBinds"][0]["index"], 1);
    assert_eq!(j["preset"]["aa"]["morphTargetBinds"][0]["index"], 2);
    assert!(j["custom"].as_object().unwrap().is_empty());
}
