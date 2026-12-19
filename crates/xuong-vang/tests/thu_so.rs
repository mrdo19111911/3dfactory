//! Test hàm so và báo cáo.

use glam::{Mat4, Quat, Vec3};
use xuong_vang::bao_cao::COT;
use xuong_vang::kieu::{BaoCao, Nguong};
use xuong_vang::{nguong, so};

#[test]
fn bat_dung_o_lech_lon_nhat() {
    let vang = [0.0, 1.0, 2.0, 3.0, 4.0];
    let thuc = [0.0, 1.0 + 1e-6, 2.0 - 5e-3, 3.0 + 1e-3, 4.0];
    let kq = so::so_so("ra.x", &thuc, &vang, Nguong::tuyet_doi(1e-2));
    assert!(kq.dat);
    assert_eq!(kq.o_lech_max, 2);
    assert!((kq.lech_max - 5e-3).abs() < 1e-12);
    let kq = so::so_so("ra.x", &thuc, &vang, Nguong::tuyet_doi(1e-3));
    assert!(!kq.dat && kq.o_lech_max == 2);
    // Ngưỡng RMS chặn được dù max đạt.
    assert!(!so::so_so("ra.x", &thuc, &vang, Nguong::co_rms(1e-2, 1e-4)).dat);
    // Vec3: lệch Euclid, chỉ số vector.
    let v = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let t = [Vec3::ZERO, Vec3::X, Vec3::new(3e-5, 1.0, 4e-5)];
    let kq = so::so_vec3("ra.dinh", &t, &v, Nguong::tuyet_doi(nguong::VI_TRI_M));
    assert!(!kq.dat && kq.o_lech_max == 2 && (kq.lech_max - 5e-5).abs() < 1e-9, "{kq:?}");
}

#[test]
fn mat4_bat_dung_hang_cot() {
    let v = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0))];
    let t = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(1.0, 2.5, 3.0))];
    let kq = so::so_mat4("ra.nghi", &t, &v, Nguong::tuyet_doi(nguong::VI_TRI_M));
    assert!(!kq.dat && kq.o_lech_max == 1 && (kq.lech_max - 0.5).abs() < 1e-7);
    assert!(kq.ghi_chu.contains("[1, 3]"), "{}", kq.ghi_chu); // numpy M[1,3] = ty
    assert!(so::so_mat4("ra.nghi", &v, &v, Nguong::tuyet_doi(0.0)).dat);
}

#[test]
fn quat_q_bang_tru_q_va_do_goc() {
    let a = [Quat::from_rotation_z(0.3), Quat::from_rotation_x(-1.2)];
    let b = [-a[0], -a[1]];
    let kq = so::so_quat("ra.xoay", &a, &b, nguong::GOC_RAD);
    assert!(kq.dat && kq.lech_max < 1e-6, "{kq:?}");
    let c = [a[0], Quat::from_rotation_x(-1.2 + 1e-3)];
    let kq = so::so_quat("ra.xoay", &c, &a, nguong::GOC_RAD);
    assert!(!kq.dat && kq.o_lech_max == 1 && (kq.lech_max - 1e-3).abs() < 2e-5, "{kq:?}");
}

#[test]
fn khac_do_dai_va_nan_thi_truot() {
    let kq = so::so_so("ra.x", &[1.0, 2.0], &[1.0, 2.0, 3.0], Nguong::tuyet_doi(1.0));
    assert!(!kq.dat && kq.ghi_chu.contains("thực 2") && kq.ghi_chu.contains("vàng 3"), "{kq:?}");
    let kq = so::so_vec3("ra.dinh", &[Vec3::ZERO], &[], Nguong::tuyet_doi(1.0));
    assert!(!kq.dat && kq.ghi_chu.contains("khác độ dài"));
    let kq = so::so_so("ra.x", &[1.0, f64::NAN], &[1.0, 2.0], Nguong::tuyet_doi(1e9));
    assert!(!kq.dat && kq.o_lech_max == 1 && kq.ghi_chu.contains("NaN"));
    let kq = so::so_so("ra.x", &[1.0], &[f64::NAN], Nguong::tuyet_doi(1e9));
    assert!(!kq.dat);
    let q = [Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0)];
    assert!(!so::so_quat("ra.q", &q, &[Quat::IDENTITY], 1.0).dat);
    let m = [Mat4::from_translation(Vec3::new(f32::NAN, 0.0, 0.0))];
    assert!(!so::so_mat4("ra.m", &m, &[Mat4::IDENTITY], Nguong::tuyet_doi(1e9)).dat);
    assert!(so::so_so("ra.rong", &[], &[], Nguong::tuyet_doi(0.0)).dat);
}

#[test]
fn nguyen_va_chuoi_bang_tuyet_doi() {
    assert!(so::so_nguyen("ra.i", &[1, 2, 3], &[1, 2, 3]).dat);
    let kq = so::so_nguyen("ra.i", &[1, 2, 4], &[1, 2, 3]);
    assert!(!kq.dat && kq.o_lech_max == 2);
    let ten = vec!["hông".to_string(), "đùi.L".to_string()];
    assert!(so::so_chuoi("ra.ten", &["hông", "đùi.L"], &ten).dat);
    let kq = so::so_chuoi("ra.ten", &["hông", "đùi.R"], &ten);
    assert!(!kq.dat && kq.o_lech_max == 1 && kq.ghi_chu.contains("đùi.R"));
    let kq = so::so_f32("ra.f", &[1.0, 2.0], &[1.0, 2.0 + 1e-7], Nguong::tuyet_doi(nguong::F32_DON));
    assert!(kq.dat);
}

#[test]
fn bang_du_cot_va_kiem() {
    let mut bc = BaoCao::moi("loi/gia");
    bc.them(so::so_so("ra.a", &[1.0], &[1.0], Nguong::tuyet_doi(nguong::F64_CHAT)))
        .them(so::so_so("ra.b", &[1.0, 2.0], &[1.0, 2.1], Nguong::co_rms(1e-3, 1e-3)));
    assert!(!bc.dat());
    let b = bc.bang();
    println!("{b}");
    for c in COT {
        assert!(b.lines().nth(1).unwrap().contains(c), "thiếu cột {c}:\n{b}");
    }
    assert!(b.contains("ra.a") && b.contains("ĐẠT") && b.contains("TRƯỢT") && b.contains("1/2"));
    let loi = std::panic::catch_unwind(move || bc.kiem()).unwrap_err();
    let s = loi.downcast_ref::<String>().unwrap();
    assert!(s.contains("KHÔNG ĐẠT") && s.contains("ra.b"), "{s}");
    let mut tot = BaoCao::moi("loi/tot");
    tot.them(so::so_nguyen("ra.i", &[1], &[1]));
    tot.kiem();
}
