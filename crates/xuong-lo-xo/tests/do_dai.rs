//! TOC-2.2: giữ độ dài đốt — 10⁵ ca seed cố định, sai số tương đối < 1e-5, lặp lại từng bit, không che NaN.

use xuong_lo_xo::do_dai::{giu_do_dai, giu_do_dai_goc, giu_do_dai_kiem, ve_cuc_bo, ve_the_gioi, HUONG_MAC_DINH};
use xuong_lo_xo::kieu::*;
use xuong_va_cham::gia::XorShift;

const SO_CA: usize = 100_000;

/// Chạy 10⁵ ca; trả (sai số tương đối lớn nhất, toàn bộ kết quả).
fn chay(seed: u64) -> (f64, Vec<Vec3>) {
    let mut r = XorShift::moi(seed);
    let mut ra = Vec::with_capacity(SO_CA);
    let mut max_sai = 0.0f64;
    for i in 0..SO_CA {
        let dau = r.vec3(Vec3::splat(-2.0), Vec3::splat(2.0));
        let l0 = r.khoang(0.02, 0.3);
        // Xen ca đuôi rất gần/rất xa đầu.
        let tam = match i % 4 {
            0 => 1e-4,
            1 => 5.0,
            _ => 0.5,
        };
        let duoi = dau + r.vec3(Vec3::splat(-tam), Vec3::splat(tam));
        let v = giu_do_dai(dau, duoi, l0);
        let dai = (v.as_dvec3() - dau.as_dvec3()).length();
        max_sai = max_sai.max((dai - l0 as f64).abs() / l0 as f64);
        ra.push(v);
    }
    (max_sai, ra)
}

#[test]
fn do_dai_dung_10_mu_5_ca() {
    let (sai, _) = chay(0x5EED_2022);
    println!("sai số tương đối lớn nhất |đốt − l0|/l0 = {sai:e}");
    assert!(sai < 1e-5, "sai {sai}");
}

#[test]
fn lap_lai_tung_bit() {
    let (_, a) = chay(42);
    let (_, b) = chay(42);
    let bit = |v: &Vec<Vec3>| v.iter().flat_map(|p| p.to_array().map(f32::to_bits)).collect::<Vec<_>>();
    assert_eq!(bit(&a), bit(&b));
}

#[test]
fn duoi_trung_dau_khong_nan() {
    let dau = Vec3::new(0.3, 1.5, -0.2);
    let v = giu_do_dai(dau, dau, 0.05);
    assert!(v.is_finite());
    assert!((v - (dau + HUONG_MAC_DINH * 0.05)).length() < 1e-7);
    // Hiệu quá nhỏ (bình phương tràn dưới về 0) cũng về hướng mặc định, không NaN.
    let w = giu_do_dai(Vec3::ZERO, Vec3::splat(1e-30), 0.05);
    assert!(w.is_finite() && ((w.length() - 0.05) / 0.05).abs() < 1e-6);
}

/// Sai tương đối lớn nhất trên 10⁵ ca đốt 3–20 mm; `dau` lấy từ `sinh`, đo so với `dau_do(dau)`.
fn sai_dot_ngan(seed: u64, mut sinh: impl FnMut(&mut XorShift) -> Vec3, f: impl Fn(Vec3, Vec3, f32) -> (Vec3, Vec3)) -> f64 {
    let mut r = XorShift::moi(seed);
    let mut max_sai = 0.0f64;
    for i in 0..SO_CA {
        let dau = sinh(&mut r);
        let l0 = r.khoang(0.003, 0.02);
        let tam = [1e-4, 0.01, 0.5, 5.0][i % 4];
        let duoi = dau + r.vec3(Vec3::splat(-tam), Vec3::splat(tam));
        let (v, dau_do) = f(dau, duoi, l0);
        let dai = (v.as_dvec3() - dau_do.as_dvec3()).length();
        max_sai = max_sai.max((dai - l0 as f64).abs() / l0 as f64);
    }
    max_sai
}

/// Điểm ngẫu nhiên trong quả cầu bán kính `r` (loại bỏ ngoài cầu; tất định theo seed).
fn trong_cau(r: &mut XorShift, ban_kinh: f32) -> Vec3 {
    loop {
        let p = r.vec3(Vec3::splat(-ban_kinh), Vec3::splat(ban_kinh));
        if p.length() <= ban_kinh {
            return p;
        }
    }
}

#[test]
fn he_cuc_bo_dot_ngan_duoi_1e_5() {
    // Toạ độ tương đối |p| ≤ 1 m, đốt 3–20 mm.
    let sai = sai_dot_ngan(0xC0C0, |r| trong_cau(r, 1.0), |d, t, l| (giu_do_dai(d, t, l), d));
    // Qua hàm hệ gốc: điểm thế giới quanh hông (0.1, 1.0, −0.05), trong 1 m.
    let goc = Vec3::new(0.1, 1.0, -0.05);
    let sai_goc = sai_dot_ngan(
        0xC0C1,
        |r| goc + trong_cau(r, 1.0),
        |d, t, l| (giu_do_dai_goc(goc, d, t, l), ve_cuc_bo(goc, d)),
    );
    // Tham khảo: toạ độ THẾ GIỚI tuyệt đối tới 2 m (giới hạn lưới f32, không assert < 1e-5).
    let sai_2m = sai_dot_ngan(0xC0C2, |r| r.vec3(Vec3::splat(-2.0), Vec3::splat(2.0)), |d, t, l| (giu_do_dai(d, t, l), d));
    println!("đốt 3–20 mm: cục bộ |p|≤1 m = {sai:e}; qua giu_do_dai_goc = {sai_goc:e}; tuyệt đối |dau| tới 2 m = {sai_2m:e}");
    assert!(sai < 1e-5, "cục bộ {sai}");
    assert!(sai_goc < 1e-5, "hệ gốc {sai_goc}");
    assert!(sai_2m < 1e-4, "2 m {sai_2m}");
}

#[test]
fn khong_che_nan_va_kiem_loi() {
    let dau = Vec3::new(0.1, 1.2, 0.0);
    for duoi in [Vec3::NAN, Vec3::new(f32::INFINITY, 0.0, 0.0), Vec3::new(0.0, f32::NEG_INFINITY, 1.0)] {
        assert!(giu_do_dai(dau, duoi, 0.05).is_nan(), "đuôi {duoi} phải ra NaN");
        assert!(giu_do_dai(duoi, dau, 0.05).is_nan());
        assert_eq!(giu_do_dai_kiem(dau, duoi, 0.05), Err(LoiLoXo::ViTriKhongHuuHan));
    }
    assert!(giu_do_dai(dau, Vec3::ZERO, f32::NAN).is_nan());
    for l0 in [0.0, -0.01, f32::NAN, f32::INFINITY] {
        assert_eq!(giu_do_dai_kiem(dau, Vec3::ZERO, l0), Err(LoiLoXo::DoDaiSai));
    }
    let duoi = Vec3::new(0.4, 1.0, 0.3);
    assert_eq!(giu_do_dai_kiem(dau, duoi, 0.05), Ok(giu_do_dai(dau, duoi, 0.05)));
    // Đuôi trùng đầu vẫn hợp lệ ở bản kiểm.
    assert!(giu_do_dai_kiem(dau, dau, 0.05).unwrap().is_finite());
}

#[test]
fn doi_he_qua_lai() {
    let goc = Vec3::new(0.13, 0.97, -0.21);
    let p = Vec3::new(0.4, 1.6, 0.25);
    let q = ve_the_gioi(goc, ve_cuc_bo(goc, p));
    assert!((q - p).abs().max_element() <= 1.2e-7, "{q} vs {p}");
}
