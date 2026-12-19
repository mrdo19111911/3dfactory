//! Kiểm VAI-1.2: tích phân Euler bán ẩn (`du_doan` + `cap_nhat_van_toc`).

use xuong_pbd::kieu::{Vai, Vec3};
use xuong_pbd::tich_phan::{cap_nhat_van_toc, du_doan};

const DT: f32 = 1.0 / 60.0;
const SO_BUOC: usize = 60;

/// Chạy `so_buoc` bước con (không ràng buộc) và trả về vai sau cùng.
fn chay(mut v: Vai, g: Vec3, tat_dan: f32, so_buoc: usize) -> Vai {
    let mut x_cu = vec![Vec3::ZERO; v.so_dinh()];
    for _ in 0..so_buoc {
        du_doan(&mut v, g, tat_dan, DT, &mut x_cu);
        cap_nhat_van_toc(&mut v, &x_cu, DT);
    }
    v
}

fn bits(p: Vec3) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

/// Nghiệm rời rạc của sơ đồ (f64): x_n = x0 + n·dt·v0 + g·dt²·n(n+1)/2.
fn x_roi_rac(x0: f64, v0: f64, g: f64, dt: f64, n: f64) -> f64 {
    x0 + n * dt * v0 + g * dt * dt * n * (n + 1.0) / 2.0
}

#[test]
fn roi_tu_do_khop_nghiem_roi_rac() {
    let x0 = Vec3::new(0.1, 2.0, -0.3);
    let v0 = Vec3::new(0.5, 1.0, 0.0);
    let g = Vec3::new(0.0, -9.81, 0.0);
    let vai = Vai { x: vec![x0], v: vec![v0], w: vec![1.0] };
    let kq = chay(vai, g, 0.0, SO_BUOC);
    let (dt, n) = (DT as f64, SO_BUOC as f64);
    let cot = |p: Vec3, k: usize| [p.x as f64, p.y as f64, p.z as f64][k];
    let mut sai_rr = 0.0f64;
    let mut sai_lt = 0.0f64;
    for k in 0..3 {
        let (a0, b0, gk) = (cot(x0, k), cot(v0, k), cot(g, k));
        let rr = x_roi_rac(a0, b0, gk, dt, n);
        let t = n * dt;
        let lt = a0 + b0 * t + 0.5 * gk * t * t;
        sai_rr = sai_rr.max((cot(kq.x[0], k) - rr).abs());
        sai_lt = sai_lt.max((cot(kq.x[0], k) - lt).abs());
    }
    // Vận tốc rời rạc: v_n = v0 + n·g·dt.
    let v_rr = v0.y as f64 + n * (g.y as f64) * dt;
    let sai_v = (kq.v[0].y as f64 - v_rr).abs();
    println!("roi tu do 60 buoc dt=1/60: sai so voi nghiem roi rac = {sai_rr:.3e} m, voi 1/2gt^2 lien tuc = {sai_lt:.5} m (ly thuyet 1/2*g*dt*t = {:.5}), sai v = {sai_v:.3e} m/s", 0.5 * 9.81 * dt * n * dt);
    assert!(sai_rr < 1e-6, "sai so roi rac {sai_rr}");
    assert!((sai_lt - 0.5 * 9.81 * dt * n * dt).abs() < 1e-5);
    assert!(sai_v < 1e-4);
}

#[test]
fn dinh_co_dinh_khong_doi_tung_bit() {
    let g = Vec3::new(0.0, -9.81, 0.0);
    let xa = Vec3::new(0.123, -4.56, 7.89);
    let vai = Vai {
        x: vec![xa, Vec3::new(0.0, 1.0, 0.0)],
        v: vec![Vec3::ZERO, Vec3::ZERO],
        w: vec![0.0, 2.0],
    };
    let mut v = vai.clone();
    let mut x_cu = vec![Vec3::ZERO; 2];
    for _ in 0..SO_BUOC {
        du_doan(&mut v, g, 0.5, DT, &mut x_cu);
        assert_eq!(bits(v.x[0]), bits(xa));
        cap_nhat_van_toc(&mut v, &x_cu, DT);
        assert_eq!(bits(v.x[0]), bits(xa));
        assert_eq!(bits(v.v[0]), bits(Vec3::ZERO));
    }
    assert!(v.x[1].y < 1.0, "dinh tu do phai roi");
}

#[test]
fn tat_dan_khop_cong_thuc() {
    // g = 0: v_n = v0·(1 − k·dt)^n.
    let v0 = Vec3::new(1.0, 0.0, -2.0);
    let k = 3.0f32;
    let vai = Vai { x: vec![Vec3::ZERO], v: vec![v0], w: vec![1.0] };
    let kq = chay(vai, Vec3::ZERO, k, SO_BUOC);
    let he = (1.0 - k as f64 * DT as f64).powi(SO_BUOC as i32);
    let sai = (kq.v[0].x as f64 - he).abs().max((kq.v[0].z as f64 + 2.0 * he).abs());
    println!("tat dan k=3/s sau 60 buoc: sai v = {sai:.3e}");
    assert!(sai < 1e-4);
    // Tắt dần quá lớn: hệ số kẹp 0 → dừng hẳn, không đảo chiều.
    let vai = Vai { x: vec![Vec3::ZERO], v: vec![v0], w: vec![1.0] };
    let kq = chay(vai, Vec3::ZERO, 1000.0, 1);
    assert_eq!(kq.v[0], Vec3::ZERO);
}

#[test]
fn xac_dinh_tung_bit() {
    let g = Vec3::new(0.0, -9.81, 0.0);
    let tao = || Vai {
        x: (0..10).map(|i| Vec3::new(i as f32 * 0.1, 1.0, 0.0)).collect(),
        v: (0..10).map(|i| Vec3::new(0.0, i as f32 * 0.01, 0.3)).collect(),
        w: (0..10).map(|i| if i % 3 == 0 { 0.0 } else { 1.0 }).collect(),
    };
    let a = chay(tao(), g, 0.1, SO_BUOC);
    let b = chay(tao(), g, 0.1, SO_BUOC);
    for i in 0..10 {
        assert_eq!(bits(a.x[i]), bits(b.x[i]));
        assert_eq!(bits(a.v[i]), bits(b.v[i]));
        assert!(a.x[i].is_finite() && a.v[i].is_finite());
    }
}
