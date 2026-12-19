//! TOC-2.2 (sau sửa f64) qua cả bước ghép: đốt 3–20 mm ở |p| tới 2 m, sai tương đối độ dài ≪ 1e-5.
//! TOC-2.6/2.7 (`#[ignore]`, chạy bằng `cargo test --release -p xuong-lo-xo --test buoc_toc_do -- --ignored
//! --nocapture`): 40 chuỗi × 8 khớp × 12 collider chồng nhau, đo ms/khung bản release.

use std::time::Instant;
use xuong_kieu::kieu::{the_gioi, Cau, DVec3, HinhVaCham, LopXuong, VienNang, Xuong};
use xuong_lo_xo::buoc::{buoc, khoi_tao};
use xuong_lo_xo::gia::*;
use xuong_lo_xo::kieu::*;

#[test]
fn do_dai_f64_dot_3_20_mm_toi_2_m() {
    let mut sai_max = 0.0f64;
    for (l, huong) in [(0.003f32, Vec3::NEG_X), (0.007, Vec3::new(-1.0, 0.3, 0.2)), (0.02, Vec3::NEG_X)] {
        let goc = Vec3::new(1.0, 1.55, 0.6);
        let (khung, chuoi) = chuoi_gia(SO_HAT, l, goc, huong);
        let mut chuoi = chuoi;
        chuoi.khop.iter_mut().for_each(|k| (k.luc_trong, k.r_cham) = (1.0, 0.002));
        let vc = cau_the_gioi(goc + Vec3::new(-2.0 * l, -3.0 * l, 0.0), 2.0 * l);
        let (nghi, mut tt) = (nghi_cuc_bo_gia(&khung), tu_the_nghi_gia(&khung));
        let mut mt = the_gioi_gia(&khung, &tt);
        let mut st = khoi_tao(std::slice::from_ref(&chuoi), &khung, &mt);
        let mut p_max = 0.0f64;
        for b in 0..600 {
            dat_goc(&mut tt, &nghi, goc_rung(b as f32 * DT_CHUAN, 0.01, 3.0));
            the_gioi(&khung, &tt, &mut mt);
            buoc(std::slice::from_ref(&chuoi), &mut st, &khung, &mut tt, &mut mt, &vc, DT_CHUAN);
            for j in 0..SO_HAT {
                let dau = mt[j].as_dmat4().transform_point3(tt.cuc_bo[j + 1].t.as_dvec3());
                let l0 = st[0].nghi[j].l0;
                sai_max = sai_max.max(((st[0].hien[j] - dau).length() - l0).abs() / l0);
                p_max = p_max.max(st[0].hien[j].length());
            }
        }
        assert!(p_max <= 2.0 && p_max > 1.8, "|p| max {p_max}");
    }
    println!("đốt 3–20 mm, |p| ≤ 2 m, 600 bước ghép: sai tương đối độ dài max = {sai_max:e}");
    assert!(sai_max < 1e-12, "{sai_max}");
}

/// Xương có ma trận nghỉ: cột Y = `huong`, đầu tại `dau`.
fn xuong(ten: String, cha: Option<usize>, dau: Vec3, huong: Vec3, dai: f32) -> Xuong {
    let nghi = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, huong.normalize()), dau);
    Xuong { ten, cha, nghi, dai, lop: LopXuong::Mem }
}

/// Đầu (xương 0) + 40 chuỗi × 8 đốt 3 cm mọc quanh đầu ở bán kính `r_chan`, và 12 collider chồng (đầu,
/// cổ, vai, ngực, tay). `r_chan` = 0,13: chân tóc ngoài collider (bố trí VRM thường gặp); 0,10: nhiều chân
/// tóc nằm SÂU trong collider đầu (cả mặt cầu l0 nằm trong → bất khả mỗi khung) — ca nặng.
fn canh_toc(r_chan: f32) -> (BoKhung, Vec<ChuoiLoXo>, VaChamTheGioi) {
    let tam = Vec3::new(0.0, 1.6, 0.0);
    let mut x = vec![xuong("dau".into(), None, tam, Vec3::Y, 0.1)];
    let mut chuoi = Vec::new();
    for c in 0..40 {
        let az = std::f32::consts::TAU * c as f32 / 40.0;
        let ra = Vec3::new(az.cos() * 0.8, 0.6 - 0.4 * (c % 3) as f32, az.sin() * 0.8).normalize();
        let huong = (ra + Vec3::new(0.0, -1.2, 0.0)).normalize();
        let mut khop = Vec::new();
        for k in 0..8 {
            let cha = if k == 0 { 0 } else { x.len() - 1 };
            khop.push(KhopLoXo { luc_trong: 1.0, cung: 0.5, r_cham: 0.005, ..khop_mac_dinh(x.len()) });
            x.push(xuong(format!("toc_{c}_{k}"), Some(cha), tam + ra * r_chan + huong * (0.03 * k as f32), huong, 0.03));
        }
        chuoi.push(ChuoiLoXo { khop, nhom_va_cham: vec![0], tam: None });
    }
    let cau = |t: Vec3, r| HinhVaCham::Cau(Cau { xuong: 0, tam: t, r });
    let vn = |a: Vec3, b: Vec3, r| HinhVaCham::VienNang(VienNang { xuong: 0, a, b, r });
    let hinh = vec![
        cau(tam, 0.09),
        cau(tam + Vec3::new(0.0, 0.0, 0.04), 0.085),
        cau(tam + Vec3::new(0.0, 0.02, -0.03), 0.085),
        vn(Vec3::new(0.0, 1.45, 0.0), Vec3::new(0.0, 1.55, 0.0), 0.05),
        vn(Vec3::new(0.05, 1.42, 0.0), Vec3::new(0.2, 1.42, 0.0), 0.05),
        vn(Vec3::new(-0.05, 1.42, 0.0), Vec3::new(-0.2, 1.42, 0.0), 0.05),
        cau(Vec3::new(0.0, 1.3, 0.02), 0.12),
        vn(Vec3::new(0.2, 1.42, 0.0), Vec3::new(0.25, 1.15, 0.0), 0.045),
        vn(Vec3::new(-0.2, 1.42, 0.0), Vec3::new(-0.25, 1.15, 0.0), 0.045),
        vn(Vec3::new(-0.1, 1.25, 0.05), Vec3::new(0.1, 1.25, 0.05), 0.08),
        vn(Vec3::new(-0.1, 1.25, -0.05), Vec3::new(0.1, 1.25, -0.05), 0.08),
        cau(Vec3::new(0.0, 1.1, 0.0), 0.13),
    ];
    let vc = VaChamTheGioi { nhom: vec![(0..hinh.len() as u32).collect()], hinh };
    (BoKhung::moi(x, Vec::new()).expect("khung tóc giả"), chuoi, vc)
}

/// Băm FNV-1a các bit f64 (để đối chiếu từng bit trước/sau khi tối ưu).
fn bam_dvec3(ds: impl Iterator<Item = DVec3>) -> u64 {
    ds.flat_map(|p| [p.x, p.y, p.z]).fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x.to_bits()).wrapping_mul(0x100_0000_01b3))
}

/// Đo `buoc` (không gồm FK) trung bình mỗi khung trên `so` khung sau `lam_nong` khung.
fn do_canh(r_chan: f32) -> (f64, f64, DemBuoc) {
    let (khung, chuoi, vc) = canh_toc(r_chan);
    let (nghi, mut tt) = (nghi_cuc_bo_gia(&khung), tu_the_nghi_gia(&khung));
    let mut mt = the_gioi_gia(&khung, &tt);
    let mut st = khoi_tao(&chuoi, &khung, &mt);
    let (mut t_buoc, mut t_fk, mut dem) = (0.0f64, 0.0f64, DemBuoc::default());
    let (lam_nong, so) = (120, 3000);
    for b in 0..lam_nong + so {
        dat_goc(&mut tt, &nghi, goc_rung(b as f32 * DT_CHUAN, 0.05, 2.0));
        let t0 = Instant::now();
        the_gioi(&khung, &tt, &mut mt);
        let t1 = Instant::now();
        let d = buoc(&chuoi, &mut st, &khung, &mut tt, &mut mt, &vc, DT_CHUAN);
        let t2 = Instant::now();
        if b >= lam_nong {
            t_fk += (t1 - t0).as_secs_f64();
            t_buoc += (t2 - t1).as_secs_f64();
            dem.cong(&d);
        }
    }
    assert!(st.iter().all(|s| s.hien.iter().all(|p: &DVec3| p.is_finite())));
    println!("r_chan {r_chan}: băm bit đuôi cuối {:016x}", bam_dvec3(st.iter().flat_map(|s| s.hien.iter().copied())));
    (t_buoc * 1e3 / so as f64, t_fk * 1e3 / so as f64, dem)
}

#[test]
#[ignore = "đo tốc độ: chạy bản release"]
fn toc_do_40_chuoi_8_khop_12_collider() {
    // cũ: một lượt → mới: min 5 lượt (người dùng quyết 2026-12-12); ngưỡng giữ nguyên.
    let luot: Vec<(f64, f64, DemBuoc)> = (0..5).map(|_| do_canh(0.13)).collect();
    let ms = luot.iter().map(|l| l.0).fold(f64::INFINITY, f64::min);
    let (fk, dem) = (luot[0].1, luot[0].2);
    println!("5 lượt buoc (ms/khung): {:.4?}", luot.iter().map(|l| l.0).collect::<Vec<_>>());
    println!("40×8×12 chân tóc ngoài collider: buoc = {ms:.4} ms/khung (FK 321 xương {fk:.4} ms); đếm 3000 khung = {dem:?}");
    let (ms_n, _, dem_n) = do_canh(0.10);
    println!("40×8×12 chân tóc SÂU trong collider (ca nặng): buoc = {ms_n:.4} ms/khung; đếm = {dem_n:?}");
    assert_eq!(dem.khong_huu_han + dem_n.khong_huu_han, 0);
    if !cfg!(debug_assertions) {
        assert!(ms < 0.2, "{ms} ms/khung");
    }
}