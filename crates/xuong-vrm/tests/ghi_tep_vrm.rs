//! Ghi 2 tệp .vrm người thật (Antonia mặc định) ra `xuong/kiem/thu_vrm/ra/` để thử bằng three-vrm trên trình duyệt.
//! Không assert gì ngoài việc ghi được; kiểm tra do trang `kiem/thu_vrm` làm.

mod chung_t;

use chung_t::{chuyen_dong, nguoi, vang, NGUOI};
use std::path::PathBuf;
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::kieu::{BieuCamVrm, BoXuat, GoiXuat, MetaVrm, ThemVrm, TuyChonXuat};
use xuong_xuat::kieu::CachGhiHinh;

#[test]
fn ghi_tep_vrm_nguoi() {
    let ra = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/thu_vrm/ra");
    std::fs::create_dir_all(&ra).unwrap();
    for ca in NGUOI {
        let v = vang(ca);
        let (nv, cd) = (nguoi(&v, ca), chuyen_dong(&v));
        // Biểu cảm: ba preset đầu bind vào ba nút gạt đầu của người (nếu có).
        let preset = ["happy", "blink", "aa"];
        let bieu_cam = nv
            .hinh
            .iter()
            .zip(preset)
            .map(|(h, p)| BieuCamVrm { ten: p.into(), preset: true, hinh: vec![(h.ten.clone(), 1.0)], ..Default::default() })
            .collect();
        let them = ThemVrm { meta: MetaVrm { name: ca.into(), authors: vec!["xuong-vrm thu".into()], ..Default::default() }, bieu_cam, ..Default::default() };
        let goi = GoiXuat { ten: ca, nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
        let tc = TuyChonXuat { so_xuong_moi_dinh: 4, hinh: CachGhiHinh::Thua, ..Default::default() };
        let kq = BoXuatVrm.xuat(&goi, &tc).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let tep = ra.join(format!("{ca}.vrm"));
        std::fs::write(&tep, &kq.byte).unwrap();
        println!("{ca}: {} byte, {} hình, {} chuyển động, cảnh báo {:?} -> {}", kq.byte.len(), nv.hinh.len(), cd.len(), kq.canh_bao, tep.display());
    }
}

/// Tệp GIẢ (không phải Antonia): người giả có nút gạt + 3 biểu cảm + lò xo, để chạy thử đường kiểm biểu cảm của trang.
#[test]
fn ghi_tep_vrm_gia() {
    use xuong_vrm::gia::{chuyen_dong_gia, nhan_vat_t, them_vrm_gia};
    let ra = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/thu_vrm/ra");
    std::fs::create_dir_all(&ra).unwrap();
    let (nv, them) = (nhan_vat_t(), them_vrm_gia());
    let cd = vec![chuyen_dong_gia(&nv.khung)];
    let goi = GoiXuat { ten: "nguoi_gia", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
    let tc = TuyChonXuat { so_xuong_moi_dinh: 4, hinh: CachGhiHinh::Thua, ..Default::default() };
    let kq = BoXuatVrm.xuat(&goi, &tc).unwrap();
    std::fs::write(ra.join("nguoi_gia.vrm"), &kq.byte).unwrap();
    println!("nguoi_gia: {} byte, {} hình", kq.byte.len(), nv.hinh.len());
}
