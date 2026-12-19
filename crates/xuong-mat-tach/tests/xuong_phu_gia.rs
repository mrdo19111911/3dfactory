//! MAT-3.3 trên đầu giả + miệng giả (`gia::mieng_gia`): tâm mắt, quay mắt 35° giữ bán kính, răng dưới + lưỡi đi
//! cứng theo hàm, răng trên + mắt không theo hàm, khớp đi theo dáng (phép đồng dạng), cây cha–con.

use glam::Mat4;
use xuong_mat_tach::cau::khop_cau;
use xuong_mat_tach::gia::{mieng_gia, TAM_MAT_L, TAM_MAT_R};
use xuong_mat_tach::kieu::{ChaNgoai, Vec3, KHONG_CHA};
use xuong_mat_tach::tu_the_phu::{ap_tu_the, quay_quanh};
use xuong_mat_tach::xuong_phu::dung_xuong_phu;

#[test]
fn xuong_va_cay() {
    let (d, kq) = mieng_gia();
    let xp = dung_xuong_phu(&kq, &d).unwrap();
    let ten: Vec<&str> = xp.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, ["mat.L", "mat.R", "rang_tren", "rang_duoi", "luoi.0", "luoi.1", "luoi.2", "luoi.3", "luoi.4"]);
    let ngoai: Vec<Option<ChaNgoai>> = xp.cha_ngoai.clone();
    assert_eq!(&ngoai[..4], &[Some(ChaNgoai::Head), Some(ChaNgoai::Head), Some(ChaNgoai::Head), Some(ChaNgoai::Ham)]);
    assert_eq!((xp.xuong[4].cha, ngoai[4]), (KHONG_CHA, Some(ChaNgoai::Ham)));
    for k in 5..9 {
        assert_eq!((xp.xuong[k].cha as usize, ngoai[k]), (k - 1, None));
    }
    xp.da.kiem(d.len(), xp.xuong.len()).unwrap();
    assert!(xp.xuong[0].dau.vi_tri(&d).distance(TAM_MAT_L) < 5e-4);
    assert!(xp.xuong[1].dau.vi_tri(&d).distance(TAM_MAT_R) < 5e-4);
    // Đuôi mắt nhìn về +z (về phía mống).
    assert!((xp.xuong[0].duoi.vi_tri(&d) - xp.xuong[0].dau.vi_tri(&d)).normalize().z > 0.99);
    let z: Vec<f32> = xp.xuong[4..].iter().map(|x| x.dau.vi_tri(&d).z).collect();
    assert!(z.windows(2).all(|w| w[1] > w[0]), "lưỡi từ gốc ra đầu lưỡi: {z:?}");
    assert!(dung_xuong_phu(&kq, &d[..10]).is_err());
}

#[test]
fn quay_mat_35_giu_ban_kinh() {
    let (d, kq) = mieng_gia();
    let xp = dung_xuong_phu(&kq, &d).unwrap();
    let cau = &kq.tim("cau_mat_L").unwrap().dinh_goc;
    let (_, r0, _) = khop_cau(&d, cau).unwrap();
    let h = xp.xuong[0].dau.vi_tri(&d);
    for truc in [Vec3::Y, Vec3::X, Vec3::new(1.0, 1.0, 0.0)] {
        let mut rieng = vec![Mat4::IDENTITY; xp.xuong.len()];
        rieng[0] = quay_quanh(h, truc, 35f32.to_radians());
        let p = ap_tu_the(&xp, &d, Mat4::IDENTITY, Mat4::IDENTITY, &rieng).unwrap();
        let (c1, r1, _) = khop_cau(&p, cau).unwrap();
        assert!((r1 - r0).abs() <= 1e-5, "bán kính lệch {} mm", (r1 - r0).abs() * 1e3);
        assert!(c1.distance(h) < 1e-4);
        // Mắt phải không động.
        assert!(kq.tim("cau_mat_R").unwrap().dinh_goc.iter().all(|&i| p[i as usize] == d[i as usize]));
    }
}

#[test]
fn rang_duoi_luoi_cung_theo_ham() {
    let (d, kq) = mieng_gia();
    let xp = dung_xuong_phu(&kq, &d).unwrap();
    let ham = quay_quanh(Vec3::new(0.0, 1.58, 0.02), Vec3::X, 20f32.to_radians()) * Mat4::from_translation(Vec3::new(0.0, 0.0, 0.003));
    let p = ap_tu_the(&xp, &d, Mat4::IDENTITY, ham, &[]).unwrap();
    let lech = |ten: &str, m: Mat4| kq.tim(ten).unwrap().dinh_goc.iter().map(|&i| p[i as usize].distance(m.transform_point3(d[i as usize]))).fold(0f32, f32::max);
    for ten in ["rang_duoi", "luoi"] {
        assert!(lech(ten, ham) <= 1e-6, "{ten} lệch {} m", lech(ten, ham));
    }
    for ten in ["rang_tren", "cau_mat_L", "mong_mat_R", "da"] {
        assert_eq!(lech(ten, Mat4::IDENTITY), 0.0, "{ten} không theo hàm");
    }
}

#[test]
fn khop_theo_dang() {
    // Phép đồng dạng trên toàn lưới: mọi khớp phải đi đúng theo (tổ hợp affine của đỉnh).
    let (d, kq) = mieng_gia();
    let xp = dung_xuong_phu(&kq, &d).unwrap();
    let m = Mat4::from_scale_rotation_translation(Vec3::splat(1.2), glam::Quat::from_rotation_y(0.3), Vec3::new(0.01, -0.02, 0.005));
    let d2: Vec<Vec3> = d.iter().map(|&p| m.transform_point3(p)).collect();
    for x in &xp.xuong {
        for k in [&x.dau, &x.duoi] {
            assert!(k.vi_tri(&d2).distance(m.transform_point3(k.vi_tri(&d))) < 2e-6, "{}", x.ten);
        }
    }
    // Dựng lại trên lưới đã biến đổi: tâm mắt mới = ảnh của tâm mắt cũ.
    let xp2 = dung_xuong_phu(&kq, &d2).unwrap();
    assert!(xp2.xuong[0].dau.vi_tri(&d2).distance(m.transform_point3(xp.xuong[0].dau.vi_tri(&d))) < 1e-5);
}
