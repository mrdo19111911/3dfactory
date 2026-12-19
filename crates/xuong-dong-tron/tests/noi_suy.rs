//! Test DONG-5.1: nội suy, lấy mẫu, đổi fps của ChuyenDong (tự dựng clip, không dùng `gia.rs`).

use glam::{DQuat, DVec3, Quat, Vec3};
use xuong_dong_tron::kieu::*;
use xuong_kieu::khung::{LopXuong, Xuong};

/// Bộ sinh số giả ngẫu nhiên xorshift64 → [−1, 1).
struct Xs(u64);
impl Xs {
    fn so(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) as f32
    }
    fn q(&mut self) -> Quat {
        Quat::from_xyzw(self.so(), self.so(), self.so(), self.so()).normalize()
    }
}

fn khung(n: usize) -> BoKhung {
    let x = |i: usize| Xuong {
        ten: format!("x{i}"),
        cha: if i == 0 { None } else { Some(i - 1) },
        nghi: glam::Mat4::IDENTITY,
        dai: 0.1,
        lop: LopXuong::Chinh,
    };
    BoKhung::moi((0..n).map(x).collect(), vec![]).unwrap()
}

/// Clip ngẫu nhiên: xương 0 là con lắc mượt quanh trục X, các xương khác xoay ngẫu nhiên; có 2 nút gạt.
fn clip(so_khung: usize, lap: bool, hat: u64) -> ChuyenDong {
    let k = khung(4);
    let mut cd = ChuyenDong::nghi(&k, so_khung, 30.0, "thu");
    cd.lap = lap;
    cd.meta.insert("nguon".into(), "\"thu\"".into());
    let mut r = Xs(hat);
    for f in 0..so_khung {
        for b in 0..cd.so_xuong {
            let o = cd.o(f, b);
            cd.xoay[o] = if b == 0 { Quat::from_rotation_x(0.8 * (f as f32 * 0.4).sin()) } else { r.q() };
            cd.tinh_tien[o] = Vec3::new(r.so(), r.so(), r.so()) * 0.1;
        }
    }
    cd.hinh.push(("cuoi".into(), (0..so_khung).map(|_| r.so()).collect()));
    cd.hinh.push(("nhay".into(), (0..so_khung).map(|_| r.so()).collect()));
    cd
}

fn bit_q(q: Quat) -> [u32; 4] {
    q.to_array().map(f32::to_bits)
}

#[test]
fn khung_nguyen_bang_tung_bit() {
    for lap in [true, false] {
        let cd = clip(30, lap, 7);
        for f in 0..cd.so_khung {
            let m = lay_mau(&cd, f as f64 / cd.fps as f64);
            for b in 0..cd.so_xuong {
                let o = cd.o(f, b);
                assert_eq!(bit_q(m.cuc_bo[b].r), bit_q(cd.xoay[o]), "lap={lap} f={f} b={b}");
                assert_eq!(m.cuc_bo[b].t.to_array().map(f32::to_bits), cd.tinh_tien[o].to_array().map(f32::to_bits));
            }
            for (h, (_, v)) in m.hinh.iter().zip(&cd.hinh) {
                assert_eq!(h.to_bits(), v[f].to_bits());
            }
        }
    }
}

#[test]
fn chuan_quaternion() {
    let mut r = Xs(99);
    let mut lech_d: f64 = 0.0;
    for _ in 0..2000 {
        let (a, b) = (r.q().as_dquat().normalize(), r.q().as_dquat().normalize());
        let t = (r.so() as f64 + 1.0) / 2.0;
        lech_d = lech_d.max((slerp_ban_cau(a, b, t).length() - 1.0).abs());
        lech_d = lech_d.max((nlerp_ban_cau(a, b, t).length() - 1.0).abs());
    }
    let cd = clip(30, true, 3);
    let mut lech_f: f32 = 0.0;
    for k in 0..997 {
        let m = lay_mau(&cd, k as f64 * 0.00731);
        for tr in &m.cuc_bo {
            lech_f = lech_f.max((tr.r.length() - 1.0).abs());
        }
    }
    eprintln!("|q|−1: f64 tối đa {lech_d:e}, f32 sau ép tối đa {lech_f:e}");
    assert!(lech_d <= 1e-9 && lech_f <= 1e-6);
}

fn lech_toi_da(a: &ChuyenDong, b: &ChuyenDong) -> f32 {
    let q = a.xoay.iter().zip(&b.xoay).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max);
    let t = a.tinh_tien.iter().zip(&b.tinh_tien).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max);
    q.max(t)
}

#[test]
fn khu_hoi_30_60_30() {
    for (lap, f60) in [(true, 60), (false, 59)] {
        let cd = clip(30, lap, 11);
        let c60 = doi_fps(&cd, 60.0);
        assert_eq!((c60.so_khung, c60.fps, c60.lap), (f60, 60.0, lap));
        assert!((thoi_luong(&c60) - thoi_luong(&cd)).abs() < 1e-12);
        let ve = doi_fps(&c60, 30.0);
        eprintln!("khứ hồi lap={lap}: lệch tối đa {:e}", lech_toi_da(&cd, &ve));
        assert_eq!(ve, cd, "khứ hồi phải bằng từng bit (lap={lap})");
    }
}

#[test]
fn giu_ten_meta_lap_hinh() {
    let cd = clip(10, false, 5);
    let c = doi_fps(&cd, 24.0);
    assert_eq!((&c.ten, &c.meta, c.lap, c.so_xuong), (&cd.ten, &cd.meta, cd.lap, cd.so_xuong));
    assert_eq!(c.hinh.iter().map(|h| &h.0).collect::<Vec<_>>(), vec!["cuoi", "nhay"]);
    assert!(c.hinh.iter().all(|h| h.1.len() == c.so_khung));
    assert_eq!(c.xoay.len(), c.so_khung * c.so_xuong);
    assert_eq!(doi_fps(&cd, 0.0), cd);
}

#[test]
fn slerp_q_va_tru_q_di_duong_ngan() {
    let a = DQuat::from_rotation_x(10f64.to_radians());
    let b = -DQuat::from_rotation_x(30f64.to_radians());
    for q in [slerp_ban_cau(a, b, 0.5), nlerp_ban_cau(a, b, 0.5)] {
        let goc = 2.0 * q.dot(DQuat::from_rotation_x(20f64.to_radians())).abs().min(1.0).acos();
        assert!(goc < 1e-7, "góc lệch {goc}");
    }
    // q và −q: cùng một hướng, mọi t phải ra đúng hướng đó.
    let q = DQuat::from_axis_angle(DVec3::new(1.0, 2.0, 3.0).normalize(), 2.5);
    let m = slerp_ban_cau(q, -q, 0.37);
    assert!((m.dot(q).abs() - 1.0).abs() < 1e-12);
    let f = xuong_dong_tron::noi_suy::slerp_ban_cau_f32(q.as_quat(), -q.as_quat(), 0.37);
    assert!((f.dot(q.as_quat()).abs() - 1.0).abs() < 1e-6);
}

#[test]
fn dau_mut_t0_t1() {
    let mut r = Xs(1234);
    for _ in 0..100 {
        let (a, b) = (r.q().as_dquat().normalize(), r.q().as_dquat().normalize());
        assert_eq!(slerp_ban_cau(a, b, 0.0), a);
        let b1 = slerp_ban_cau(a, b, 1.0);
        assert!(b1 == b || b1 == -b);
        assert!((nlerp_ban_cau(a, b, 1.0).dot(b).abs() - 1.0).abs() < 1e-12);
    }
}

#[test]
fn quan_vong_va_kep() {
    let cd = clip(30, true, 21);
    let t = thoi_luong(&cd);
    assert!((t - 1.0).abs() < 1e-12);
    assert_eq!(lay_mau(&cd, t), lay_mau(&cd, 0.0));
    assert_eq!(lay_mau(&cd, -1.0 / 30.0), lay_mau(&cd, 29.0 / 30.0));
    // Nửa khung giữa khung cuối và khung 0 = slerp hai khung đó (mối nối liền mạch).
    let m = lay_mau(&cd, 29.5 / 30.0);
    let mong = slerp_ban_cau(cd.xoay[cd.o(29, 1)].as_dquat(), cd.xoay[cd.o(0, 1)].as_dquat(), 0.5).as_quat();
    assert!((m.cuc_bo[1].r - mong).length() < 1e-6);
    let mut kh = cd.clone();
    kh.lap = false;
    assert!((thoi_luong(&kh) - 29.0 / 30.0).abs() < 1e-12);
    assert_eq!(lay_mau(&kh, 5.0), lay_mau(&kh, 29.0 / 30.0));
    assert_eq!(lay_mau(&kh, -3.0), lay_mau(&kh, 0.0));
}

#[test]
fn clip_mot_khung_va_rong_khong_panic() {
    for lap in [true, false] {
        let cd = clip(1, lap, 2);
        for g in [-1.0, 0.0, 0.01, 0.5, 7.0, f64::NAN] {
            let m = lay_mau(&cd, g);
            assert_eq!(m.cuc_bo[1].r, cd.xoay[1]);
        }
        let c = doi_fps(&cd, 60.0);
        assert_eq!(c.so_khung, if lap { 2 } else { 1 });
        let rong = clip(0, lap, 2);
        assert_eq!(lay_mau(&rong, 0.3).cuc_bo.len(), rong.so_xuong);
        assert_eq!((doi_fps(&rong, 60.0).so_khung, thoi_luong(&rong)), (0, 0.0));
    }
}
