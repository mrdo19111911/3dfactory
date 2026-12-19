//! Kiểm VAI-1.5: ghim cứng/mềm (`giai_ghim`).

use xuong_pbd::ghim::giai_ghim;
use xuong_pbd::kieu::{Ghim, Vec3};

const DT: f32 = 1.0 / 240.0;

fn bits(p: Vec3) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

#[test]
fn ghim_cung_lech_bang_khong() {
    let dich = Vec3::new(0.123_456, -1.987_654, 3.141_59);
    for w in [1.0f32, 0.0, 250.0] {
        let mut x = vec![Vec3::new(5.0, 6.0, 7.0), Vec3::new(0.5, 0.5, 0.5)];
        let mut lam = 0.0f32;
        let g = Ghim { dinh: 1, dich, mem: 0.0 };
        giai_ghim(&mut x, &[1.0, w], &g, &mut lam, DT);
        // Lệch đích = 0 tuyệt đối (so từng bit), kể cả đỉnh w = 0 (đích đi theo da thân).
        assert_eq!(bits(x[1]), bits(dich), "w = {w}");
        assert_eq!(bits(x[0]), bits(Vec3::new(5.0, 6.0, 7.0)));
        assert_eq!(lam, 0.0);
    }
}

#[test]
fn ghim_mem_khop_nghiem_xpbd() {
    let dich = Vec3::new(0.0, 1.0, 0.0);
    let x0 = Vec3::new(0.3, 0.6, -0.2);
    let (w, mem) = (2.0f64, 2e-5f32);
    // Nghiệm đóng (f64): λ1 = −C0/(w + α̃); x = x0 + w·λ1·n̂; khoảng cách còn C0·α̃/(w + α̃).
    // C tuyến tính theo λ dọc n̂ → các vòng sau Δλ = 0.
    let alpha = mem as f64 / (DT as f64 * DT as f64);
    let d = [(x0.x - dich.x) as f64, (x0.y - dich.y) as f64, (x0.z - dich.z) as f64];
    let c0 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let lam1 = -c0 / (w + alpha);
    let mong: [f64; 3] = std::array::from_fn(|i| {
        [x0.x as f64, x0.y as f64, x0.z as f64][i] + w * lam1 * d[i] / c0
    });
    let c_dong = c0 * alpha / (w + alpha);
    let mut x = vec![x0];
    let mut lam = 0.0f32;
    let g = Ghim { dinh: 0, dich, mem };
    let mut sai = 0.0f64;
    for _ in 0..5 {
        giai_ghim(&mut x, &[w as f32], &g, &mut lam, DT);
        let p = [x[0].x as f64, x[0].y as f64, x[0].z as f64];
        for i in 0..3 {
            sai = sai.max((p[i] - mong[i]).abs());
        }
        sai = sai.max((lam as f64 - lam1).abs());
    }
    let sai_c = ((x[0] - dich).length() as f64 - c_dong).abs();
    println!("ghim mem mem=2e-5 dt=1/240 (alpha~={alpha:.4}): C0={c0:.4}, C_dong={c_dong:.6}, sai x/lambda = {sai:.3e}, sai C = {sai_c:.3e}");
    assert!(sai < 1e-6 && sai_c < 1e-6);
}

#[test]
fn ghim_mem_dinh_co_dinh_va_suy_bien() {
    let x0 = Vec3::new(0.3, 0.6, -0.2);
    let dich = Vec3::new(0.0, 1.0, 0.0);
    // Đỉnh w = 0, ghim mềm: không dời (khối lượng vô hạn), λ hữu hạn.
    let mut x = vec![x0];
    let mut lam = 0.0f32;
    assert!(giai_ghim(&mut x, &[0.0], &Ghim { dinh: 0, dich, mem: 1e-4 }, &mut lam, DT));
    assert_eq!(bits(x[0]), bits(x0));
    assert!(lam.is_finite());
    // Đã đúng đích: không NaN, không đổi.
    let mut x = vec![dich];
    let mut lam = 0.0f32;
    assert!(giai_ghim(&mut x, &[1.0], &Ghim { dinh: 0, dich, mem: 1e-4 }, &mut lam, DT));
    assert_eq!(bits(x[0]), bits(dich));
    assert!(lam.is_finite());
    // Chỉ số ngoài mảng, đích NaN → false, không đổi.
    assert!(!giai_ghim(&mut x, &[1.0], &Ghim { dinh: 3, dich, mem: 0.0 }, &mut lam, DT));
    let nan = Vec3::new(f32::NAN, 0.0, 0.0);
    assert!(!giai_ghim(&mut x, &[1.0], &Ghim { dinh: 0, dich: nan, mem: 1e-4 }, &mut lam, DT));
    assert_eq!(bits(x[0]), bits(dich));
}
