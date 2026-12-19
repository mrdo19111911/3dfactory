//! Test ngẫu nhiên (seed cố định) cho góc nhị diện có dấu: gradient so sai phân hữu hạn f64, hội tụ 600 ca,
//! Σ∇ = 0 và bảo toàn động lượng (thẳng + góc) với w khác nhau.

use xuong_pbd::kieu::{RangBuocUon, Vec3};
use xuong_pbd::uon::{boc_goc, giai_uon, goc_nhi_dien, grad_goc};

const DT: f32 = 1.0 / 240.0;
const P: [u32; 4] = [0, 1, 2, 3];

/// xorshift64* — xác định, không crate ngoài.
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn khoang(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn huong(&mut self) -> [f64; 3] {
        loop {
            let v = [self.khoang(-1.0, 1.0), self.khoang(-1.0, 1.0), self.khoang(-1.0, 1.0)];
            let l = dot(v, v).sqrt();
            if l > 0.1 && l <= 1.0 {
                return v.map(|t| t / l);
            }
        }
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn tru(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cong(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}

/// φ (f64) viết lại độc lập từ định nghĩa trong `kieu.rs`.
fn goc64(x: &[[f64; 3]; 4]) -> f64 {
    let e = tru(x[1], x[0]);
    let (n1, n2) = (cross(e, tru(x[2], x[0])), cross(tru(x[3], x[0]), e));
    (dot(cross(n2, n1), e) / dot(e, e).sqrt()).atan2(dot(n1, n2))
}

/// Bộ 4 đỉnh: cạnh chung dài `l`, tam giác lệch ngẫu nhiên, góc gập `phi`, xoay + dời ngẫu nhiên.
fn bo_bon(r: &mut Rng, l: f64, phi: f64) -> [[f64; 3]; 4] {
    let u = r.huong();
    let mut p1 = cross(u, r.huong());
    let lp = dot(p1, p1).sqrt();
    p1 = p1.map(|t| t / lp);
    let p2 = cross(u, p1);
    let goc = r.huong().map(|t| t * 0.3);
    let a = goc;
    let b = cong(a, u, l);
    let c = cong(cong(a, u, l * r.khoang(-0.3, 1.3)), p1, l * r.khoang(0.3, 1.2));
    // Phẳng: d ở phía −p1; gập φ quanh u.
    let hd = l * r.khoang(0.3, 1.2);
    let dir = cong(p1.map(|t| -t * phi.cos()), p2, -phi.sin());
    let d = cong(cong(a, u, l * r.khoang(-0.3, 1.3)), dir, hd);
    [a, b, c, d]
}

fn f32v(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
}

#[test]
fn gradient_khop_sai_phan_huu_han() {
    // (c) 200 ca: 150 góc bất kỳ trong (−170°, 170°), 50 ca gần phẳng (|φ| < 0.6°).
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut sai_max = 0.0f64;
    for ca in 0..200 {
        let phi = if ca < 150 { r.khoang(-170.0, 170.0) } else { r.khoang(-0.6, 0.6) }.to_radians();
        let x64 = bo_bon(&mut r, 0.01, phi);
        // Lấy đúng toạ độ f32 để so cùng hình học.
        let x: Vec<Vec3> = x64.iter().map(|&p| f32v(p)).collect();
        let xd: [[f64; 3]; 4] = std::array::from_fn(|i| [x[i].x as f64, x[i].y as f64, x[i].z as f64]);
        let g = grad_goc(&x, P).expect("không suy biến");
        let h = 1e-7;
        let (mut tu, mut mau) = (0.0f64, 0.0f64);
        for i in 0..4 {
            for k in 0..3 {
                let (mut xp, mut xm) = (xd, xd);
                xp[i][k] += h;
                xm[i][k] -= h;
                let fd = (goc64(&xp) - goc64(&xm)) / (2.0 * h);
                let gk = g[i].to_array()[k] as f64;
                tu = tu.max((gk - fd).abs());
                mau = mau.max(fd.abs());
            }
        }
        sai_max = sai_max.max(tu / mau);
        // Góc f32 khớp f64.
        assert!((goc_nhi_dien(&x, P) as f64 - goc64(&xd)).abs() < 1e-4);
    }
    println!("gradient vs sai phan f64: sai tuong doi max = {sai_max:.2e}");
    assert!(sai_max < 1e-3);
}

#[test]
fn hoi_tu_600_ca() {
    // (d) cạnh 2 mm, 1 cm, 10 cm × 200 ca; w ∈ [0.1, 10]; góc đầu/nghỉ ∈ (−150°, 150°); mem = 0, 50 vòng.
    let mut r = Rng(0x1234_5678_9ABC_DEF1);
    for l in [0.002, 0.01, 0.1] {
        let mut lech_max = 0.0f32;
        for _ in 0..200 {
            let phi = r.khoang(-150.0, 150.0).to_radians();
            let goc0 = r.khoang(-150.0, 150.0).to_radians() as f32;
            let mut x: Vec<Vec3> = bo_bon(&mut r, l, phi).iter().map(|&p| f32v(p)).collect();
            let w: Vec<f32> = (0..4).map(|_| r.khoang(0.1, 10.0) as f32).collect();
            let u = RangBuocUon { p: P, goc0, mem: 0.0 };
            let mut lam = 0.0;
            for _ in 0..50 {
                giai_uon(&mut x, &w, &u, &mut lam, DT);
            }
            assert!(x.iter().all(|p| p.is_finite()) && lam.is_finite());
            let lech = boc_goc(goc_nhi_dien(&x, P) - goc0).abs().to_degrees();
            lech_max = lech_max.max(lech);
        }
        println!("canh {l} m: 200/200 ca, lech max = {lech_max:.2e} do");
        assert!(lech_max < 1.0);
    }
}

#[test]
fn tong_gradient_0_va_dong_luong() {
    // (e) Σ∇φ = 0, Σ x×∇φ = 0; một lần giải với w khác nhau: Σ m·Δx = 0 và Σ m·(x×Δx) ≈ 0.
    let mut r = Rng(0xDEAD_BEEF_CAFE_F00D);
    let (mut sai_g, mut sai_p) = (0.0f64, 0.0f64);
    for ca in 0..200 {
        let phi = r.khoang(-170.0, 170.0).to_radians();
        // Dời về gần gốc (a ≈ 0): chỉ đo toán, không đo làm tròn f32 khi cộng Δx vào |x| ~ 0.3 m
        // (ở đó Σ m·Δx tương đối ~4e-4 — đúng cỡ ulp(x)/|Δx|, xem biên bản VAI-1.4).
        let x64 = bo_bon(&mut r, 0.01, phi);
        let mut x: Vec<Vec3> = x64.iter().map(|&p| f32v(tru(p, x64[0]))).collect();
        let g = grad_goc(&x, P).unwrap();
        let tong = g.iter().fold(Vec3::ZERO, |s, v| s + *v);
        let quay = (0..4).fold(Vec3::ZERO, |s, i| s + (x[i] - x[0]).cross(g[i]));
        let co = g.iter().map(|v| v.length()).fold(0.0, f32::max) as f64;
        sai_g = sai_g.max(tong.length() as f64 / co).max(quay.length() as f64 / (co * 0.01));
        let w: Vec<f32> = (0..4).map(|_| r.khoang(0.1, 10.0) as f32).collect();
        let u = RangBuocUon { p: P, goc0: if ca % 2 == 0 { 0.0 } else { 0.7 }, mem: [0.0, 1e-5][ca % 2] };
        let truoc = x.clone();
        let mut lam = 0.0;
        assert!(giai_uon(&mut x, &w, &u, &mut lam, DT));
        let dp = (0..4).fold(Vec3::ZERO, |s, i| s + (x[i] - truoc[i]) / w[i]);
        let thang = (0..4).map(|i| ((x[i] - truoc[i]) / w[i]).length()).sum::<f32>() as f64;
        sai_p = sai_p.max(dp.length() as f64 / thang);
    }
    println!("sum grad / |grad| max = {sai_g:.2e}; |sum m dx| / sum|m dx| max = {sai_p:.2e}");
    assert!(sai_g < 1e-5 && sai_p < 1e-4);
}
