//! XUAT-3.8 trên NGƯỜI THẬT: .vrm LUÔN mang 4 xương/đỉnh (không JOINTS_1/WEIGHTS_1, Σw = 1) dù người gọi đặt k = 8;
//! đo (không assert) độ lệch lưới mọi khung giữa da cắt 4 và da đầy đủ.

mod chung_t;

use chung_t::{chuyen_dong, lech_max, luoi_khung, nguoi, vang, NGUOI};
use gltf::Semantic;
use xuong_kieu::kieu::NhanVat;
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::cat_xuong::cat_da_vrm;
use xuong_vrm::kieu::{BoXuat, GoiXuat, MetaVrm, ThemVrm, TuyChonXuat};
use xuong_xuat::kieu::CachGhiHinh;

#[test]
fn nguoi_that_vrm_chi_4_xuong() {
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        let them = ThemVrm { meta: MetaVrm { name: ca.into(), authors: vec!["xuong-vrm test".into()], ..Default::default() }, ..Default::default() };
        let goi = GoiXuat { ten: ca, nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
        // Cố ý đặt k = 8: VRM vẫn phải ghi 4 (kèm cảnh báo, không Err).
        let tc = TuyChonXuat { so_xuong_moi_dinh: 8, hinh: CachGhiHinh::Thua, ..Default::default() };
        let kq = BoXuatVrm.xuat(&goi, &tc).unwrap_or_else(|e| panic!("{ca}: {e}"));
        assert!(kq.canh_bao.iter().any(|c| c.contains("bỏ qua k = 8")), "{ca}: thiếu cảnh báo k > 4: {:?}", kq.canh_bao);
        let (doc, bo_dem, _) = gltf::import_slice(&kq.byte).unwrap_or_else(|e| panic!("{ca}: gltf: {e}"));
        let mut so_dinh = 0usize;
        for prim in doc.meshes().flat_map(|m| m.primitives().collect::<Vec<_>>()) {
            assert!(prim.get(&Semantic::Joints(1)).is_none(), "{ca}: có JOINTS_1");
            assert!(prim.get(&Semantic::Weights(1)).is_none(), "{ca}: có WEIGHTS_1");
            assert!(prim.get(&Semantic::Joints(0)).is_some(), "{ca}: thiếu JOINTS_0");
            let rd = prim.reader(|b| Some(&bo_dem[b.index()].0[..]));
            let mut sai = 0f64;
            for w in rd.read_weights(0).expect("WEIGHTS_0").into_f32() {
                so_dinh += 1;
                sai = sai.max((w.iter().map(|&x| x as f64).sum::<f64>() - 1.0).abs());
            }
            assert!(sai <= 1e-6, "{ca}: Σw lệch {sai:e}");
        }
        assert_eq!(so_dinh, nv.dinh.len(), "{ca}: số đỉnh");
        println!("{ca}: {so_dinh} đỉnh, mọi đỉnh 4 xương, Σw = 1");
    }
}

/// Đo (không assert): lệch lưới lớn nhất mọi khung giữa LBS da cắt 4 và LBS da đầy đủ.
#[test]
fn nguoi_that_do_lech_cat_k4() {
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        let (da4, tk) = cat_da_vrm(nv.da.as_ref().unwrap(), &nv.khung);
        let nv4 = NhanVat { da: Some(da4), ..nv.clone() };
        let mut lon = 0f32;
        for c in &cd {
            for f in 0..c.so_khung {
                lon = lon.max(lech_max(&luoi_khung(&nv4, c, f), &luoi_khung(&nv, c, f)));
            }
        }
        let ten = if ca == "nguoi_k8" { "vrm_cat_k4_lech_luoi_mm" } else { "vrm_cat_k4_lech_luoi_phu_mm" };
        println!("{ca}: {tk:?}");
        println!("DO {ten}={:.4}", lon * 1e3);
    }
}
