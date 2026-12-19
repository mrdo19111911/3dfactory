//! Test đơn vị của `gia` (không cần file golden; so golden `loi/gia_fk` nằm ở `tests/vang_fk.rs`).

use super::*;
use crate::ten_vrm::TenVrm;

#[test]
fn hinh_dang_ong_gia() {
    let nv = nhan_vat_gia(12, 25);
    assert_eq!((nv.dinh.len(), nv.tam.len()), (300, 576));
    assert_eq!(nv.khung.so_xuong(), 4);
    assert_eq!(nv.khung.vrm_xuong(TenVrm::LeftLowerArm), Some(2));
    assert_eq!(nv.hinh[0].chi_so.len(), 72);
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.so_dinh(), 300);
    for i in 0..300 {
        let (xs, ws) = da.hang(i);
        assert!(!xs.is_empty() && xs.len() <= 4);
        assert!((ws.iter().sum::<f32>() - 1.0).abs() <= 1e-5);
        assert!(ws.windows(2).all(|w| w[0] >= w[1]));
    }
    // Đầu xương cang_tay ở khuỷu, cột Y = +x, cột Z = +z.
    let x = &nv.khung.xuong[2];
    assert!(x.nghi.w_axis.truncate().abs_diff_eq(Vec3::new(KHUYU, CAO, 0.0), 1e-6));
    assert!(x.nghi.y_axis.truncate().abs_diff_eq(Vec3::X, 1e-6));
    assert!(x.nghi.z_axis.truncate().abs_diff_eq(Vec3::Z, 1e-6));
    // Mọi đỉnh cách trục đúng bán kính.
    assert!(nv.dinh.iter().all(|p| ((p.y - CAO).hypot(p.z) - BAN_KINH).abs() < 1e-6));
}

#[test]
fn chuyen_dong_gia_dung_hinh_dang() {
    let nv = nhan_vat_gia(12, 25);
    let cd = chuyen_dong_gia(&nv, 16);
    assert_eq!((cd.so_khung, cd.so_xuong, cd.fps, cd.ten.as_str()), (16, 4, 30.0, "gia"));
    let g = &cd.hinh[0].1;
    assert!(g[0].abs() < 1e-6 && g[15].abs() < 1e-6 && g.iter().cloned().fold(0.0, f32::max) > 0.99);
    // Xoay khuỷu chỉ quanh Z, cổ tay chỉ quanh Y; xương 0, 1 đứng nghỉ.
    for f in 0..16 {
        let (k, c) = (cd.xoay[cd.o(f, 2)], cd.xoay[cd.o(f, 3)]);
        assert!(k.x == 0.0 && k.y == 0.0 && c.x == 0.0 && c.z == 0.0);
        assert_eq!(cd.xoay[cd.o(f, 1)], glam::Quat::IDENTITY);
    }
}

#[test]
fn may_nguoi_gia_phinh_doi_dung_dinh_giua_cang_tay() {
    let mut m = MayNguoiGia::moi();
    let (mut truoc, mut sau) = (Vec::new(), Vec::new());
    m.luoi_nghi(&mut truoc);
    assert_eq!(truoc, m.goc.dinh);
    let k = m.thanh().iter().position(|t| t.ten == "phinh").unwrap();
    assert!(!m.thanh_doi_xuong(k));
    m.dat_thanh(k, 1.0);
    m.luoi_nghi(&mut sau);
    let doi: Vec<u32> = (0..truoc.len()).filter(|&i| truoc[i] != sau[i]).map(|i| i as u32).collect();
    assert_eq!(doi, m.goc.hinh[0].chi_so);
    assert_eq!(doi.len(), 72);
    // Mọi đỉnh bị đổi nằm giữa khuỷu và cổ tay, và phình ra xa trục.
    for &i in &doi {
        let (a, b) = (truoc[i as usize], sau[i as usize]);
        assert!(a.x > KHUYU && a.x < CO_TAY);
        assert!((b.y - CAO).hypot(b.z) > (a.y - CAO).hypot(a.z) + 0.01);
    }
    m.dat_thanh(k, 5.0);
    assert_eq!(m.gia_tri(k), 1.0);
}

#[test]
fn may_nguoi_gia_dai_tay_va_dung_nhan_vat() {
    let mut m = MayNguoiGia::moi();
    let k = m.thanh().iter().position(|t| t.ten == "dai_tay").unwrap();
    assert!(m.thanh_doi_xuong(k));
    m.dat_thanh(k, 1.2);
    let nv = m.dung_nhan_vat(&TuyChonDung::default()).unwrap();
    assert!((nv.khung.dau(3).x - CO_TAY * 1.2).abs() < 1e-6);
    assert!((nv.dinh.iter().map(|p| p.x).fold(0.0, f32::max) - CUOI * 1.2).abs() < 1e-6);
    assert_eq!(m.tam(), &nv.tam[..]);
    // Hạ tay 90°: bàn tay chỉ xuống (cột Y của xương ban_tay = −y).
    let tc = TuyChonDung { ha_tay_do: 90.0, so_xuong_moi_dinh: 0 };
    let nv = m.dung_nhan_vat(&tc).unwrap();
    assert!(nv.khung.xuong[3].nghi.y_axis.truncate().abs_diff_eq(-Vec3::Y, 1e-6));
    assert!(nv.khung.dau(3).abs_diff_eq(Vec3::new(0.0, CAO - CO_TAY * 1.2, 0.0), 1e-5));
    let loi = TuyChonDung { ha_tay_do: f32::NAN, so_xuong_moi_dinh: 0 };
    assert!(m.dung_nhan_vat(&loi).is_err());
}
