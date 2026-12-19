//! XUAT-3.5 — test `lo_xo_json` / `lo_xo_json_khung` trên dữ liệu giả (`gia`) và ca tự dựng.

use glam::Vec3;
use serde_json::Value;
use xuong_kieu::kieu::{BoVaCham, Cau, ChuoiLoXo, HinhVaCham, KhopLoXo, TenVrm, VienNang};
use xuong_vrm::gia::{khung_gia, them_vrm_gia, SO_XUONG_VRM};
use xuong_vrm::kieu::LoiXuat;
use xuong_vrm::lo_xo::{lo_xo_json, lo_xo_json_khung};

fn khop(xuong: usize) -> KhopLoXo {
    KhopLoXo { xuong, r_cham: 0.02, cung: 1.0, luc_trong: 0.5, huong_trong: Vec3::new(0.0, -2.0, 0.0), can: 0.4 }
}

fn chuoi(xs: &[usize], nhom: Vec<u32>) -> ChuoiLoXo {
    ChuoiLoXo { khop: xs.iter().map(|&x| khop(x)).collect(), nhom_va_cham: nhom, tam: None }
}

fn cau(xuong: TenVrm, r: f32) -> HinhVaCham {
    HinhVaCham::Cau(Cau { xuong: xuong.chi_so() as u32, tam: Vec3::new(0.0, 0.08, 0.0), r })
}

fn la_sai(r: Result<Value, LoiXuat>) -> bool {
    matches!(r, Err(LoiXuat::DauVaoSai(_)))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn gia_mot_chuoi_mot_cau() {
    let (k, them) = (khung_gia(), them_vrm_gia());
    let j = lo_xo_json_khung(&them.lo_xo, &them.va_cham, &k).unwrap();
    assert_eq!(j, lo_xo_json(&them.lo_xo, &them.va_cham).map(|mut v| {
        v["springs"][0]["name"] = Value::from("toc_0");
        v
    }).unwrap());
    assert_eq!(j["specVersion"], "1.0");
    let (sp, co) = (j["springs"].as_array().unwrap(), j["colliders"].as_array().unwrap());
    println!("DO so_chuoi={} so_collider={}", sp.len(), co.len());
    assert_eq!((sp.len(), co.len()), (them.lo_xo.len(), them.va_cham.hinh.len()));
    assert_eq!(co[0]["node"], TenVrm::Head.chi_so());
    assert_eq!(co[0]["shape"]["sphere"]["offset"], serde_json::json!([0.0, 0.08, 0.0]));
    assert_eq!(f(&co[0]["shape"]["sphere"]["radius"]), 0.09);
    assert_eq!(j["colliderGroups"], serde_json::json!([{ "name": "dau", "colliders": [0] }]));
    let joints = sp[0]["joints"].as_array().unwrap();
    assert_eq!(joints.len(), 2);
    assert_eq!((joints[0]["node"].clone(), joints[1]["node"].clone()), (SO_XUONG_VRM.into(), (SO_XUONG_VRM + 1).into()));
    assert_eq!(f(&joints[0]["hitRadius"]), 0.02);
    assert_eq!(f(&joints[0]["dragForce"]), 0.4);
    assert_eq!(joints[0]["gravityDir"], serde_json::json!([0.0, -1.0, 0.0]));
    assert_eq!(sp[0]["colliderGroups"], serde_json::json!([0]));
    assert!(sp[0].get("center").is_none());
}

#[test]
fn hai_chuoi_vien_nang_nhom_rong() {
    let k = khung_gia();
    let tay = |t: TenVrm| t.chi_so();
    let vn = VienNang { xuong: tay(TenVrm::LeftUpperArm) as u32, a: Vec3::ZERO, b: Vec3::new(0.0, 0.26, 0.0), r: 0.04 };
    let bo = BoVaCham { hinh: vec![cau(TenVrm::Head, 0.09), HinhVaCham::VienNang(vn)], nhom: vec![
        ("dau".into(), vec![0]), ("tay".into(), vec![1, 0]),
    ] };
    let mut c2 = chuoi(&[tay(TenVrm::LeftLowerArm), tay(TenVrm::LeftHand)], vec![]);
    c2.tam = Some(TenVrm::Hips.chi_so());
    c2.khop[0].huong_trong = Vec3::ZERO;
    c2.khop[1].huong_trong = Vec3::new(3.0, 0.0, 4.0);
    let ds = [chuoi(&[SO_XUONG_VRM, SO_XUONG_VRM + 1], vec![0, 1]), c2];
    let j = lo_xo_json_khung(&ds, &bo, &k).unwrap();
    let (sp, co) = (j["springs"].as_array().unwrap(), j["colliders"].as_array().unwrap());
    println!("DO so_chuoi={} so_collider={} so_nhom={}", sp.len(), co.len(), j["colliderGroups"].as_array().unwrap().len());
    assert_eq!((sp.len(), co.len()), (2, 2));
    let cap = &co[1]["shape"]["capsule"];
    assert_eq!((cap["offset"].clone(), cap["tail"].clone()), (serde_json::json!([0.0, 0.0, 0.0]), serde_json::json!([0.0, 0.26, 0.0])));
    assert_eq!(f(&cap["radius"]), 0.04);
    // Chuỗi 2: nhóm va chạm rỗng → không ghi colliderGroups; có center; gravityDir 0 → (0,−1,0), (3,0,4) → (0.6,0,0.8).
    assert!(sp[1].get("colliderGroups").is_none());
    assert_eq!(sp[1]["center"], TenVrm::Hips.chi_so());
    assert_eq!(sp[1]["name"], "leftLowerArm");
    assert_eq!(sp[1]["joints"][0]["gravityDir"], serde_json::json!([0.0, -1.0, 0.0]));
    let g: Vec<f64> = sp[1]["joints"][1]["gravityDir"].as_array().unwrap().iter().map(f).collect();
    let lech = (g[0] - 0.6).abs().max(g[1].abs()).max((g[2] - 0.8).abs());
    println!("DO lech_gravityDir={lech:e}");
    assert!(lech < 1e-6);
}

#[test]
fn khong_chuoi_tra_null() {
    let them = them_vrm_gia();
    assert_eq!(lo_xo_json(&[], &them.va_cham).unwrap(), Value::Null);
    assert_eq!(lo_xo_json_khung(&[], &BoVaCham::default(), &khung_gia()).unwrap(), Value::Null);
}

#[test]
fn bat_dau_vao_sai() {
    let (k, them) = (khung_gia(), them_vrm_gia());
    let bo = &them.va_cham;
    let toc = [SO_XUONG_VRM, SO_XUONG_VRM + 1];
    let mut so_ca = 0;
    let mut sai = |r: Result<Value, LoiXuat>, ten: &str| {
        assert!(la_sai(r.clone()), "ca {ten} phải lỗi, nhận {r:?}");
        so_ca += 1;
    };
    sai(lo_xo_json(&[chuoi(&[], vec![])], bo), "chuoi_rong");
    sai(lo_xo_json(&[chuoi(&toc, vec![1])], bo), "nhom_ngoai");
    sai(lo_xo_json(&[chuoi(&toc, vec![]), chuoi(&[SO_XUONG_VRM + 1], vec![])], bo), "xuong_2_chuoi");
    sai(lo_xo_json(&[chuoi(&[SO_XUONG_VRM, SO_XUONG_VRM], vec![])], bo), "trung_trong_chuoi");
    let mut c = chuoi(&toc, vec![]);
    c.khop[1].r_cham = -0.01;
    sai(lo_xo_json(&[c.clone()], bo), "hitRadius_am");
    c.khop[1].r_cham = f32::NAN;
    sai(lo_xo_json(&[c.clone()], bo), "hitRadius_nan");
    c.khop[1].r_cham = 0.0;
    c.khop[0].can = 1.5;
    sai(lo_xo_json(&[c.clone()], bo), "drag_qua_1");
    c.khop[0].can = 0.4;
    c.khop[0].huong_trong = Vec3::new(f32::NAN, 0.0, 0.0);
    sai(lo_xo_json(&[c.clone()], bo), "gravityDir_nan");
    let ds = [chuoi(&toc, vec![0])];
    let bo_sai = |hinh: Vec<HinhVaCham>, nhom: Vec<(String, Vec<u32>)>| BoVaCham { hinh, nhom };
    sai(lo_xo_json(&ds, &bo_sai(vec![cau(TenVrm::Head, -0.1)], vec![("d".into(), vec![0])])), "r_cau_am");
    sai(lo_xo_json(&ds, &bo_sai(vec![cau(TenVrm::Head, 0.1)], vec![("d".into(), vec![1])])), "collider_ngoai");
    sai(lo_xo_json(&ds, &bo_sai(vec![cau(TenVrm::Head, 0.1)], vec![("d".into(), vec![])])), "nhom_collider_rong");
    // Theo khung: không liền cha–con, nút ngoài phạm vi, center ngoài, collider ngoài.
    sai(lo_xo_json_khung(&[chuoi(&[SO_XUONG_VRM + 1, SO_XUONG_VRM], vec![])], bo, &k), "nguoc_thu_tu");
    let ha = [TenVrm::Head.chi_so(), SO_XUONG_VRM + 1];
    sai(lo_xo_json_khung(&[chuoi(&ha, vec![])], bo, &k), "bo_cach_doi");
    sai(lo_xo_json_khung(&[chuoi(&[k.so_xuong()], vec![])], bo, &k), "khop_ngoai_khung");
    let mut c = chuoi(&toc, vec![]);
    c.tam = Some(k.so_xuong());
    sai(lo_xo_json_khung(&[c], bo, &k), "center_ngoai");
    let mut xa = cau(TenVrm::Head, 0.1);
    if let HinhVaCham::Cau(ref mut x) = xa {
        x.xuong = 999;
    }
    sai(lo_xo_json_khung(&ds, &bo_sai(vec![xa], vec![("d".into(), vec![0])]), &k), "collider_ngoai_khung");
    println!("DO so_ca_loi={so_ca}");
    assert_eq!(so_ca, 16);
}
