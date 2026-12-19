//! Test DONG-7.2 — gia tốc khớp và gai.

use std::f64::consts::TAU;
use xuong_dong::gia::{con_lac_gia, khung_gia};
use xuong_dong_do::gia::{ra_gai_gia, ra_nghi_gia};
use xuong_dong_do::gia_toc::{do_gia_toc_chi_tiet, gia_toc_mang, thong_ke_gia_toc};
use xuong_dong_do::kieu::*;

#[test]
fn gai_bat_duoc() {
    let k = khung_gia(0, true, &[]);
    // Gai một khung D = 5 cm giữa các khung đứng yên: e = D, ρ = 0 ⇒ gai = D / sàn 1 mm = 50, mọi độ dài clip.
    let ra = ra_gai_gia(&k, 60);
    let t = do_gia_toc_chi_tiet(&k, &ra.cd);
    eprintln!("gai: max = {:.3} m/s2 tai khop {} khung {}, p95 = {:.3e}, gai = {:.1}", t.max, t.khop, t.khung, t.p95, t.gai);
    assert!((t.gai - 50.0).abs() < 1e-6);
    for n in [11, 20, 30, 59, 120] {
        let g = do_gia_toc_chi_tiet(&k, &ra_gai_gia(&k, n).cd).gai;
        eprintln!("ra_gai_gia({n}): gai {g:.1}");
        assert!((g - 50.0).abs() < 1e-6);
    }
    assert!((t.max - 2.0 * 0.05 * 900.0).abs() < 1e-3 * t.max, "max {}", t.max);
    assert_eq!(t.khung, 30);
}

#[test]
fn clip_muot_gai_nho() {
    let k = khung_gia(0, true, &[]);
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let mut cd = con_lac_gia(&k, i, 0.5, 1.0, 30, 30.0);
    cd.lap = true;
    let (max, gai) = do_gia_toc(&k, &cd);
    eprintln!("muot: max = {max:.3} m/s2, gai = {gai:.3}");
    assert!(max > 0.1 && gai <= 1.0, "clip trơn: không có khung đổi chiều đột ngột");
}

/// Con lắc giải tích θ = A·sin(ωt): đầu xương con cách trục L ⇒ |a| = L·√(θ'⁴ + θ''²). 120 fps, 1 Hz, A = 0,5.
#[test]
fn con_lac_giai_tich_lech_duoi_1pt() {
    let k = khung_gia(0, false, &[]);
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let c = k.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let (a, hz, fps, n) = (0.5, 1.0, 120.0, 120usize);
    let cd = con_lac_gia(&k, i, a, hz, n, fps);
    let p = vi_tri_khop(&k, &cd);
    let b = k.so_xuong();
    let l = (p[c] - p[i]).length();
    let g = gia_toc_mang(&p, b, fps, false, V3::ZERO);
    let w = TAU * hz;
    let giai = |f: usize| {
        let t = f as f64 / fps;
        let (d1, d2) = (a * w * (w * t).cos(), -a * w * w * (w * t).sin());
        l * (d1.powi(4) + d2 * d2).sqrt()
    };
    let max_giai = (1..n - 1).map(giai).fold(0.0, f64::max);
    let (mut lech, mut max_do) = (0.0f64, 0.0f64);
    for f in 1..n - 1 {
        let do_ = g.a[(f - g.khung_dau) * b + c];
        lech = lech.max((do_ - giai(f)).abs());
        max_do = max_do.max(do_);
    }
    let lech_max = (max_do - max_giai).abs() / max_giai;
    eprintln!("con lac: L = {l:.4}, max giai tich = {max_giai:.4}, max do = {max_do:.4}, lech max = {:.3e}, lech tung khung / max = {:.3e}", lech_max, lech / max_giai);
    assert!(lech_max <= 0.01);
    assert!(lech / max_giai <= 0.01);
    assert_eq!(do_gia_toc(&k, &cd).0, g.a.iter().copied().fold(0.0, f64::max));
}

#[test]
fn dung_nghi_va_clip_ngan() {
    let k = khung_gia(0, false, &[]);
    for n in [0, 1, 2, 3, 10] {
        let (max, gai) = do_gia_toc(&k, &ra_nghi_gia(&k, n).cd);
        assert_eq!((max, gai), (0.0, 0.0), "{n} khung");
    }
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    for n in [1, 2] {
        for lap in [false, true] {
            let mut cd = con_lac_gia(&k, i, 0.5, 1.0, n, 30.0);
            cd.lap = lap;
            assert_eq!(do_gia_toc(&k, &cd), (0.0, 0.0));
        }
    }
}

#[test]
fn lap_vong_qua_moi_noi() {
    // Clip lặp: khung 0 và F−1 cũng được tính (vòng); không lặp: bỏ hai đầu.
    let p: Vec<V3> = (0..5).map(|f| V3::new(f as f64, 0.0, 0.0)).collect();
    let g = gia_toc_mang(&p, 1, 1.0, false, V3::ZERO);
    assert_eq!((g.khung_dau, g.a.len()), (1, 3));
    assert!(g.a.iter().all(|&x| x == 0.0));
    let g = gia_toc_mang(&p, 1, 1.0, true, V3::new(5.0, 0.0, 0.0));
    assert_eq!(g.a.len(), 5);
    assert!(g.a.iter().all(|&x| x.abs() < 1e-12), "{:?}", g.a);
}

/// Ba điểm chuyển động trơn (tổng sin, chu kỳ 1,5 s, 30 fps), n khung; điểm 2 cách điểm 1 cố định (cặp cứng).
fn ba_diem(n: usize) -> Vec<V3> {
    let mut p = Vec::with_capacity(3 * n);
    for f in 0..n {
        let w = TAU * f as f64 / 45.0;
        let a = V3::new(0.2 * w.sin() + 0.05 * (3.0 * w).cos(), 1.0 + 0.04 * (2.0 * w).sin(), 0.15 * w.cos());
        let b = V3::new(0.5 + 0.1 * (w + 1.0).sin(), 0.8, 0.1 * (2.0 * w).cos());
        p.extend([a, b, b + V3::new(0.3 * w.cos(), 0.0, 0.3 * w.sin())]);
    }
    p
}

fn gai_p(p: &[V3], lap: bool) -> f64 {
    thong_ke_gia_toc(&gia_toc_mang(p, 3, 30.0, lap, V3::ZERO)).gai
}

/// Một khung lệch 1–2 cm bị bắt ở MỌI khung, kể cả 0, 1, F−2, F−1 của clip không lặp; cụm 3 khung, gãy vận tốc
/// không bị tính; NaN → +∞.
#[test]
fn gai_mot_khung_moi_vi_tri_cum_ba_khung_khong_tinh() {
    let n = 60;
    let nen = ba_diem(n);
    let g0 = gai_p(&nen, false);
    let chen = |fs: &[usize], j: usize, d: V3| {
        let mut q = nen.clone();
        fs.iter().for_each(|&f| q[f * 3 + j] += d);
        q
    };
    let mut min_bat = f64::MAX;
    for f in 0..n {
        for j in 0..3 {
            for d in [V3::new(0.0, 0.02, 0.0), V3::new(0.006, 0.0, 0.008)] {
                min_bat = min_bat.min(gai_p(&chen(&[f], j, d), false));
            }
        }
    }
    let ba_ds: Vec<f64> = (0..n - 2).map(|f| gai_p(&chen(&[f, f + 1, f + 2], 0, V3::new(0.0, 0.02, 0.0)), false)).collect();
    eprintln!("cụm 3 khung theo khung đầu: {ba_ds:.1?}");
    // Cụm chạm 4 khung đầu/cuối clip KHÔNG lặp (cửa ngoại suy một phía) có thể bị tính — giới hạn đã biết, chỉ in.
    let ba = ba_ds[4..n - 6].iter().copied().fold(0.0, f64::max);
    // Gãy vận tốc: điểm 0 đổi vận tốc 1 m/s đột ngột ở khung 30.
    let mut gay = nen.clone();
    (31..n).for_each(|f| gay[f * 3].x += (f - 30) as f64 / 30.0);
    let g_gay = gai_p(&gay, false);
    eprintln!("nền {g0:.3}; chèn 1–2 cm một khung, mọi khung: nhỏ nhất {min_bat:.2}; cụm 3 khung 2 cm: lớn nhất {ba:.2}; gãy vận tốc 1 m/s: {g_gay:.2}");
    assert!(g0 <= 2.0 && min_bat > 4.0 && ba <= 4.0 && g_gay <= 4.0);
    let mut q = nen.clone();
    q[0] = V3::NAN;
    assert!(gai_p(&q, false).is_infinite() && gai_p(&q, true).is_infinite());
}

/// Gai chỉ ở XOAY xương lá (đầu xương không đổi) vẫn hiện qua ngọn ảo.
#[test]
fn gai_xoay_xuong_la() {
    let k = khung_gia(0, true, &[]);
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let mut cd = con_lac_gia(&k, i, 0.5, 1.0, 30, 30.0);
    cd.lap = true;
    let g0 = do_gia_toc(&k, &cd).1;
    let la = k.vrm_xuong(TenVrm::LeftToes).unwrap();
    let o = cd.o(15, la);
    cd.xoay[o] = cd.xoay[o] * glam::Quat::from_axis_angle(glam::Vec3::X, 15f32.to_radians());
    let g1 = do_gia_toc(&k, &cd).1;
    eprintln!("xoay mũi chân một khung 15°: gai {g0:.2} → {g1:.2}");
    assert!(g0 <= 4.0 && g1 > 4.0);
}
