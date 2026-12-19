//! DA-3.6 — tam giác lật. Dữ liệu giả (không cần đáp án) + so đáp án `do_*.npz` (tat bắt buộc, bat TẠM).

mod chung_lat;

use std::sync::OnceLock;

use chung_lat::*;
use xuong_do_da::{gia, lat::*};
use xuong_kieu::kieu::*;

#[test]
fn gia_bo_lat_dem_dung() {
    let (nghi, moi, tam) = gia::bo_lat();
    let nv = NhanVat { ten: "bo_lat".into(), dinh: nghi, tam: tam.clone(), ..Default::default() };
    let mn = mat_na_lat(&nv, &[], &moi, &tam);
    assert_eq!(dem_lat(&nv, &[], &moi, &tam) as usize, gia::SO_TAM_LAT);
    let vi_tri: Vec<usize> = mn.iter().enumerate().filter(|x| *x.1).map(|x| x.0).collect();
    assert_eq!(vi_tri, vec![1, 4, 6]);
}

/// Xoay cứng cả lưới bằng 1 xương có da: không tam giác nào lật; giữ đỉnh nhưng ma trận xoay 180° → lật hết.
#[test]
fn gia_xoay_cung_khong_lat() {
    let (nghi, _, tam) = gia::bo_lat();
    let n = nghi.len();
    let da = Da { con_tro: (0..=n as u32).collect(), xuong: vec![0; n], trong_so: vec![1.0; n] };
    let nv = NhanVat { ten: "x".into(), dinh: nghi.clone(), tam: tam.clone(), da: Some(da), ..Default::default() };
    let m = Mat4::from_rotation_translation(Quat::from_axis_angle(Vec3::new(1.0, 2.0, -0.5).normalize(), 2.7), Vec3::ONE);
    let moi: Vec<Vec3> = nghi.iter().map(|p| m.transform_point3(*p)).collect();
    assert_eq!(dem_lat(&nv, &[m], &moi, &tam), 0);
    let m180 = Mat4::from_rotation_x(std::f32::consts::PI);
    assert_eq!(dem_lat(&nv, &[m180], &nghi, &tam) as usize, tam.len());
}

/// R̄ không chuẩn hoá: trộn 2 xương nửa nửa (I và xoay 2 rad quanh x) — kiểm ma trận trộn và dấu.
#[test]
fn gia_xoay_tron_trung_binh() {
    let dinh = vec![Vec3::ZERO, Vec3::X, Vec3::Z * -1.0];
    let da = Da { con_tro: vec![0, 2, 4, 6], xuong: vec![0, 1, 0, 1, 0, 1], trong_so: vec![0.5; 6] };
    let nv = NhanVat { ten: "x".into(), dinh: dinh.clone(), tam: vec![[0, 1, 2]], da: Some(da), ..Default::default() };
    let m = [Mat4::IDENTITY, Mat4::from_rotation_x(2.0)];
    let r = xoay_tron(&nv, &m);
    let ky_vong = (Mat3::IDENTITY + Mat3::from_rotation_x(2.0)) * 0.5;
    assert!(r.iter().all(|x| x.abs_diff_eq(ky_vong, 1e-6)));
    // n0 = +y; R̄·n0 = (0, (1+cos 2)/2, sin 2/2) ≈ (0; 0,29; 0,45); mới đảo chiều → n1 = −y → tích −0,29 < 0 → lật.
    let lat = dem_lat(&nv, &m, &[Vec3::ZERO, Vec3::Z * -1.0, Vec3::X], &[[0, 1, 2]]);
    assert_eq!(lat, 1);
}

/// Thống kê (tat, bat) tính MỘT lần cho cả hai test đáp án.
fn thong_ke() -> &'static [ThongKe; 2] {
    static TK: OnceLock<[ThongKe; 2]> = OnceLock::new();
    TK.get_or_init(|| {
        let mut tk = [ThongKe::default(), ThongKe::default()];
        moi_ca(|ca| {
            for (b, t) in ca.bien.iter().zip(tk.iter_mut()) {
                let xoay = xoay_tron_f64(Some(&b.da), ca.dinh_nghi.len(), &b.ma_tran);
                for g in &ca.nhom {
                    t.so_nhom += 1;
                    let mn = mat_na_lat_f64(&ca.dinh_nghi, &xoay, &b.dinh_moi, &g.tam);
                    let dem = mn.iter().filter(|&&x| x).count() as i64;
                    let dv = so_nguyen(&ca.v, &khoa_ra(b.ten, &g.ten, "lat"));
                    t.o(dem == dv, (dem - dv).abs() as f64, || format!("{}/{}/{} lat {dem} ≠ {dv}", ca.ten, b.ten, g.ten));
                    let mv = mat_na(&ca.v, &khoa_ra(b.ten, &g.ten, "mat_na_lat"));
                    let khac = mn.iter().zip(&mv).filter(|(a, b)| a != b).count() + mn.len().abs_diff(mv.len());
                    t.o(khac == 0, khac as f64, || format!("{}/{}/{} mat_na_lat khác {khac} ô", ca.ten, b.ten, g.ten));
                }
            }
        });
        tk
    })
}

#[test]
fn vang_tat_lat() {
    let t = &thong_ke()[0];
    t.in_ra("DA-3.6 tat (lat + mat_na_lat)");
    assert!(t.lech.is_empty(), "tat lệch: {:?}", t.lech);
}

#[test]
fn tam_vang_bat_lat() {
    let t = &thong_ke()[1];
    t.in_ra("DA-3.6 bat TẠM (lat + mat_na_lat)");
    assert!(t.lech.is_empty(), "bat lệch: {:?}", t.lech);
}
