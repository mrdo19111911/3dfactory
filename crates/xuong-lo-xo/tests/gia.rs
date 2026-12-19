//! TOC-0.2: dữ liệu giả — chuỗi 10 hạt, cha trước con, độ dài đốt đúng; vỏ FK = FK lõi từng bit.

use xuong_lo_xo::gia::*;
use xuong_lo_xo::kieu::*;

#[test]
fn chuoi_10_hat_dung() {
    let (k, c) = chuoi_10_hat();
    assert_eq!(c.khop.len(), SO_HAT);
    assert_eq!(k.so_xuong(), SO_HAT + 1);
    for (i, x) in k.xuong.iter().enumerate() {
        assert!(x.cha.map_or(true, |p| p < i), "xương {i} đứng trước cha");
    }
    for (j, kh) in c.khop.iter().enumerate() {
        assert_eq!(kh.xuong, j + 1);
        assert_eq!(k.xuong[kh.xuong].cha, Some(j));
        // Mỗi đốt (đầu → đuôi) dài đúng 5 cm; đuôi khớp j = đầu khớp j+1.
        let (dau, duoi) = (k.dau(kh.xuong), k.duoi(kh.xuong));
        assert!(((duoi - dau).length() - DAI_DOT).abs() < 1e-6);
        if j + 1 < SO_HAT {
            assert!(duoi.distance(k.dau(kh.xuong + 1)) < 1e-6);
        }
        assert!((kh.huong_trong.length() - 1.0).abs() < 1e-6);
        assert!((0.0..=1.0).contains(&kh.can));
    }
    let tong = k.duoi(SO_HAT).distance(k.dau(0));
    assert!((tong - SO_HAT as f32 * DAI_DOT).abs() < 1e-5);
    assert_eq!(c.nhom_va_cham, vec![0]);
}

#[test]
fn khung_truc_chuan_tay_phai() {
    let (k, _) = chuoi_gia(4, 0.05, GOC, Vec3::new(1.0, -2.0, 0.5));
    for x in &k.xuong {
        let m = x.nghi;
        assert!((m.determinant() - 1.0).abs() < 1e-5);
        assert!(m.y_axis.truncate().abs_diff_eq(Vec3::new(1.0, -2.0, 0.5).normalize(), 1e-6));
    }
}

#[test]
fn fk_tam_khop_nghi() {
    let (k, _) = chuoi_10_hat();
    let tt = tu_the_nghi_gia(&k);
    let w = the_gioi_gia(&k, &tt);
    for (b, x) in k.xuong.iter().enumerate() {
        assert!(w[b].abs_diff_eq(x.nghi, 1e-5), "xương {b}");
    }
    let mut tt2 = tt.clone();
    dat_goc(&mut tt2, &tt.cuc_bo, Vec3::new(0.2, 0.0, 0.0));
    let w2 = the_gioi_gia(&k, &tt2);
    assert!((w2[SO_HAT].w_axis.x - w[SO_HAT].w_axis.x - 0.2).abs() < 1e-5);
}

#[test]
fn chuyen_dong_goc_va_khung_rong() {
    assert_eq!(goc_sin(0.0, 0.2, 10.0), Vec3::ZERO);
    assert!(goc_sin(0.025, 0.2, 10.0).x > 0.199);
    assert!(goc_rung(0.3, 0.2, 10.0).abs().max_element() <= 0.2 + 1e-6);
    assert_eq!(DongHo::default().dt, DT_CHUAN);
    // Thân khung chạy được, không panic.
    let (k, c) = chuoi_10_hat();
    let mut tt = tu_the_nghi_gia(&k);
    let mut mt = the_gioi_gia(&k, &tt);
    let mut st = xuong_lo_xo::buoc::khoi_tao(std::slice::from_ref(&c), &k, &mt);
    assert_eq!(st[0].hien.len(), SO_HAT);
    let vc = cau_the_gioi(Vec3::new(0.25, 1.4, 0.0), 0.05);
    xuong_lo_xo::buoc::buoc(&[c], &mut st, &k, &mut tt, &mut mt, &vc, DT_CHUAN);
    assert_eq!(va_cham_rong().nhom.len(), 1);
}

#[test]
fn vo_fk_trung_loi_tung_bit() {
    use xuong_kieu::kieu::{bam_f32, nghi_cuc_bo, the_gioi};
    let bit_m = |w: &[Mat4]| bam_f32(&w.iter().flat_map(|m| m.to_cols_array()).collect::<Vec<_>>());
    let bit_t = |t: &[Trs]| {
        bam_f32(&t.iter().flat_map(|x| [x.t.to_array(), x.s.to_array()].concat().into_iter().chain(x.r.to_array())).collect::<Vec<_>>())
    };
    for (k, _) in [chuoi_10_hat(), chuoi_gia(7, 0.013, Vec3::new(0.3, 1.1, -0.4), Vec3::new(0.2, -1.0, 0.7))] {
        assert_eq!(bit_t(&nghi_cuc_bo_gia(&k)), bit_t(&nghi_cuc_bo(&k)));
        let mut tt = tu_the_nghi_gia(&k);
        assert_eq!(bit_t(&tt.cuc_bo), bit_t(&nghi_cuc_bo(&k)));
        tt.cuc_bo[1].r = Quat::from_rotation_z(0.3);
        dat_goc(&mut tt, &nghi_cuc_bo(&k), Vec3::new(0.1, -0.05, 0.02));
        let mut w = Vec::new();
        the_gioi(&k, &tt, &mut w);
        assert_eq!(bit_m(&the_gioi_gia(&k, &tt)), bit_m(&w));
    }
}
