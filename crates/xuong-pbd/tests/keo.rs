//! Kiểm VAI-1.3: ràng buộc khoảng cách XPBD (`giai_keo`).

use xuong_pbd::keo::giai_keo;
use xuong_pbd::kieu::{RangBuocKeo, Vec3};

const DT: f32 = 1.0 / 240.0;

fn bits(p: Vec3) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

fn f64v(p: Vec3) -> [f64; 3] {
    [p.x as f64, p.y as f64, p.z as f64]
}

fn kc64(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn lech(p: Vec3, q: [f64; 3]) -> f64 {
    kc64(f64v(p), q)
}

#[test]
fn cung_ve_l0_trong_mot_vong() {
    let mut x = vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.5, 0.2, -0.1)];
    let w = [1.0f32, 3.0];
    let k = RangBuocKeo { a: 0, b: 1, l0: 1.0, mem: 0.0 };
    let mut lam = 0.0f32;
    giai_keo(&mut x, &w, &k, &mut lam, DT);
    let sai = ((x[0] - x[1]).length() as f64 - 1.0).abs();
    println!("mem=0, 1 vong: |l - l0| = {sai:.3e}");
    assert!(sai < 1e-6);
    // Nén cũng về l0.
    let mut x = vec![Vec3::ZERO, Vec3::new(0.0, 0.3, 0.0)];
    let mut lam = 0.0f32;
    giai_keo(&mut x, &w, &k, &mut lam, DT);
    assert!(((x[0] - x[1]).length() - 1.0).abs() < 1e-6);
}

#[test]
fn mem_khop_nghiem_dong_xpbd() {
    let (xa0, xb0) = (Vec3::new(0.1, 0.0, 0.2), Vec3::new(1.4, 0.5, -0.3));
    let (wa, wb) = (2.0f64, 0.5f64);
    let mem = 1e-5f32;
    let k = RangBuocKeo { a: 0, b: 1, l0: 1.0, mem };
    // Nghiệm đóng (f64): λ1 = −C0/(W + α̃); xa = xa0 + wa·λ1·n̂; xb = xb0 − wb·λ1·n̂.
    // Ràng buộc tuyến tính theo λ dọc n̂ → vòng 2 trở đi Δλ = 0, C = C0·α̃/(W + α̃).
    let alpha = mem as f64 / (DT as f64 * DT as f64);
    let (a, b) = (f64v(xa0), f64v(xb0));
    let l = kc64(a, b);
    let n = [(a[0] - b[0]) / l, (a[1] - b[1]) / l, (a[2] - b[2]) / l];
    let lam1 = -(l - 1.0) / (wa + wb + alpha);
    let xa: [f64; 3] = std::array::from_fn(|i| a[i] + wa * lam1 * n[i]);
    let xb: [f64; 3] = std::array::from_fn(|i| b[i] - wb * lam1 * n[i]);
    let c_dong = (l - 1.0) * alpha / (wa + wb + alpha);
    let mut x = vec![xa0, xb0];
    let mut lam = 0.0f32;
    let mut sai = 0.0f64;
    for _ in 0..5 {
        giai_keo(&mut x, &[wa as f32, wb as f32], &k, &mut lam, DT);
        sai = sai.max(lech(x[0], xa)).max(lech(x[1], xb)).max((lam as f64 - lam1).abs());
    }
    let sai_c = ((x[0] - x[1]).length() as f64 - 1.0 - c_dong).abs();
    println!("mem=1e-5, dt=1/240 (alpha~={alpha:.4}): C0={:.4}, C_dong={c_dong:.6}, sai x/lambda = {sai:.3e}, sai C = {sai_c:.3e}", l - 1.0);
    assert!(sai < 1e-6 && sai_c < 1e-6);
}

#[test]
fn dau_co_dinh_khong_doi_bit() {
    let xa0 = Vec3::new(0.3, -0.7, 0.11);
    let mut x = vec![xa0, Vec3::new(1.2, 0.4, 0.5)];
    let k = RangBuocKeo { a: 0, b: 1, l0: 0.5, mem: 0.0 };
    let mut lam = 0.0f32;
    giai_keo(&mut x, &[0.0, 1.0], &k, &mut lam, DT);
    assert_eq!(bits(x[0]), bits(xa0));
    assert!(((x[0] - x[1]).length() - 0.5).abs() < 1e-6);
    // Đảo vai: đầu b cố định.
    let xb0 = x[1];
    let mut x = vec![Vec3::ZERO, xb0];
    let mut lam = 0.0f32;
    let k = RangBuocKeo { mem: 1e-4, ..k };
    giai_keo(&mut x, &[5.0, 0.0], &k, &mut lam, DT);
    assert_eq!(bits(x[1]), bits(xb0));
}

#[test]
fn suy_bien_khong_nan() {
    let p = Vec3::new(0.2, 0.2, 0.2);
    // Hai điểm trùng nhau.
    let mut x = vec![p, p];
    let mut lam = 0.0f32;
    let k = RangBuocKeo { a: 0, b: 1, l0: 0.1, mem: 0.0 };
    assert!(!giai_keo(&mut x, &[1.0, 1.0], &k, &mut lam, DT), "trùng điểm = suy biến");
    assert_eq!((bits(x[0]), bits(x[1])), (bits(p), bits(p)));
    assert!(lam.is_finite());
    // wa + wb = 0, mem = 0 và mem > 0.
    for mem in [0.0f32, 1e-3] {
        let q = Vec3::new(1.0, 0.0, 0.0);
        let mut x = vec![p, q];
        let mut lam = 0.0f32;
        let k = RangBuocKeo { a: 0, b: 1, l0: 0.1, mem };
        // Hai đầu cố định: không phải suy biến hình học → true khi mem = 0 (mau = 0); mem > 0 giải λ.
        assert!(giai_keo(&mut x, &[0.0, 0.0], &k, &mut lam, DT));
        assert_eq!((bits(x[0]), bits(x[1])), (bits(p), bits(q)));
        assert!(lam.is_finite());
    }
    // Chỉ số ngoài mảng → false, không panic.
    let mut x = vec![p];
    let mut lam = 0.0f32;
    assert!(!giai_keo(&mut x, &[1.0], &RangBuocKeo { a: 0, b: 5, l0: 0.1, mem: 0.0 }, &mut lam, DT));
}
