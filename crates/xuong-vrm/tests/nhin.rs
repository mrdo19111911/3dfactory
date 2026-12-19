//! XUAT-3.6 — `nhin_json`, `nhin_mac_dinh` (offset ở HỆ XƯƠNG ĐẦU), `nguoi_dau_json`.

use glam::{Mat4, Vec3};
use serde_json::Value;
use xuong_vrm::gia::{khung_gia, khung_gia_a};
use xuong_vrm::kieu::{BoKhung, ChuThichNguoiDau, DaiNhin, KieuNguoiDau, KieuNhin, LoiXuat, NhinVrm, TenVrm};
use xuong_vrm::nhin::{nguoi_dau_json, nhin_json, nhin_mac_dinh};

fn bo_mat(k: &BoKhung) -> BoKhung {
    // Khung không có hai mắt: bỏ chúng khỏi ten_vrm (xương vẫn còn nhưng không còn tên VRM mắt).
    let mut k = k.clone();
    k.ten_vrm.retain(|(t, _)| !matches!(t, TenVrm::LeftEye | TenVrm::RightEye));
    k
}

#[test]
fn mac_dinh_kieu_xuong_va_offset_he_dau() {
    let k = khung_gia();
    let n = nhin_mac_dinh(&k);
    assert_eq!(n.kieu, KieuNhin::Xuong);
    let (h, t, p) = (
        k.vrm_xuong(TenVrm::Head).unwrap(),
        k.vrm_xuong(TenVrm::LeftEye).unwrap(),
        k.vrm_xuong(TenVrm::RightEye).unwrap(),
    );
    let giua = (k.dau(t) + k.dau(p)) * 0.5;
    // Khung giả: đầu (0, 1.50, 0), mắt giữa (0, 1.56, 0.07) → trong hệ đầu ≈ (0, 0.06, 0.07)... kiểm bằng phép ngược.
    let the_gioi = k.xuong[h].nghi.transform_point3(n.lech_dau);
    let lech = (the_gioi - giua).length();
    println!("DO offset_he_dau_lech_m={lech:e}");
    assert!(lech < 1e-6);
    // Phân biệt hệ đầu với hệ thế giới: offset thế giới = giua − đầu; xoay đầu 90° quanh z thì hai hệ phải khác nhau.
    let mut k2 = k.clone();
    k2.xuong[h].nghi *= Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let n2 = nhin_mac_dinh(&k2);
    let kc = ((n2.lech_dau - (giua - k2.dau(h))).length(), (n2.lech_dau - n.lech_dau).length());
    println!("DO offset_khac_the_gioi_khi_xoay_dau={:.4}", kc.0);
    assert!(kc.0 > 0.01, "offset phải ở hệ đầu, không phải thế giới");
    let ve = k2.xuong[h].nghi.transform_point3(n2.lech_dau);
    assert!((ve - giua).length() < 1e-6);
    assert!(kc.1 > 0.01);
}

#[test]
fn mac_dinh_thieu_mat_la_bieu_cam() {
    let k = bo_mat(&khung_gia_a());
    let n = nhin_mac_dinh(&k);
    assert_eq!((n.kieu, n.lech_dau), (KieuNhin::BieuCam, Vec3::new(0.0, 0.06, 0.07)));
    assert!(nhin_json(&n, &k).is_ok());
}

#[test]
fn nhin_json_day_du_va_loi() {
    let k = khung_gia();
    let j = nhin_json(&nhin_mac_dinh(&k), &k).unwrap();
    assert_eq!(j["type"], "bone");
    assert_eq!(j["rangeMapHorizontalInner"]["inputMaxValue"], 90.0);
    assert_eq!(j["rangeMapVerticalUp"]["outputScale"], 10.0);
    assert_eq!(j["offsetFromHeadBone"].as_array().unwrap().len(), 3);
    for t in ["rangeMapHorizontalOuter", "rangeMapVerticalDown"] {
        assert!(j[t].is_object());
    }
    let loi = |r: Result<Value, LoiXuat>| matches!(r, Err(LoiXuat::DauVaoSai(_)));
    let n = nhin_mac_dinh(&k);
    let mut dem = 0;
    dem += usize::from(loi(nhin_json(&NhinVrm { kieu: KieuNhin::Xuong, ..n }, &bo_mat(&k)))); // bone mà thiếu mắt
    dem += usize::from(loi(nhin_json(&NhinVrm { lech_dau: Vec3::NAN, ..n }, &k)));
    let dai = |v, r| DaiNhin { vao_toi_da: v, ti_le_ra: r };
    dem += usize::from(loi(nhin_json(&NhinVrm { ngang_trong: dai(0.0, 1.0), ..n }, &k)));
    dem += usize::from(loi(nhin_json(&NhinVrm { doc_len: dai(181.0, 1.0), ..n }, &k)));
    dem += usize::from(loi(nhin_json(&NhinVrm { doc_xuong: dai(90.0, f32::NAN), ..n }, &k)));
    println!("DO nhin_so_ca_loi={dem}");
    assert_eq!(dem, 5);
    // Kiểu expression không cần mắt.
    assert!(nhin_json(&NhinVrm { kieu: KieuNhin::BieuCam, ..n }, &bo_mat(&k)).is_ok());
}

#[test]
fn nguoi_dau() {
    let ct = |n, kieu| ChuThichNguoiDau { nut_luoi: n, kieu };
    let j = nguoi_dau_json(&[ct(57, KieuNguoiDau::TuDong), ct(58, KieuNguoiDau::ChiNguoiThuNhat)]).unwrap();
    let ds = j["meshAnnotations"].as_array().unwrap();
    assert_eq!((ds.len(), ds[0]["type"].as_str(), ds[1]["type"].as_str()), (2, Some("auto"), Some("firstPersonOnly")));
    assert_eq!(ds[1]["node"], 58);
    assert!(nguoi_dau_json(&[]).unwrap()["meshAnnotations"].as_array().unwrap().is_empty());
    let trung = nguoi_dau_json(&[ct(5, KieuNguoiDau::CaHai), ct(5, KieuNguoiDau::TuDong)]);
    println!("DO nguoi_dau_trung_nut_la_loi={}", matches!(trung, Err(LoiXuat::DauVaoSai(_))));
    assert!(matches!(trung, Err(LoiXuat::DauVaoSai(_))));
}
