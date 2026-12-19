//! Cổng (a) G-11 trên hình giả: hai tấm mặt phẳng x = ±0,10 m (hai bên đầu) có "tai" = bướu elip cao 12 mm.
//! Tai B = tai A giãn (1,1; 1,4) theo (y, z) và dời tâm ⇒ E đưa điểm trên tai A sang đúng tai B (≤ 0,5 mm);
//! điểm xa hơn r0 + D và phía trán trùng từng bit; A ≡ B ⇒ E = đồng nhất (≤ 1e-6); tai nhỏ < 300 mm² ⇒ không khớp.
//! `cargo test --offline --profile thu -p xuong-toc --test khop_tai`
use std::time::Instant;
use xuong_toc::khop_tai::dung_khop_tai;
use xuong_toc::kieu::Vec3;
use xuong_toc::tim_tai::tim_tai;

const O: Vec3 = Vec3::new(0.0, 1.645, -0.017);
const BUOC: f32 = 0.0005;
const H: f32 = 0.012;

/// Tai elip: tâm (cy, cz), bán trục (ay, az) trên mặt x = 0,10.
#[derive(Clone, Copy)]
struct Tai {
    c: (f32, f32),
    a: (f32, f32),
}

fn tron(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Tai {
    fn rho(&self, y: f32, z: f32) -> f32 {
        (((y - self.c.0) / self.a.0).powi(2) + ((z - self.c.1) / self.a.1).powi(2)).sqrt()
    }
    fn x(&self, y: f32, z: f32) -> f32 {
        0.10 + H * (1.0 - tron((self.rho(y, z) - 0.7) / 0.3))
    }
}

/// Hai tấm lưới đều (bước 0,5 mm) phủ hộp tai, mỗi bên một tai.
fn dau(t: Tai) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (ny, nz) = (300usize, 220usize);
    let (y0, z0) = (O.y - 0.095, O.z - 0.090);
    let (mut d, mut tam) = (Vec::new(), Vec::new());
    for s in [1.0f32, -1.0] {
        let g = d.len() as u32;
        for i in 0..ny {
            for j in 0..nz {
                let (y, z) = (y0 + i as f32 * BUOC, z0 + j as f32 * BUOC);
                d.push(Vec3::new(s * t.x(y, z), y, z));
            }
        }
        let id = |i: usize, j: usize| g + (i * nz + j) as u32;
        for i in 0..ny - 1 {
            for j in 0..nz - 1 {
                tam.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
                tam.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
            }
        }
    }
    (d, tam)
}

const TAI_A: Tai = Tai { c: (1.625, -0.047), a: (0.025, 0.015) };
const TAI_B: Tai = Tai { c: (1.622, -0.051), a: (0.0275, 0.021) };

#[test]
fn tim_tai_hinh_gia() {
    let (d, t) = dau(TAI_A);
    let t0 = Instant::now();
    let k = tim_tai(&d, &t, O, 1.0);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    // vùng nhô > 3 mm: h(ρ) > 3 mm ⇔ ρ < 0,7 + 0,3·ρ₀ với smoothstep(ρ₀) = 0,75
    println!("tai A +x: {} mm², hộp {:?}, {} tam giác, {ms:.0} ms", k.dien_tich, k.hop.map(|v| v * 1e3), k.tg.len());
    let mm = |v: f64, w: f32| (v - w as f64).abs() * 1e3;
    assert!(k.dien_tich > 800 && k.dien_tich < 1300, "{}", k.dien_tich);
    assert!(mm((k.hop[0] + k.hop[1]) / 2.0, TAI_A.c.0) < 1.0 && mm((k.hop[2] + k.hop[3]) / 2.0, TAI_A.c.1) < 1.0, "{:?}", k.hop);
    assert!(k.tg.iter().all(|&i| d[t[i as usize][0] as usize].x > 0.0));
}

#[test]
fn tai_gia_to_len() {
    let (a, ta) = dau(TAI_A);
    let (b, tb) = dau(TAI_B);
    let e = dung_khop_tai((&a, &ta), (&b, &tb), O, O.z + 0.5, None);
    println!("S = {:?}, dựng {:.0} ms", e.s, e.ms_dung);
    assert!(e.co(0) && e.co(1));
    let mut sai = 0.0f32;
    for s in [1.0f32, -1.0] {
        for r in [0.0f32, 0.3, 0.6, 0.8] {
            for k in 0..8 {
                let g = k as f32 * std::f32::consts::FRAC_PI_4;
                let (y, z) = (TAI_A.c.0 + r * TAI_A.a.0 * g.cos(), TAI_A.c.1 + r * TAI_A.a.1 * g.sin());
                let p = Vec3::new(s * TAI_A.x(y, z), y, z);
                let (yb, zb) = (TAI_B.c.0 + r * TAI_B.a.0 * g.cos(), TAI_B.c.1 + r * TAI_B.a.1 * g.sin());
                let q = Vec3::new(s * TAI_B.x(yb, zb), yb, zb);
                sai = sai.max((p + e.doi(p)).distance(q));
            }
        }
    }
    println!("sai lớn nhất {:.3} mm", sai * 1e3);
    assert!(sai <= 0.0005, "sai {:.3} mm > 0,5 mm", sai * 1e3);
    // xa hơn r0 + D = 50 mm khỏi tai A ⇒ trùng bit
    let mut xa = vec![Vec3::new(0.10, TAI_A.c.0 + 0.08, TAI_A.c.1), Vec3::new(-0.10, TAI_A.c.0 - 0.07, TAI_A.c.1 - 0.02), Vec3::new(0.0, 1.6, -0.05)];
    let goc = xa.clone();
    e.ap(&mut xa);
    assert!(xa.iter().zip(&goc).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)));
    // phía trán (z ≥ mat_z − 30 mm) trùng bit dù sát tai
    let e2 = dung_khop_tai((&a, &ta), (&b, &tb), O, TAI_A.c.1 + 0.030, None);
    let mut v: Vec<Vec3> = (0..20).map(|k| Vec3::new(0.10 + H, TAI_A.c.0, TAI_A.c.1 + k as f32 * 0.001)).collect();
    let goc = v.clone();
    let do_ = e2.ap(&mut v);
    assert!(v.iter().zip(&goc).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)), "{do_:?}");
}

#[test]
fn a_trung_b_dong_nhat() {
    let (a, ta) = dau(TAI_A);
    let e = dung_khop_tai((&a, &ta), (&a, &ta), O, O.z + 0.5, None);
    assert!(e.co(0) && e.co(1));
    let mut m = 0.0f32;
    for p in a.iter().step_by(7) {
        m = m.max(e.doi(*p).length());
    }
    assert!(m <= 1e-6, "{m}");
}

#[test]
fn tai_nho_khong_khop() {
    let nho = Tai { c: TAI_A.c, a: (0.008, 0.006) };
    let (a, ta) = dau(nho);
    let (b, tb) = dau(TAI_B);
    let e = dung_khop_tai((&a, &ta), (&b, &tb), O, O.z + 0.5, None);
    println!("tai nhỏ: {} mm²", e.tai[0][0].dien_tich);
    assert!(e.tai[0][0].dien_tich < 300 && !e.co(0) && !e.co(1));
    let mut v = b.clone();
    let d = e.ap(&mut v);
    assert_eq!(d.so_dinh_doi, 0);
}
