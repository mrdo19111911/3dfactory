//! Test đơn vị của `doi_hoat` (không cần file golden).

use super::*;
use crate::dong_hoc::tu_the_khung;
use crate::gia::{chuyen_dong_gia, nhan_vat_gia};
use glam::{Quat, Vec3};

/// Lệch lớn nhất từng thành phần giữa hai quaternion, coi q ≡ −q.
fn lech_q(a: Quat, b: Quat) -> f32 {
    let d = |b: Quat| (a - b).to_array().iter().fold(0.0f32, |m, x| m.max(x.abs()));
    d(b).min(d(-b))
}

fn cd_thu() -> (NhanVat, ChuyenDong) {
    let nv = nhan_vat_gia(12, 25);
    let mut cd = chuyen_dong_gia(&nv, 16);
    // Thêm tịnh tiến và xoay gốc để khứ hồi không tầm thường.
    for f in 0..cd.so_khung {
        let o = cd.o(f, 0);
        cd.tinh_tien[o] = Vec3::new(0.01 * f as f32, -0.02, 0.005 * (f as f32).sin());
        cd.xoay[o] = Quat::from_scaled_axis(Vec3::new(0.1, 0.05 * f as f32, -0.2));
    }
    (nv, cd)
}

#[test]
fn khu_hoi_chuyen_dong_hoat_anh() {
    let (nv, cd) = cd_thu();
    let ha = sang_hoat_anh(&nv, &cd);
    assert_eq!(ha.kenh.len(), 4);
    assert!(ha.kenh.iter().all(|k| k.s.is_none()));
    assert_eq!(ha.hinh, vec![(0usize, cd.hinh[0].1.clone())]);
    let cd2 = tu_hoat_anh(&nv, &ha);
    assert!(cd2.lap && cd2.meta.is_empty());
    assert_eq!((cd2.so_khung, cd2.so_xuong, cd2.fps), (cd.so_khung, cd.so_xuong, cd.fps));
    assert_eq!(cd2.hinh, cd.hinh);
    let lq = cd.xoay.iter().zip(&cd2.xoay).map(|(a, b)| lech_q(*a, *b)).fold(0.0, f32::max);
    let lt = cd.tinh_tien.iter().zip(&cd2.tinh_tien).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    assert!(lq <= 1e-6 && lt <= 1e-6, "lệch xoay {lq}, tịnh tiến {lt}");
}

#[test]
fn co_gian_khac_1_ghi_canh_bao() {
    let (nv, cd) = cd_thu();
    let mut ha = sang_hoat_anh(&nv, &cd);
    ha.kenh[2].s = Some(vec![Vec3::splat(1.1); ha.so_khung]);
    let cd2 = tu_hoat_anh(&nv, &ha);
    let cb = cd2.meta.get("canh_bao").expect("có cảnh báo");
    assert!(cb.starts_with('"') && cb.contains("cang_tay"), "{cb}");
}

#[test]
fn lay_mau_tai_khung_bang_tu_the_khung_va_lap_kin() {
    let (nv, cd) = cd_thu();
    let ha = sang_hoat_anh(&nv, &cd);
    let (mut a, mut b) = (TuThe::default(), TuThe::default());
    let so_sanh = |a: &TuThe, b: &TuThe| {
        for (x, y) in a.cuc_bo.iter().zip(&b.cuc_bo) {
            assert!(x.t.distance(y.t) <= 1e-6 && lech_q(x.r, y.r) <= 1e-6 && x.s.distance(y.s) <= 1e-6);
        }
        assert_eq!(a.cuc_bo.len(), b.cuc_bo.len());
        assert!(a.hinh.iter().zip(&b.hinh).all(|(x, y)| (x - y).abs() <= 1e-6));
    };
    for k in 0..cd.so_khung {
        lay_mau(&nv, &ha, k as f32 / ha.fps, &mut a);
        tu_the_khung(&nv, &cd, k, &mut b);
        so_sanh(&a, &b);
    }
    // Lặp kín: t = F/fps (và F/fps + k/fps) cho lại khung 0 (và k).
    tu_the_khung(&nv, &cd, 0, &mut b);
    lay_mau(&nv, &ha, ha.dai_giay(), &mut a);
    so_sanh(&a, &b);
    tu_the_khung(&nv, &cd, 3, &mut b);
    lay_mau(&nv, &ha, ha.dai_giay() + 3.0 / ha.fps, &mut a);
    so_sanh(&a, &b);
    lay_mau(&nv, &ha, 3.0 / ha.fps - ha.dai_giay(), &mut a);
    so_sanh(&a, &b);
}

/// Đợt 1: `lay_mau_nghi` (nghỉ tính sẵn) trùng tuyệt đối `lay_mau` và không cấp phát lại `ra`.
#[test]
fn lay_mau_nghi_trung_lay_mau() {
    let (nv, cd) = cd_thu();
    let ha = sang_hoat_anh(&nv, &cd);
    let nghi = nghi_cuc_bo(&nv.khung);
    let (mut a, mut b) = (TuThe::default(), TuThe::default());
    lay_mau_nghi(&nghi, nv.hinh.len(), &ha, 0.0, &mut b);
    let (p_cb, p_h) = (b.cuc_bo.as_ptr(), b.hinh.as_ptr());
    for k in 0..40 {
        let g = k as f32 * 0.037 - 0.2;
        lay_mau(&nv, &ha, g, &mut a);
        lay_mau_nghi(&nghi, nv.hinh.len(), &ha, g, &mut b);
        assert_eq!(a, b, "giây {g}");
    }
    assert_eq!((b.cuc_bo.as_ptr(), b.hinh.as_ptr()), (p_cb, p_h), "không cấp phát lại");
}

#[test]
fn lay_mau_giua_hai_khung_va_noi_ve_khung_0() {
    let (nv, cd) = cd_thu();
    let ha = sang_hoat_anh(&nv, &cd);
    let mut a = TuThe::default();
    let g = &cd.hinh[0].1;
    lay_mau(&nv, &ha, 4.5 / ha.fps, &mut a);
    assert!((a.hinh[0] - 0.5 * (g[4] + g[5])).abs() <= 1e-6);
    // Giữa khung cuối và khung 0: nội suy về khung 0.
    let f = cd.so_khung - 1;
    lay_mau(&nv, &ha, (f as f32 + 0.5) / ha.fps, &mut a);
    assert!((a.hinh[0] - 0.5 * (g[f] + g[0])).abs() <= 1e-6);
    let t = &ha.kenh[0].t.as_ref().unwrap();
    assert!(a.cuc_bo[0].t.distance(t[f].lerp(t[0], 0.5)) <= 1e-6);
    // Hoạt ảnh rỗng → tư thế nghỉ.
    let rong = HoatAnh { fps: 30.0, ..Default::default() };
    lay_mau(&nv, &rong, 0.3, &mut a);
    assert_eq!(a, nv.tu_the_nghi());
}
