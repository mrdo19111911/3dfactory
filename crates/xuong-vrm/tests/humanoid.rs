//! XUAT-3.2 — so `humanoid` với đáp án Python `xuong/vang/xuat/vrm_humanoid.json` (sinh bởi
//! `vang_py/sinh_xuat_vrm.py` từ `bo_xuong._glb_vrm.vrm_mo_rong`) + các ca lỗi/cảnh báo.

use glam::Mat4;
use serde_json::Value;
use std::collections::BTreeSet;
use xuong_kieu::kieu::{BoKhung, LopXuong, TenVrm, Xuong};
use xuong_vrm::gia::khung_gia;
use xuong_vrm::humanoid::{canh_bao_phan_cap, humanoid, thieu_bat_buoc};
use xuong_vrm::kieu::LoiXuat;

fn vang() -> Value {
    let p = xuong_vang::nap::thu_muc_goc().join("xuat").join("vrm_humanoid.json");
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("thiếu đáp án {}: {e}", p.display()));
    serde_json::from_str(&s).expect("JSON đáp án hỏng")
}

/// Dựng BoKhung từ một ca của đáp án: tên xương theo đúng thứ tự nút, cha, ten_vrm (VRM → tên xương).
/// Trả kèm tên VRM lạ (Rust không biểu diễn được).
fn khung_tu_ca(ca: &Value, bo: &[&str]) -> (BoKhung, Vec<String>) {
    let ten: Vec<&str> = ca["ten_xuong"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let cha: Vec<i64> = ca["cha"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
    let ds: Vec<Xuong> = ten
        .iter()
        .zip(&cha)
        .map(|(t, &c)| Xuong {
            ten: t.to_string(), cha: (c >= 0).then_some(c as usize), nghi: Mat4::IDENTITY, dai: 0.1, lop: LopXuong::Chinh,
        })
        .collect();
    let (mut tv, mut la) = (Vec::new(), Vec::new());
    for (v, x) in ca["ten_vrm"].as_object().unwrap() {
        if bo.contains(&v.as_str()) {
            continue;
        }
        match TenVrm::tu_ten(v) {
            Some(t) => tv.push((t, ten.iter().position(|n| *n == x.as_str().unwrap()).unwrap())),
            None => la.push(v.clone()),
        }
    }
    (BoKhung::moi(ds, tv).expect("khung từ đáp án hợp lệ"), la)
}

#[test]
fn trung_dap_an_python() {
    let g = vang();
    let mut so_ca = 0;
    for (ten, ca) in g["ca"].as_object().unwrap() {
        let (k, la) = khung_tu_ca(ca, &[]);
        let (hm, canh_bao) = humanoid(&k).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let mong = &ca["humanoid"];
        let (a, b) = (hm["humanBones"].as_object().unwrap(), mong["humanBones"].as_object().unwrap());
        let lech = b.iter().filter(|(t, v)| a.get(*t) != Some(*v)).count() + a.keys().filter(|t| !b.contains_key(*t)).count();
        println!("DO {ten}.humanBones_lech={lech} (rust {} / py {})", a.len(), b.len());
        println!("DO {ten}.canh_bao_phan_cap={}", canh_bao.len());
        assert_eq!(&hm, mong, "{ten}: humanoid khác đáp án");
        assert_eq!(serde_json::json!(la), ca["bo_qua"], "{ten}: tên VRM lạ khác bo_qua Python");
        // node = chỉ số xương trong khung (cây nút ghi xương đúng thứ tự khung).
        for (t, v) in a {
            let i = v["node"].as_u64().unwrap() as usize;
            assert_eq!(Some(k.xuong[i].ten.as_str()), ca["ten_vrm"][t].as_str(), "{ten}.{t}");
        }
        so_ca += 1;
    }
    assert_eq!(so_ca, 2, "phải chạy đủ 2 ca (nguoi_k8, khung_gia_55)");
}

#[test]
fn thieu_bat_buoc_neu_du_ten() {
    let g = vang();
    let th = &g["thieu"];
    let bo: Vec<&str> = th["bo_khoi_ten_vrm"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let (k, _) = khung_tu_ca(&g["ca"][th["khung"].as_str().unwrap()], &bo);
    let mong: BTreeSet<String> = th["thieu"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    let Err(LoiXuat::ThieuXuongVrm(v)) = humanoid(&k) else { panic!("phải Err ThieuXuongVrm") };
    println!("DO thieu.so_ten={} (py {})", v.len(), mong.len());
    assert_eq!(v.iter().cloned().collect::<BTreeSet<_>>(), mong);
    let thu_tu: Vec<String> = thieu_bat_buoc(&k).iter().map(|t| t.ten().to_string()).collect();
    assert_eq!(v, thu_tu, "thứ tự theo TenVrm::BAT_BUOC");
    // Khung rỗng: thiếu đủ 15.
    let Err(LoiXuat::ThieuXuongVrm(v)) = humanoid(&BoKhung::rong()) else { panic!() };
    assert_eq!(v.len(), 15);
}

#[test]
fn trung_lap_va_ngoai_khung_la_loi() {
    let k0 = khung_gia();
    let mut k = k0.clone();
    k.ten_vrm.push((TenVrm::Hips, 3)); // TenVrm trùng
    assert!(matches!(humanoid(&k), Err(LoiXuat::DauVaoSai(_))));
    let mut k = k0.clone();
    let i = k.ten_vrm.iter().position(|(t, _)| *t == TenVrm::Jaw).unwrap();
    k.ten_vrm[i].1 = 0; // jaw trỏ cùng xương hips
    assert!(matches!(humanoid(&k), Err(LoiXuat::DauVaoSai(_))));
    let mut k = k0;
    k.ten_vrm[i].1 = 999;
    assert!(matches!(humanoid(&k), Err(LoiXuat::DauVaoSai(_))));
}

#[test]
fn canh_bao_cha_sai_phan_cap() {
    let mut k = khung_gia();
    let (hm, cb) = humanoid(&k).unwrap();
    assert_eq!(hm["humanBones"].as_object().unwrap().len(), 55);
    assert!(cb.is_empty(), "khung giả đúng cây VRM: {cb:?}");
    // Treo leftHand thẳng vào hips → cảnh báo leftHand (con của nó vẫn đúng); vẫn ghi được.
    let tay = k.vrm_xuong(TenVrm::LeftHand).unwrap();
    k.xuong[tay].cha = Some(0);
    let (_, cb) = humanoid(&k).unwrap();
    println!("DO canh_bao_tay_treo={}", cb.len());
    assert_eq!(cb.len(), 1, "{cb:?}");
    assert!(cb[0].contains("leftHand") && cb[0].contains("leftLowerArm"));
    assert_eq!(canh_bao_phan_cap(&k).unwrap(), cb);
    // Bỏ xương tuỳ chọn (chest, upperChest): tổ tiên gần nhất có mặt (spine) vẫn là tổ tiên → không cảnh báo.
    let mut k = khung_gia();
    k.ten_vrm.retain(|(t, _)| !matches!(t, TenVrm::Chest | TenVrm::UpperChest));
    assert!(humanoid(&k).unwrap().1.is_empty());
}
