//! Test `be_mat`: chiếu điểm, điểm trên cạnh, điểm gần nhất trên tam giác.

use super::*;
use xuong_mat_hinh::gia::mang_phang;

#[test]
fn chieu_tren_mang_phang() {
    let (d, t) = mang_phang(5, 0.01);
    let be = BeMat::moi(&d, &t).unwrap();
    let goc = be.tai_dinh(12).unwrap();
    let p = be.chieu(Vec3::new(0.023, 0.017, 0.004), goc.tam, None);
    assert!(be.vi_tri(&p).abs_diff_eq(Vec3::new(0.023, 0.017, 0.0), 1e-7));
    assert!((p.bary.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    let k = p.khop(&t);
    assert!(k.vi_tri(&d).abs_diff_eq(be.vi_tri(&p), 1e-7));
    let c = be.tren_canh(12, 13, 0.25).unwrap();
    assert!(be.vi_tri(&c).abs_diff_eq(Vec3::new(0.0225, 0.02, 0.0), 1e-7));
    assert!(BeMat::moi(&d[..3], &t).is_err());
    assert!(BeMat::moi(&d, &[]).is_err());
    // Gợi ý ngoài phạm vi: không panic, xét mọi tam giác.
    let q = be.chieu(Vec3::new(0.023, 0.017, 0.004), 99_999, None);
    assert!(be.vi_tri(&q).abs_diff_eq(Vec3::new(0.023, 0.017, 0.0), 1e-7));
}

#[test]
fn gan_nhat_cac_vung() {
    let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Y);
    assert_eq!(gan_nhat_tam(Vec3::new(-1.0, -1.0, 0.0), a, b, c), [1.0, 0.0, 0.0]);
    assert_eq!(gan_nhat_tam(Vec3::new(0.5, -1.0, 2.0), a, b, c), [0.5, 0.5, 0.0]);
    let g = gan_nhat_tam(Vec3::new(1.0, 1.0, 0.0), a, b, c);
    assert!((g[1] - 0.5).abs() < 1e-6 && (g[2] - 0.5).abs() < 1e-6);
    let g = gan_nhat_tam(Vec3::new(0.2, 0.3, 5.0), a, b, c);
    assert!((g[1] - 0.2).abs() < 1e-6 && (g[2] - 0.3).abs() < 1e-6);
    assert_eq!(gan_nhat_tam(Vec3::X, a, a, a).iter().sum::<f32>(), 1.0);
}
