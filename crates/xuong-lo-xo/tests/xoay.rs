//! TOC-2.3: xoay_ngan_nhat / xoay_cuc_bo — lệch hướng, xoắn, chuẩn hoá, ca biên.

use xuong_lo_xo::gia::{chuoi_10_hat, nghi_cuc_bo_gia, the_gioi_gia, tu_the_nghi_gia};
use xuong_lo_xo::kieu::{Mat4, Quat, Trs, Vec3};
use xuong_lo_xo::xoay::{xoay_cuc_bo, xoay_ngan_nhat};
use xuong_va_cham::gia::XorShift;

const SO_CA: usize = 10_000;

/// Góc giữa hai vector (f64, atan2 để chính xác khi góc nhỏ).
fn goc(a: Vec3, b: Vec3) -> f64 {
    let (a, b) = (a.as_dvec3(), b.as_dvec3());
    a.cross(b).length().atan2(a.dot(b))
}

fn don_vi_ngau_nhien(r: &mut XorShift) -> Vec3 {
    loop {
        let v = r.vec3(Vec3::splat(-1.0), Vec3::splat(1.0));
        if v.length() > 0.1 && v.length() <= 1.0 {
            return v.normalize();
        }
    }
}

fn quat_ngau_nhien(r: &mut XorShift) -> Quat {
    let truc = don_vi_ngau_nhien(r);
    Quat::from_axis_angle(truc, r.khoang(-3.14, 3.14))
}

/// Thành phần xoắn quanh `truc` (đơn vị) của q: |chiếu (x,y,z) lên truc| (phân rã swing–twist).
fn xoan(q: Quat, truc: Vec3) -> f32 {
    let q = if q.w < 0.0 { -q } else { q };
    Vec3::new(q.x, q.y, q.z).dot(truc).abs()
}

#[test]
fn ngau_nhien_cha_xoay_ti_le_deu() {
    let mut r = XorShift::moi(0x2_3);
    let (mut lech_max, mut xoan_max, mut chuan_max) = (0.0f64, 0.0f32, 0.0f32);
    for _ in 0..SO_CA {
        let s_cha = r.khoang(0.5, 2.0);
        let cha = Trs { t: r.vec3(Vec3::splat(-2.0), Vec3::splat(2.0)), r: quat_ngau_nhien(&mut r), s: Vec3::splat(s_cha) };
        let m_cha = cha.ma_tran();
        let s_cb = r.khoang(0.5, 2.0);
        let cb = Trs { t: r.vec3(Vec3::splat(-0.3), Vec3::splat(0.3)), r: quat_ngau_nhien(&mut r), s: Vec3::splat(s_cb) };
        let truc = don_vi_ngau_nhien(&mut r);
        let dau = m_cha.transform_point3(cb.t);
        let dich = don_vi_ngau_nhien(&mut r) * r.khoang(0.01, 1.0);
        let duoi = dau + dich;
        let q = xoay_cuc_bo(&m_cha, &cb, truc, duoi);
        assert!(q.is_finite());
        // Hướng đích đúng của đầu vào f32 (tính f64, tránh sai số làm tròn `dau + dich`).
        let dau_d = m_cha.as_dmat4().transform_point3(cb.t.as_dvec3());
        let dich = (duoi.as_dvec3() - dau_d).as_vec3();
        chuan_max = chuan_max.max((q.length() - 1.0).abs());
        // Áp lại vào khung: hướng đuôi mới = M_cha · T · R · S · truc.
        let m_moi = m_cha * Trs { r: q, ..cb }.ma_tran();
        let huong = m_moi.transform_vector3(truc);
        lech_max = lech_max.max(goc(huong, dich));
        xoan_max = xoan_max.max(xoan(cb.r.inverse() * q, truc));
    }
    println!("lech_max = {lech_max:e} rad, xoan_max = {xoan_max:e}, |q|-1 max = {chuan_max:e}");
    assert!(lech_max < 1e-5, "lệch {lech_max}");
    assert!(xoan_max < 1e-5, "xoắn {xoan_max}");
    assert!(chuan_max < 1e-6, "chuẩn {chuan_max}");
}

#[test]
fn ap_vao_chuoi_gia_qua_fk() {
    let (khung, _) = chuoi_10_hat();
    let nghi = nghi_cuc_bo_gia(&khung);
    let mut tt = tu_the_nghi_gia(&khung);
    let mut r = XorShift::moi(77);
    let mut lech_max = 0.0f64;
    for _ in 0..1000 {
        let b = 1 + r.chi_so(9); // xương có con (b+1)
        let w = the_gioi_gia(&khung, &tt);
        let m_cha = w[khung.xuong[b].cha.unwrap()];
        let truc = nghi[b + 1].t.normalize();
        let dich = don_vi_ngau_nhien(&mut r);
        let dau = w[b].w_axis.truncate();
        tt.cuc_bo[b].r = xoay_cuc_bo(&m_cha, &nghi[b], truc, dau + dich);
        let w2 = the_gioi_gia(&khung, &tt);
        let huong = w2[b + 1].w_axis.truncate() - w2[b].w_axis.truncate();
        lech_max = lech_max.max(goc(huong, dich));
    }
    println!("FK chuỗi giả: lech_max = {lech_max:e} rad");
    assert!(lech_max < 1e-5);
}

#[test]
fn ngan_nhat_ngau_nhien_va_khong_xoan() {
    let mut r = XorShift::moi(5);
    for _ in 0..SO_CA {
        let (a, b) = (don_vi_ngau_nhien(&mut r), don_vi_ngau_nhien(&mut r));
        let q = xoay_ngan_nhat(a, b);
        assert!((q.length() - 1.0).abs() < 1e-6);
        assert!(goc(q * a, b) < 1e-5);
        assert!(xoan(q, a) < 1e-5);
    }
}

#[test]
fn doi_dinh_va_vector_khong() {
    let mut r = XorShift::moi(9);
    for _ in 0..1000 {
        let a = don_vi_ngau_nhien(&mut r);
        let q = xoay_ngan_nhat(a, -a);
        assert!(q.is_finite() && (q.length() - 1.0).abs() < 1e-6);
        assert!(goc(q * a, -a) < 1e-5);
        assert_eq!(q, xoay_ngan_nhat(a, -a), "tất định");
    }
    for (a, b) in [(Vec3::ZERO, Vec3::X), (Vec3::Y, Vec3::ZERO), (Vec3::ZERO, Vec3::ZERO), (Vec3::X, Vec3::NAN)] {
        assert_eq!(xoay_ngan_nhat(a, b), Quat::IDENTITY);
    }
    assert_eq!(xoay_ngan_nhat(Vec3::Z, Vec3::Z * 3.0), Quat::IDENTITY);
    // Đuôi trùng đầu → giữ xoay nghỉ.
    let cb = Trs { t: Vec3::X, r: Quat::from_rotation_z(0.4), s: Vec3::ONE };
    let q = xoay_cuc_bo(&Mat4::IDENTITY, &cb, Vec3::Y, Vec3::X);
    assert!(q.is_finite() && q.dot(cb.r).abs() > 1.0 - 1e-6);
    // Đuôi ngược hẳn trục nghỉ → hướng vẫn đúng.
    let q = xoay_cuc_bo(&Mat4::IDENTITY, &Trs::DON_VI, Vec3::Y, Vec3::NEG_Y);
    assert!(goc(q * Vec3::Y, Vec3::NEG_Y) < 1e-5);
}
