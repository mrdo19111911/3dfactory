//! XUAT-3.7/3.8 trên NGƯỜI THẬT (`xuong/vang/xuat/nguoi_k8`, `nguoi_phu`: 36030 đỉnh, đỉnh trộn vai/nách):
//! (i) lưới hoạt ảnh mọi khung trước/sau dựng chữ T ≤ 0,05 mm; (ii) từng đoạn tay so ±X ≤ 1°, chân không xấu đi
//! (≤ 15°); (iii) lưới nghỉ T = LBS ≤ 0,05 mm; (iv) ghi .vrm bằng `BoXuatVrm`, đọc lại, lưới mọi khung ≤ 0,05 mm so với LBS của CHÍNH da đã cắt 4 xương
//! (cùng luật miền DA — VRM luôn ghi 4 xương/đỉnh; độ lệch cắt so với da đầy đủ đo ở `vrm_4_xuong_nguoi.rs`).
//! Đặt `XUONG_VRM_RA=<thư mục>` để ghi các .vrm ra đĩa (cho kiem-vrm chạy tay).

mod chung_t;

use chung_t::{chuyen_dong, goc_chan_do, lech_hoat_anh_mm, lech_luoi_nghi_mm, lech_max, luoi_khung, nguoi, so_xuong_moi_dinh, vang, NGUOI};
use std::time::Instant;
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::kieu::{BoXuat, GoiXuat, MetaVrm, ThemVrm, TuyChonXuat};
use xuong_xuat::kieu::CachGhiHinh;
use xuong_vrm::tu_the_t::{do_lech_chu_t, ve_chu_t};
use xuong_xuat::khu_hoi::{doc_lai, luoi_khung as luoi_doc_lai};
use xuong_vrm::cat_xuong::cat_da_vrm;
use xuong_kieu::kieu::NhanVat;

#[test]
fn nguoi_that_ve_chu_t() {
    let (mut hoat_anh, mut doan, mut nghi, mut chan) = (0f32, 0f32, 0f32, 0f64);
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        let truoc = do_lech_chu_t(&nv.khung).unwrap();
        let t0 = Instant::now();
        let (moi, cd_moi) = ve_chu_t(&nv, &cd).expect("dựng chữ T người thật");
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        moi.kiem().unwrap();
        let sau = do_lech_chu_t(&moi.khung).unwrap();
        let ha = lech_hoat_anh_mm(&nv, &cd, &moi, &cd_moi);
        let ln = lech_luoi_nghi_mm(&nv, &moi, 0.0).max(lech_luoi_nghi_mm(&nv, &moi, 1.0));
        let (chan_truoc, chan_sau) = (goc_chan_do(&nv.khung), goc_chan_do(&moi.khung));
        let so_khung: usize = cd.iter().map(|c| c.so_khung).sum();
        println!("DO {ca}_so_khung={so_khung}");
        println!("DO {ca}_ve_chu_t_ms={ms:.2}");
        println!("DO {ca}_doan_tay_truoc_do={:.3}", truoc.doan_tay_do);
        println!("DO {ca}_doan_tay_sau_do={:e}", sau.doan_tay_do);
        println!("DO {ca}_tay_ngang_sau_do={:e}", sau.tay_ngang_do);
        println!("DO {ca}_mat_z_sau_do={:e}", sau.mat_z_do);
        println!("DO {ca}_chan_truoc_do={chan_truoc:.3}");
        println!("DO {ca}_chan_sau_do={chan_sau:.3}");
        println!("DO {ca}_hoat_anh_lech_mm={ha:e}");
        println!("DO {ca}_luoi_nghi_T_lech_mm={ln:e}");
        assert!(truoc.doan_tay_do > 10.0, "{ca}: người thật phải đang hạ tay");
        assert!(sau.tay_ngang_do <= 3.0 && sau.mat_z_do <= 2.0, "{ca}: {sau:?}");
        assert!(chan_sau <= 15.0 && chan_sau <= chan_truoc + 1e-3, "{ca}: chân {chan_truoc} → {chan_sau}");
        hoat_anh = hoat_anh.max(ha);
        doan = doan.max(sau.doan_tay_do);
        nghi = nghi.max(ln);
        chan = chan.max(chan_sau);
    }
    println!("DO tu_the_t_hoat_anh_lech_mm={hoat_anh:e}");
    println!("DO tu_the_t_doan_tay_lech_do={doan:e}");
    println!("DO tu_the_t_luoi_nghi_lech_mm={nghi:e}");
    println!("DO tu_the_t_chan_lech_do={chan:.3}");
    assert!(hoat_anh <= 0.05, "lưới hoạt ảnh lệch {hoat_anh} mm > 0,05");
    assert!(doan <= 1.0, "đoạn tay lệch {doan}° > 1°");
    assert!(nghi <= 0.05, "lưới nghỉ T lệch {nghi} mm > 0,05");
}

#[test]
fn nguoi_that_ghi_vrm_doc_lai() {
    let mut lon = 0f32;
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        let meta = MetaVrm { name: ca.into(), authors: vec!["xuong-vrm test".into()], ..Default::default() };
        let them = ThemVrm { meta, ..Default::default() };
        let goi = GoiXuat { ten: ca, nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
        let tc = TuyChonXuat { so_xuong_moi_dinh: so_xuong_moi_dinh(&v), hinh: CachGhiHinh::Thua, ..Default::default() };
        // Tham chiếu = LBS của da đã cắt 4 xương (đúng da .vrm mang), không phải da đầy đủ.
        let nv_cat = NhanVat { da: nv.da.as_ref().map(|d| cat_da_vrm(d, &nv.khung).0), ..nv.clone() };
        let t0 = Instant::now();
        let kq = BoXuatVrm.xuat(&goi, &tc).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if let Ok(thu_muc) = std::env::var("XUONG_VRM_RA") {
            std::fs::write(std::path::Path::new(&thu_muc).join(format!("{ca}.vrm")), &kq.byte).unwrap();
        }
        let dl = doc_lai(&kq.byte).unwrap_or_else(|e| panic!("{ca}: đọc lại: {e}"));
        assert_eq!(dl.hoat_anh.len(), cd.len(), "{ca}: số animation");
        let mut lech = 0f32;
        for (i, c) in cd.iter().enumerate() {
            for f in 0..c.so_khung {
                lech = lech.max(lech_max(&luoi_doc_lai(&dl, i, f).unwrap(), &luoi_khung(&nv_cat, c, f)));
            }
        }
        println!("DO {ca}_vrm_ghi_ms={ms:.1}");
        println!("DO {ca}_vrm_byte={}", kq.byte.len());
        println!("DO {ca}_vrm_doc_lai_hoat_anh_lech_mm={:e}", lech * 1e3);
        lon = lon.max(lech);
    }
    println!("DO vrm_doc_lai_hoat_anh_lech_mm={:e}", lon * 1e3);
    assert!(lon * 1e3 <= 0.05, "lưới đọc lại lệch {} mm", lon * 1e3);
}

/// Bộ kiểm VRM độc lập (xuong-kiem-vrm) trên .vrm người thật; in số lỗi và phần cắt k=4 lớn nhất của chính phép cắt.
#[test]
fn nguoi_that_kiem_vrm_khong_loi() {
    let (mut so_loi, mut cat_max) = (0usize, 0f64);
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        let them = ThemVrm { meta: MetaVrm { name: ca.into(), authors: vec!["xuong-vrm test".into()], ..Default::default() }, ..Default::default() };
        let goi = GoiXuat { ten: ca, nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
        let tc = TuyChonXuat { so_xuong_moi_dinh: so_xuong_moi_dinh(&v), hinh: CachGhiHinh::Thua, ..Default::default() };
        let kq = BoXuatVrm.xuat(&goi, &tc).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&kq.byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).collect();
        for l in &loi {
            println!("{ca}: LOI VRM {l:?}");
        }
        let tk = nv.da.as_ref().map(|d| cat_da_vrm(d, &nv.khung).1).unwrap_or_default();
        println!("{ca}: {} đỉnh bị cắt k=4, bỏ tb {:.4}", tk.so_dinh_cat, tk.cat_tb);
        for c in kq.canh_bao.iter().filter(|c| c.contains("VRM chỉ chứa")) {
            println!("CANH_BAO_MAU {ca}: {c}");
        }
        so_loi += loi.len();
        cat_max = cat_max.max(tk.cat_max);
    }
    println!("DO vrm_nguoi_that_so_loi={so_loi}");
    println!("DO vrm_cat_k4_phan_cat_max={cat_max:.4}");
    assert_eq!(so_loi, 0, "kiem-vrm báo lỗi trên .vrm người thật");
}
