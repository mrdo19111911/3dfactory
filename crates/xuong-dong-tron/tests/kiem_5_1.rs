//! Kiểm độc lập DONG-5.1 (agent kiểm): dữ liệu riêng, slerp giải tích tự viết, ca biên. In số đo bằng eprintln.

use glam::{DQuat, DVec3, Vec3};
use xuong_dong_tron::kieu::*;
use xuong_kieu::khung::{LopXuong, Xuong};

/// splitmix64 → f64 trong [0, 1).
struct Sm(u64);
impl Sm {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn truc(&mut self) -> DVec3 {
        loop {
            let v = DVec3::new(self.f() * 2.0 - 1.0, self.f() * 2.0 - 1.0, self.f() * 2.0 - 1.0);
            if v.length() > 0.1 && v.length() <= 1.0 {
                return v.normalize();
            }
        }
    }
    fn q(&mut self) -> DQuat {
        DQuat::from_axis_angle(self.truc(), (self.f() * 2.0 - 1.0) * std::f64::consts::PI)
    }
}

fn bo_khung(n: usize) -> BoKhung {
    let x = |i: usize| Xuong {
        ten: format!("k{i}"),
        cha: if i < 2 { None } else { Some(i / 2) },
        nghi: glam::Mat4::IDENTITY,
        dai: 0.2,
        lop: LopXuong::Chinh,
    };
    BoKhung::moi((0..n).map(x).collect(), vec![]).unwrap()
}

/// 7 xương, F khung: xương 0 xoay 179.9°/khung quanh trục cố định; xương 1 xoay 180.1°/khung (đường ngắn đảo chiều);
/// các xương khác xoay ngẫu nhiên lớn. Khung lẻ đổi dấu q (xen kẽ trái dấu). Một nút gạt.
fn clip(f: usize, lap: bool, hat: u64) -> ChuyenDong {
    let k = bo_khung(7);
    let mut cd = ChuyenDong::nghi(&k, f, 30.0, "kiem51");
    cd.lap = lap;
    cd.meta.insert("chan_trai".into(), "[0.1,0.6]".into());
    let mut r = Sm(hat);
    let truc = DVec3::new(0.3, -0.5, 0.8).normalize();
    for fi in 0..f {
        for b in 0..cd.so_xuong {
            let q = match b {
                0 => DQuat::from_axis_angle(truc, (179.9f64 * fi as f64).to_radians()),
                1 => DQuat::from_axis_angle(truc, (180.1f64 * fi as f64).to_radians()),
                _ => r.q(),
            };
            let q = if fi % 2 == 1 { -q } else { q };
            let o = cd.o(fi, b);
            cd.xoay[o] = q.normalize().as_quat();
            cd.tinh_tien[o] = Vec3::new(r.f() as f32, r.f() as f32, r.f() as f32) - 0.5;
        }
    }
    cd.hinh.push(("mieng".into(), (0..f).map(|_| r.f() as f32).collect()));
    cd
}

/// Slerp giải tích: q = a · exp(t · log(a⁻¹ · s·b)), s = dấu(a·b).
fn slerp_gt(a: DQuat, b: DQuat, t: f64) -> DQuat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    let d = (a.inverse() * b).normalize();
    let (truc, goc) = d.to_axis_angle();
    (a * DQuat::from_axis_angle(truc, goc * t)).normalize()
}

/// Góc xoay giữa hai hướng (q ≡ −q), công thức ổn định 4·atan2(|a−s·b|, |a+s·b|) (acos gần 1 sai ~1e-4 ở f32).
fn goc(a: DQuat, b: DQuat) -> f64 {
    let (a, b) = (a.normalize(), b.normalize());
    let b = if a.dot(b) < 0.0 { -b } else { b };
    4.0 * (a - b).length().atan2((a + b).length())
}

fn lech_q(a: &ChuyenDong, b: &ChuyenDong) -> f64 {
    a.xoay.iter().zip(&b.xoay).map(|(x, y)| goc(x.as_dquat(), y.as_dquat())).fold(0.0, f64::max)
}

#[test]
fn khung_nguyen_bit_va_giua_khung_so_giai_tich() {
    for lap in [true, false] {
        let cd = clip(40, lap, 0xC0FFEE);
        for fi in 0..cd.so_khung {
            let m = lay_mau(&cd, fi as f64 / 30.0);
            for b in 0..cd.so_xuong {
                let o = cd.o(fi, b);
                assert_eq!(m.cuc_bo[b].r.to_array().map(f32::to_bits), cd.xoay[o].to_array().map(f32::to_bits));
                assert_eq!(m.cuc_bo[b].t.to_array().map(f32::to_bits), cd.tinh_tien[o].to_array().map(f32::to_bits));
            }
            assert_eq!(m.hinh[0].to_bits(), cd.hinh[0].1[fi].to_bits());
        }
        let (mut l64, mut l32, mut lt) = (0.0f64, 0.0f64, 0.0f32);
        let nmax = if lap { 40 } else { 39 };
        for fi in 0..nmax {
            let j = (fi + 1) % 40;
            for t in [0.13, 0.5, 0.77, 0.999] {
                let m = lay_mau(&cd, (fi as f64 + t) / 30.0);
                for b in 0..cd.so_xuong {
                    let a = cd.xoay[cd.o(fi, b)].as_dquat().normalize();
                    let c = cd.xoay[cd.o(j, b)].as_dquat().normalize();
                    let gt = slerp_gt(a, c, t);
                    l64 = l64.max(goc(slerp_ban_cau(a, c, t), gt));
                    l32 = l32.max(goc(m.cuc_bo[b].r.as_dquat(), gt));
                    let tt = cd.tinh_tien[cd.o(fi, b)].lerp(cd.tinh_tien[cd.o(j, b)], t as f32);
                    lt = lt.max((m.cuc_bo[b].t - tt).length());
                    // bán cầu ngắn: mẫu cách a không quá t·góc(a,c) (góc ≤ π)
                    assert!(goc(m.cuc_bo[b].r.as_dquat(), a) <= t * goc(a, c) + 1e-5);
                }
            }
        }
        eprintln!("lap={lap}: góc lệch so giải tích f64 {l64:e} rad, f32 {l32:e} rad, tịnh tiến {lt:e} m");
        assert!(l64 <= 1e-12 && l32 <= 1e-6 && lt <= 1e-6);
    }
}

#[test]
fn chuan_q_f64_va_f32() {
    let mut r = Sm(42);
    let mut l = 0.0f64;
    for i in 0..20000 {
        let a = r.q();
        let b = match i % 4 {
            0 => r.q(),
            1 => -(a * DQuat::from_axis_angle(r.truc(), 1e-9 * r.f())), // gần trùng, trái dấu
            2 => a * DQuat::from_axis_angle(r.truc(), std::f64::consts::PI - 1e-7 * r.f()), // gần 180°
            _ => a * DQuat::from_axis_angle(r.truc(), std::f64::consts::PI), // đúng 180° (a·b = 0)
        };
        let t = r.f();
        for q in [slerp_ban_cau(a, b, t), nlerp_ban_cau(a, b, t)] {
            assert!(q.is_finite());
            l = l.max((q.length() - 1.0).abs());
        }
    }
    let cd = clip(40, true, 7);
    let mut lf = 0.0f32;
    for k in 0..3001 {
        for tr in &lay_mau(&cd, k as f64 * 0.000_457).cuc_bo {
            lf = lf.max((tr.r.length() - 1.0).abs());
        }
    }
    let (a, b) = (r.q().as_quat(), r.q().as_quat());
    let f32b = xuong_dong_tron::noi_suy::slerp_ban_cau_f32(a, b, 0.3).to_array().map(f32::to_bits);
    assert_eq!(f32b, xuong_kieu::toan::slerp_ngan(a, b, 0.3).to_array().map(f32::to_bits));
    eprintln!("|q|-1: f64 {l:e}, f32 {lf:e}");
    assert!(l <= 1e-9 && lf <= 1e-6);
}

#[test]
fn khu_hoi_30_60_30_bit() {
    for (lap, f) in [(true, 40), (false, 40), (true, 7), (false, 2)] {
        let cd = clip(f, lap, 99 + f as u64);
        let c60 = doi_fps(&cd, 60.0);
        assert!((thoi_luong(&c60) - thoi_luong(&cd)).abs() < 1e-12);
        let ve = doi_fps(&c60, 30.0);
        eprintln!("30→60→30 lap={lap} F={f}: F60={} lệch {:e}", c60.so_khung, lech_q(&cd, &ve));
        assert_eq!(ve, cd);
    }
}

#[test]
fn fps_le_ghi_nhan() {
    for lap in [true, false] {
        let mut cd = clip(48, lap, 5);
        cd.fps = 24.0;
        let c30 = doi_fps(&cd, 30.0);
        let ve = doi_fps(&c30, 24.0);
        assert_eq!((ve.so_khung, &ve.ten, &ve.meta, ve.lap), (cd.so_khung, &cd.ten, &cd.meta, cd.lap));
        eprintln!(
            "24→30→24 lap={lap}: F {}→{}→{}, thời lượng {}→{}, lệch góc tối đa {:.4} rad",
            cd.so_khung, c30.so_khung, ve.so_khung, thoi_luong(&cd), thoi_luong(&c30), lech_q(&cd, &ve)
        );
        let c = clip(31, lap, 6);
        let c25 = doi_fps(&c, 25.0);
        eprintln!("30→25 lap={lap}: F 31→{}, thời lượng {:.6}→{:.6}", c25.so_khung, thoi_luong(&c), thoi_luong(&c25));
        assert!(c25.xoay.iter().all(|q| (q.length() - 1.0).abs() < 1e-6));
        assert_eq!(c25.hinh[0].1.len(), c25.so_khung);
        // khung đầu giữ y nguyên
        assert_eq!(&c25.xoay[..c.so_xuong], &c.xoay[..c.so_xuong]);
        if !lap {
            let (n, m) = (c25.so_khung - 1, c.so_khung - 1);
            assert_eq!(c25.xoay[c25.o(n, 3)], c.xoay[c.o(m, 3)], "không lặp: giữ khung cuối");
        }
    }
}

#[test]
fn moi_noi_clip_lap_lien_tuc_va_thoi_luong() {
    let cd = clip(40, true, 11);
    assert!((thoi_luong(&cd) - 40.0 / 30.0).abs() < 1e-12);
    let mut kh = cd.clone();
    kh.lap = false;
    assert!((thoi_luong(&kh) - 39.0 / 30.0).abs() < 1e-12);
    let m0 = lay_mau(&cd, 0.0);
    for eps in [1e-3, 1e-5, 1e-7] {
        let m = lay_mau(&cd, 40.0 / 30.0 - eps);
        let l = (2..7).map(|b| goc(m.cuc_bo[b].r.as_dquat(), m0.cuc_bo[b].r.as_dquat())).fold(0.0, f64::max);
        // giới hạn: ε·fps·góc khung cuối→0 ≤ ε·30·π
        eprintln!("mối nối ε={eps:e}: góc {l:e} rad");
        assert!(l <= eps * 30.0 * std::f64::consts::PI + 1e-6);
    }
    assert_eq!(lay_mau(&cd, 40.0 / 30.0), m0);
    assert_eq!(lay_mau(&cd, 3.0 * 40.0 / 30.0), m0);
    assert_eq!(lay_mau(&cd, -40.0 / 30.0), m0);
    // không lặp: vượt cuối = khung cuối, không quay về 0
    assert_eq!(lay_mau(&kh, 39.5 / 30.0), lay_mau(&kh, 39.0 / 30.0));
}

#[test]
fn ca_bien_khong_panic() {
    for lap in [true, false] {
        for f in [0usize, 1, 2] {
            let mut cd = clip(f, lap, 3);
            for g in [-5.0, -0.0, 0.0, 1e-300, 0.5, 1e9, 1e300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let m = lay_mau(&cd, g);
                assert_eq!((m.cuc_bo.len(), m.hinh.len()), (7, 1));
                let ok = m.cuc_bo.iter().all(|t| t.r.is_finite() && t.t.is_finite());
                if !ok {
                    eprintln!("CẢNH BÁO: lap={lap} F={f} giây={g:e} → kết quả không hữu hạn");
                }
                assert!(ok, "lap={lap} F={f} giay={g}");
            }
            for fps in [0.0, -1.0, f64::NAN, 1e-6, 1.0, 120.0] {
                let c = doi_fps(&cd, fps);
                assert_eq!(c.xoay.len(), c.so_khung * c.so_xuong);
            }
            cd.fps = 0.0;
            let _ = lay_mau(&cd, 0.3);
            assert_eq!(thoi_luong(&cd), 0.0);
        }
    }
}
