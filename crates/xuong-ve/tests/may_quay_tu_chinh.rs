//! Cờ `tu_chinh` của máy quay (D38): xoay / kéo / cuộn bật; mọi lệnh góc nhìn hạ; `TuVua` chỉ vừa khung khi cờ tắt
//! và giữ hướng nhìn; `BoTuChinh` chỉ hạ cờ.
use xuong_ve::kieu::{LenhCam, MayQuay, Vec3};

const HOP: (Vec3, Vec3) = (Vec3::new(-0.4, 0.0, -0.3), Vec3::new(0.4, 1.7, 0.3));
const HOP_CAO: (Vec3, Vec3) = (Vec3::new(-0.5, 0.0, -0.4), Vec3::new(0.5, 2.4, 0.4));

#[test]
fn chuot_bat_co_lenh_goc_ha_co() {
    for thao_tac in [|m: &mut MayQuay| m.xoay(5.0, 3.0), |m: &mut MayQuay| m.doi(4.0, 2.0, 800.0), |m: &mut MayQuay| m.phong(1.0)] {
        let mut m = MayQuay::default();
        assert!(!m.tu_chinh);
        thao_tac(&mut m);
        assert!(m.tu_chinh);
        m.lenh(LenhCam::VuaKhung, HOP);
        assert!(!m.tu_chinh, "nút Vừa khung hạ cờ");
        thao_tac(&mut m);
        m.lenh(LenhCam::Ben, HOP);
        assert!(!m.tu_chinh, "nút góc nhìn hạ cờ");
    }
}

#[test]
fn tu_vua_khi_chua_chinh_giu_huong() {
    let mut m = MayQuay::default();
    m.lenh(LenhCam::Ben, HOP);
    let huong = (m.huong, m.nghieng);
    m.lenh(LenhCam::TuVua, HOP_CAO);
    let mut dung = MayQuay::default();
    (dung.huong, dung.nghieng) = huong;
    dung.vua_khung(HOP_CAO);
    assert_eq!((m.tam, m.khoang_cach, m.huong, m.nghieng), (dung.tam, dung.khoang_cach, huong.0, huong.1));
    assert!(!m.tu_chinh);
}

#[test]
fn tu_vua_khi_da_chinh_khong_dung_may() {
    let mut m = MayQuay::default();
    m.xoay(20.0, 5.0);
    let cu = m.clone();
    m.lenh(LenhCam::TuVua, HOP_CAO);
    assert_eq!(m, cu, "trùng từng bit");
    m.lenh(LenhCam::BoTuChinh, HOP_CAO);
    assert!(!m.tu_chinh);
    assert_eq!((m.tam, m.huong, m.nghieng, m.khoang_cach), (cu.tam, cu.huong, cu.nghieng, cu.khoang_cach), "BoTuChinh không đổi máy");
    m.lenh(LenhCam::TuVua, HOP_CAO);
    assert_ne!(m.tam, cu.tam);
}

#[test]
fn thao_tac_khong_doi_gi_khong_bat_co() {
    let mut m = MayQuay::default();
    m.xoay(0.0, 0.0);
    m.doi(0.0, 0.0, 800.0);
    m.phong(0.0);
    assert!(!m.tu_chinh, "không có thay đổi thật thì không tính là tự chỉnh");
    m.xoay(0.0, 1.0);
    assert!(m.tu_chinh);
    m.xoay(0.0, 0.0);
    assert!(m.tu_chinh, "thao tác rỗng không được hạ cờ đã bật");
}
