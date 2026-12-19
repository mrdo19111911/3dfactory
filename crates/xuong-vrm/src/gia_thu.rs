//! Thử khung giả + mọi thân giả (XUAT-3.1).

use super::*;
use crate::kieu::{BoXuat, GoiXuat, LoiXuat, TuyChonXuat};
use crate::{bieu_cam, bo_vrm, humanoid, lo_xo, meta, nhin, tu_the_t};
use std::collections::HashSet;

#[test]
fn khung_du_55_ten_cha_truoc_con() {
    let k = khung_gia();
    assert_eq!(k.ten_vrm.len(), SO_XUONG_VRM);
    assert_eq!(k.so_xuong(), SO_XUONG_VRM + 2);
    let ten: HashSet<_> = k.ten_vrm.iter().map(|(t, _)| t.ten()).collect();
    assert_eq!(ten.len(), 55);
    for (i, x) in k.xuong.iter().enumerate() {
        assert!(x.cha.is_none_or(|c| c < i), "cha sau con ở {}", x.ten);
    }
    for &t in &TenVrm::TAT_CA {
        let i = k.vrm_xuong(t).unwrap();
        assert_eq!(k.xuong[i].cha, t.cha_chuan().and_then(|c| k.vrm_xuong(c)), "cây sai ở {}", t.ten());
    }
    // BoKhung::moi (thân thật) nhận lại đúng dữ liệu.
    assert!(BoKhung::moi(k.xuong.clone(), k.ten_vrm.clone()).is_ok());
}

#[test]
fn ma_tran_truc_chuan_cot_y_la_dau_duoi() {
    for k in [khung_gia(), khung_gia_a()] {
        for (i, x) in k.xuong.iter().enumerate() {
            let m = x.nghi;
            assert!((m.determinant() - 1.0).abs() < 1e-4, "{}", x.ten);
            let (cx, cy) = (m.x_axis.truncate(), m.y_axis.truncate());
            assert!(cx.dot(cy).abs() < 1e-5 && (cy.length() - 1.0).abs() < 1e-5);
            assert!(x.dai > 0.0);
            if let Some(t) = k.vrm_cua(i) {
                let (_, duoi) = dau_duoi(t, if k == khung_gia() { 0.0 } else { HA_TAY_DO });
                assert!((k.duoi(i) - duoi).length() < 1e-5, "{}", x.ten);
            }
        }
    }
}

#[test]
fn chu_t_va_chu_a() {
    let (t, a) = (khung_gia(), khung_gia_a());
    let y = |k: &BoKhung, ten: TenVrm| k.xuong[k.vrm_xuong(ten).unwrap()].nghi.y_axis.truncate();
    assert!((y(&t, TenVrm::LeftUpperArm) - Vec3::X).length() < 1e-6);
    assert!((y(&t, TenVrm::RightUpperArm) + Vec3::X).length() < 1e-6);
    for ten in [TenVrm::LeftUpperArm, TenVrm::RightLowerArm] {
        let ha = (-y(&a, ten).y).asin().to_degrees();
        assert!((ha - HA_TAY_DO).abs() < 1e-3, "{} hạ {ha}°", ten.ten());
    }
    // Trái = +x, mắt/ngón chân hướng +z, cao ~1,6 m.
    assert!(t.dau(t.vrm_xuong(TenVrm::LeftHand).unwrap()).x > 0.5);
    assert!(y(&t, TenVrm::LeftToes).z > 0.99);
    let cao = t.duoi(t.vrm_xuong(TenVrm::Head).unwrap()).y;
    assert!((1.55..1.7).contains(&cao));
}

#[test]
fn luoi_va_chuyen_dong_hop_le() {
    for nv in [nhan_vat_t(), nhan_vat_a()] {
        nv.kiem().expect("lưới giả hợp lệ");
        assert_eq!(nv.hinh.len(), 3);
        chuyen_dong_gia(&nv.khung).kiem(&nv.khung).expect("chuyển động giả hợp lệ");
    }
}

#[test]
fn them_vrm_gia_tro_dung() {
    let (them, nv) = (them_vrm_gia(), nhan_vat_t());
    assert_eq!((them.bieu_cam.len(), them.lo_xo.len(), them.va_cham.hinh.len()), (3, 1, 1));
    for b in &them.bieu_cam {
        assert!(bieu_cam::la_preset(&b.ten));
        assert!(b.hinh.iter().all(|(h, _)| nv.vi_tri_hinh(h).is_some()));
    }
    assert!(them.lo_xo[0].khop.iter().all(|j| j.xuong < nv.khung.so_xuong()));
    assert!(!them.meta.con_giu_cho());
    assert_eq!(bieu_cam::PRESET_VRM.iter().collect::<HashSet<_>>().len(), 18);
}

#[test]
fn than_thuc_chay_tren_du_lieu_gia() {
    let (nv, them) = (nhan_vat_t(), them_vrm_gia());
    let ten_hinh: Vec<String> = nv.hinh.iter().map(|h| h.ten.clone()).collect();
    // Mọi hàm XUAT-3.2..3.8 đã có thân thật: chạy được trên dữ liệu giả, không còn `ChuaLam`.
    assert!(humanoid::humanoid(&nv.khung).is_ok());
    assert!(meta::meta_json(&them.meta).is_ok());
    assert!(lo_xo::lo_xo_json(&them.lo_xo, &them.va_cham).is_ok());
    assert!(bieu_cam::bieu_cam_json(&them.bieu_cam, &ten_hinh, 57).is_ok());
    assert!(nhin::nhin_json(&them.nhin.unwrap(), &nv.khung).is_ok());
    assert!(nhin::nguoi_dau_json(&them.nguoi_dau).is_ok());
    let _ = nhin::nhin_mac_dinh(&nv.khung);
    let _ = humanoid::thieu_bat_buoc(&nv.khung);
    let cd = [chuyen_dong_gia(&nv.khung)];
    assert!(tu_the_t::ve_chu_t(&nhan_vat_a(), &cd).is_ok());
    assert!(tu_the_t::do_lech_chu_t(&nv.khung).is_ok());
    assert!(bo_vrm::mo_rong_vrm(&nv.khung, &them, &ten_hinh, 57).is_ok());
}

#[test]
fn bo_xuat_vrm_qua_dyn() {
    let bo: Box<dyn BoXuat> = Box::new(bo_vrm::BoXuatVrm);
    assert_eq!((bo.ten(), bo.duoi()), ("vrm", "vrm"));
    let (nv, them) = (nhan_vat_t(), them_vrm_gia());
    let cd = [chuyen_dong_gia(&nv.khung)];
    let goi = GoiXuat {
        ten: "nguoi_gia", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None,
    };
    // Phần ghi GLB phụ thuộc XUAT-2.11: còn thân giả thì lỗi đó được trả nguyên, có rồi thì phải ghi được.
    match bo.xuat(&goi, &TuyChonXuat::default()) {
        Err(LoiXuat::ChuaLam("XUAT-2.11")) | Ok(_) => {}
        Err(e) => panic!("lỗi bất ngờ: {e}"),
    }
}
