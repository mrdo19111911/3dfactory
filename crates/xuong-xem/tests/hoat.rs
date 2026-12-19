//! Thử lấy mẫu hoạt ảnh (lặp kín, nội suy, đường ngắn, trường hợp rỗng) trên nhân vật giả.

use glam::{Quat, Vec3};
use xuong_xem::gia::nhan_vat_gia;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::*;

#[test]
fn lay_mau_khung_nguyen_nua_khung_va_lap_kin() {
    let nv = nhan_vat_gia(8, 10);
    let ha = &nv.hoat_anh[0];
    let (r, h) = (ha.kenh[0].r.as_ref().unwrap(), &ha.hinh[0].1);
    let mut tt = TuThe::default();
    for k in [0usize, 1, 7, 15, 29] {
        lay_mau(&nv, ha, k as f32 / ha.fps, &mut tt);
        assert!(tt.cuc_bo[1].r.angle_between(r[k]) < 1e-3, "khung {k}");
        assert!((tt.hinh[0] - h[k]).abs() < 1e-4);
        assert_eq!(tt.cuc_bo[0], nv.xuong[0].nghi); // xương không có kênh giữ tư thế nghỉ
        assert_eq!(tt.cuc_bo[1].t, nv.xuong[1].nghi.t);
    }
    // nửa khung: giữa khung 7–8, và giữa khung cuối–khung 0
    for (a, b) in [(7usize, 8usize), (29, 0)] {
        lay_mau(&nv, ha, (a as f32 + 0.5) / ha.fps, &mut tt);
        assert!(tt.cuc_bo[1].r.angle_between(r[a].slerp(r[b], 0.5)) < 1e-3);
        assert!((tt.hinh[0] - 0.5 * (h[a] + h[b])).abs() < 1e-4);
    }
    // lặp kín: t = dai_giay ≡ t = 0, t âm cũng quay vòng
    let mut dau = TuThe::default();
    lay_mau(&nv, ha, 0.0, &mut dau);
    lay_mau(&nv, ha, ha.dai_giay(), &mut tt);
    assert!(tt.cuc_bo[1].r.angle_between(dau.cuc_bo[1].r) < 1e-4 && (tt.hinh[0] - dau.hinh[0]).abs() < 1e-5);
    lay_mau(&nv, ha, 7.0 / ha.fps - 3.0 * ha.dai_giay(), &mut tt);
    assert!(tt.cuc_bo[1].r.angle_between(r[7]) < 1e-3);
}

#[test]
fn lay_mau_duong_ngan_va_truong_hop_rong() {
    let mut nv = nhan_vat_gia(8, 10);
    let q = Quat::from_rotation_z(0.4);
    // hai khung cùng một phép xoay nhưng trái dấu: đường ngắn phải đứng yên
    nv.hoat_anh[0] = HoatAnh { ten: "dau".into(), fps: 10.0, so_khung: 2, kenh: vec![KenhXuong { xuong: 1, t: Some(vec![Vec3::ZERO, Vec3::X]), r: Some(vec![q, -q]), s: None }], hinh: vec![(5, vec![1.0, 1.0])] };
    let mut tt = TuThe::default();
    lay_mau(&nv, &nv.hoat_anh[0], 0.05, &mut tt);
    assert!(tt.cuc_bo[1].r.angle_between(q) < 1e-3);
    assert!((tt.cuc_bo[1].t - Vec3::new(0.5, 0.0, 0.0)).length() < 1e-5);
    assert_eq!(tt.hinh, vec![0.0]); // nút gạt số 5 không tồn tại → bỏ qua
    let con_tro = tt.cuc_bo.as_ptr();
    for (fps, so_khung) in [(0.0, 2), (-1.0, 2), (10.0, 0)] {
        nv.hoat_anh[0].fps = fps;
        nv.hoat_anh[0].so_khung = so_khung;
        lay_mau(&nv, &nv.hoat_anh[0], 0.05, &mut tt);
        assert_eq!(tt.cuc_bo, nv.tu_the_nghi().cuc_bo);
    }
    assert_eq!(con_tro, tt.cuc_bo.as_ptr(), "lay_mau không được cấp phát lại");
}

#[test]
fn kenh_thieu_khung_khong_panic() {
    let mut nv = nhan_vat_gia(8, 10);
    let q = Quat::from_rotation_z(0.4);
    // kênh xoay chỉ 1 giá trị cho hoạt ảnh 4 khung, nút gạt 2 giá trị: bỏ kênh đó, giữ tư thế nghỉ
    nv.hoat_anh[0] = HoatAnh { ten: "hong".into(), fps: 10.0, so_khung: 4, kenh: vec![KenhXuong { xuong: 1, t: Some(vec![Vec3::X; 4]), r: Some(vec![q]), s: None }], hinh: vec![(0, vec![1.0, 1.0])] };
    let mut tt = TuThe::default();
    for giay in [0.0, 0.05, 0.25, -1.0] {
        lay_mau(&nv, &nv.hoat_anh[0], giay, &mut tt);
        assert_eq!(tt.cuc_bo[1].r, nv.xuong[1].nghi.r);
        assert_eq!(tt.cuc_bo[1].t, Vec3::X, "kênh dời đủ khung vẫn dùng");
        assert_eq!(tt.hinh, vec![0.0]);
    }
}
