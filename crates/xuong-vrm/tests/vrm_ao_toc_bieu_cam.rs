//! Áo + tóc + biểu cảm trong .vrm: (1) bảng `tu_arkit` (preset bind đúng morph theo TÊN, 52 custom 1:1, tên thiếu → bỏ bind);
//! (2) người giả + `phu_gia` + `tu_arkit` qua `BoXuatVrm` → `xuong_kiem_vrm::chay::kiem_byte` 0 lỗi, có preset blink/aa/happy.
//! (Chưa chạy: lệnh test của xuong-vrm chờ phép người dùng.)

use std::collections::HashSet;
use xuong_kiem_vrm::{chay::kiem_byte, kieu::Muc};
use xuong_kieu::kieu::{Hinh, TenVrm, Vec3};
use xuong_vrm::bieu_cam_arkit::{tu_arkit, ARKIT_52};
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::gia::{nhan_vat_a, them_vrm_gia};
use xuong_vrm::kieu::{BoXuat, GoiXuat, ThemVrm, TuyChonXuat};
use xuong_xuat::phu::{gop_phu, phu_gia};

fn hinh_ten(ds: &[&str]) -> Vec<Hinh> {
    ds.iter().map(|t| Hinh { ten: t.to_string(), chi_so: vec![0], delta: vec![Vec3::Z] }).collect()
}

#[test]
fn tu_arkit_bang() {
    assert!(tu_arkit(&[]).is_empty(), "không hình → rỗng");
    assert_eq!(ARKIT_52.iter().collect::<HashSet<_>>().len(), 52);

    let day_du = tu_arkit(&hinh_ten(&ARKIT_52));
    let so_preset = day_du.iter().filter(|b| b.preset).count();
    assert_eq!((so_preset, day_du.len() - so_preset), (17, 52), "17 preset + 52 custom");
    assert!(day_du.iter().all(|b| b.ten != "neutral"), "neutral không bind");
    for b in day_du.iter().filter(|b| !b.preset) {
        assert_eq!(b.hinh, vec![(b.ten.clone(), 1.0)], "custom bind 1:1");
    }
    let bind = |ten: &str| day_du.iter().find(|b| b.preset && b.ten == ten).unwrap_or_else(|| panic!("thiếu preset {ten}"));
    let ten_bind = |ten: &str| bind(ten).hinh.iter().map(|(t, _)| t.as_str()).collect::<HashSet<_>>();
    assert_eq!(ten_bind("blink"), HashSet::from(["eyeBlinkLeft", "eyeBlinkRight"]));
    assert_eq!(ten_bind("aa"), HashSet::from(["jawOpen"]));
    assert!(ten_bind("happy").contains("mouthSmileLeft") && ten_bind("happy").contains("cheekSquintRight"));
    assert_eq!(ten_bind("lookLeft"), HashSet::from(["eyeLookOutLeft", "eyeLookInRight"]));

    // Chỉ có jawOpen + mouthSmileLeft: bind tới hình không có bị bỏ; preset hết bind bị bỏ.
    let it = tu_arkit(&hinh_ten(&["jawOpen", "mouthSmileLeft", "khong_phai_arkit"]));
    let presets: HashSet<&str> = it.iter().filter(|b| b.preset).map(|b| b.ten.as_str()).collect();
    assert!(presets.contains("aa") && presets.contains("happy") && !presets.contains("blink") && !presets.contains("angry"));
    let happy = it.iter().find(|b| b.ten == "happy").unwrap();
    assert_eq!(happy.hinh, vec![("mouthSmileLeft".to_string(), 1.0)]);
    let custom: Vec<&str> = it.iter().filter(|b| !b.preset).map(|b| b.ten.as_str()).collect();
    assert_eq!(custom, ["jawOpen", "mouthSmileLeft"], "tên lạ không thành custom");
}

#[test]
fn vrm_day_du_khong_loi() {
    let mut nv = nhan_vat_a();
    let h = 3 * TenVrm::Head.chi_so() as u32;
    let ten = ["eyeBlinkLeft", "eyeBlinkRight", "jawOpen", "mouthSmileLeft", "mouthSmileRight"];
    nv.hinh.extend(ten.iter().map(|t| Hinh { ten: t.to_string(), chi_so: vec![h, h + 1], delta: vec![Vec3::new(0.0, 0.002, 0.0); 2] }));
    let n_hinh = nv.hinh.len();
    let phu = phu_gia(&nv);
    let (nv2, vl) = gop_phu(&nv, &[], &phu).unwrap();
    assert_eq!(nv2.dinh.len(), nv.dinh.len() + phu.iter().map(|p| p.dinh.len()).sum::<usize>());

    let them = ThemVrm { bieu_cam: tu_arkit(&nv2.hinh), ..them_vrm_gia() };
    let goi = GoiXuat { ten: "nhan_vat", nhan_vat: &nv2, chuyen_dong: &[], vat_lieu: &vl, anh: &[], vrm: Some(&them), bieu_cam: None };
    let kq = BoXuatVrm.xuat(&goi, &TuyChonXuat::default()).unwrap_or_else(|e| panic!("xuất VRM: {e}"));

    let loi: Vec<_> = kiem_byte(&kq.byte).into_iter().filter(|l| l.muc == Muc::Loi).collect();
    assert!(loi.is_empty(), "kiem-vrm báo lỗi: {loi:?}");

    let glb = xuong_glb::kieu::tach(&kq.byte).unwrap();
    let ex = &glb.json["extensions"]["VRMC_vrm"]["expressions"];
    for p in ["blink", "aa", "happy"] {
        let binds = ex["preset"][p]["morphTargetBinds"].as_array().unwrap_or_else(|| panic!("thiếu preset {p}"));
        assert!(!binds.is_empty());
        for b in binds {
            assert!(b["index"].as_u64().unwrap() < n_hinh as u64, "{p}: bind index ngoài số target");
        }
    }
    assert_eq!(ex["custom"].as_object().unwrap().len(), ten.len());
}
