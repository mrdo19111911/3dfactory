//! Test XEM-6.1: tia từ chuột, chọn đoạn theo px, tia–tam giác. Chạy: cargo test -p xuong-ve --test chon -- --nocapture
use xuong_ve::chon::{chieu_px, doan_gan_nhat, tia, tia_tam_giac, HOA_PX};
use xuong_ve::kieu::{Doan, MayQuay, Tia, Vec2, Vec3};

const VUNG: [u32; 4] = [300, 0, 980, 800];

/// Sinh số giả ngẫu nhiên đồng dư tuyến tính 64 bit (hằng của PCG), hạt cố định.
struct Ngau(u64);
impl Ngau {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn k(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

fn cac_may() -> Vec<MayQuay> {
    let ds = [(0.0, 0.0, Vec3::new(0.0, 1.0, 0.0), 4.0), (2.1, 0.7, Vec3::new(1.5, -2.0, 3.0), 2.5), (5.0, -1.2, Vec3::new(-7.0, 0.3, 0.2), 9.0)];
    let dat = |(h, n, tam, kc): (f32, f32, Vec3, f32), mut m: MayQuay| {
        (m.huong, m.nghieng, m.tam, m.khoang_cach, m.ti_le) = (h, n, tam, kc, VUNG[2] as f32 / VUNG[3] as f32);
        m
    };
    ds.map(|x| dat(x, MayQuay::default())).to_vec()
}

/// Điểm ngẫu nhiên trước máy, trong khung nhìn (độ sâu dọc trục nhìn ∈ [a, b]).
fn diem_truoc(m: &MayQuay, r: &mut Ngau, a: f32, b: f32) -> Vec3 {
    let (phai, len, lui) = m.truc();
    let z = r.k(a, b);
    let t = (xuong_ve::may_quay::GOC_NHIN * 0.5).tan() * z;
    m.mat() - lui * z + phai * (r.k(-0.95, 0.95) * t * m.ti_le) + len * (r.k(-0.95, 0.95) * t)
}

#[test]
fn diem_giua_ra_huong_nhin() {
    let giua = Vec2::new(VUNG[0] as f32 + VUNG[2] as f32 * 0.5, VUNG[1] as f32 + VUNG[3] as f32 * 0.5);
    let mut lech_max = 0f32;
    for m in cac_may() {
        let t = tia(&m, giua, VUNG);
        lech_max = lech_max.max((t.huong + m.truc().2).length()).max((t.goc - m.mat()).length());
    }
    println!("tiêu chí 1: lệch max = {lech_max:e}");
    assert!(lech_max < 1e-5);
}

#[test]
fn khu_hoi_1000_diem() {
    let mut r = Ngau(0x1234_5678_9abc_def1);
    let mut kc_max = 0f32;
    for m in cac_may() {
        let (gan, xa) = m.gan_xa();
        for _ in 0..334 {
            let p = diem_truoc(&m, &mut r, gan * 2.0, xa * 0.9);
            let t = tia(&m, chieu_px(&m, p, VUNG).expect("điểm trước máy phải chiếu được"), VUNG);
            kc_max = kc_max.max((p - t.goc).cross(t.huong).length());
            assert!((t.huong.length() - 1.0).abs() < 1e-5);
        }
    }
    println!("tiêu chí 2: khứ hồi 1002 điểm, khoảng cách tia–điểm max = {kc_max:e} m");
    assert!(kc_max <= 1e-3);
}

/// Vét cạn độc lập: chia đoạn thành 64 khúc, chiếu từng điểm, đo px và độ sâu dọc trục nhìn.
fn vet_can(m: &MayQuay, d: &Doan, chuot: Vec2) -> (f32, f32) {
    let lui = m.truc().2;
    let mut tot = (f32::INFINITY, 0.0);
    let p = |s: f32| d.0 + (d.1 - d.0) * s;
    for j in 0..64 {
        let (s0, s1) = (j as f32 / 64.0, (j + 1) as f32 / 64.0);
        let (a, b) = (chieu_px(m, p(s0), VUNG).unwrap(), chieu_px(m, p(s1), VUNG).unwrap());
        let ab = b - a;
        let u = if ab.length_squared() > 0.0 { ((chuot - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let kc = (a + ab * u - chuot).length();
        if kc < tot.0 {
            tot = (kc, (m.mat() - p(s0 + (s1 - s0) * u)).dot(lui));
        }
    }
    tot
}

#[test]
fn chon_dung_100_tren_100() {
    let mut r = Ngau(0xdead_beef_cafe_f00d);
    let nguong = 8.0;
    let (mut dung, mut lan, mut bi_de, mut bo_mo, mut none_dung) = (0, 0, 0, 0, 0);
    let cm = cac_may();
    while lan < 100 {
        let m = &cm[lan % 3];
        let doan: Vec<Doan> = (0..50).map(|_| (diem_truoc(m, &mut r, 1.0, 8.0), diem_truoc(m, &mut r, 1.0, 8.0), [1.0; 3])).collect();
        let chon = (r.f() * 50.0) as usize % 50;
        let chuot = chieu_px(m, (doan[chon].0 + doan[chon].1) * 0.5, VUNG).unwrap();
        let do_: Vec<(f32, f32)> = doan.iter().map(|d| vet_can(m, d, chuot)).collect();
        let kc_min = do_.iter().map(|x| x.0).fold(f32::INFINITY, f32::min);
        let han = kc_min + HOA_PX;
        // bỏ ca mơ hồ: có đoạn sát mép dải hoà (sai số vét cạn có thể đổi đáp án)
        if do_.iter().any(|x| (x.0 - han).abs() < 0.05) {
            bo_mo += 1;
            continue;
        }
        let mong: usize = (0..50).filter(|&i| do_[i].0 <= han).min_by(|&a, &b| do_[a].1.total_cmp(&do_[b].1)).unwrap();
        if do_.iter().enumerate().any(|(i, x)| i != chon && x.0 <= 3.0) {
            bi_de += 1;
        }
        let t = tia(m, chuot, VUNG);
        dung += (doan_gan_nhat(&t, &doan, nguong, m, VUNG) == Some(mong)) as usize;
        // bấm xa mọi đoạn > ngưỡng → None
        for _ in 0..200 {
            let p = Vec2::new(r.k(300.0, 1280.0), r.k(0.0, 800.0));
            if doan.iter().all(|d| vet_can(m, d, p).0 > nguong + 0.1) {
                none_dung += (doan_gan_nhat(&tia(m, p, VUNG), &doan, nguong, m, VUNG).is_none()) as usize;
                break;
            }
        }
        lan += 1;
    }
    println!("tiêu chí 3: chọn đúng {dung}/100 (ca bị đè ≤3px: {bi_de}, ca mơ hồ bỏ qua: {bo_mo}); bấm xa → None đúng {none_dung} lần");
    assert_eq!(dung, 100);
    assert!(none_dung >= 50);
}

#[test]
fn doan_sau_may_bi_cat() {
    let m = &cac_may()[0];
    let (_, _, lui) = m.truc();
    let mat = m.mat();
    // đoạn xuyên qua mặt phẳng máy: một đầu trước 3 m, một đầu sau 3 m, lệch ngang
    let truoc = mat - lui * 3.0 + Vec3::new(0.3, 0.0, 0.0);
    let doan: Vec<Doan> = vec![(mat + lui * 3.0 + Vec3::new(-0.2, 0.1, 0.0), mat + lui * 6.0, [1.0; 3]), (truoc, mat + lui * 3.0 + Vec3::new(0.3, 0.0, 0.0), [1.0; 3])];
    let t = tia(m, chieu_px(m, truoc, VUNG).unwrap(), VUNG);
    assert_eq!(doan_gan_nhat(&t, &doan, 5.0, m, VUNG), Some(1));
    // chỉ còn đoạn nằm hẳn sau máy → None dù bấm ở đâu
    for p in [Vec2::new(790.0, 400.0), Vec2::new(310.0, 10.0), Vec2::new(1270.0, 790.0)] {
        assert_eq!(doan_gan_nhat(&tia(m, p, VUNG), &doan[..1], 1e6, m, VUNG), None);
    }
}

/// Cầu lưới UV kín: `vi` vòng vĩ tuyến × `kinh` kinh tuyến.
fn cau_luoi(r: f32, vi: u32, kinh: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (pi, tau) = (std::f32::consts::PI, std::f32::consts::TAU);
    let goc = |k: u32| (pi * (k / kinh) as f32 / vi as f32, tau * (k % kinh) as f32 / kinh as f32);
    let dinh = (0..(vi + 1) * kinh).map(goc).map(|(th, ph)| Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * r).collect();
    let o = |k: u32| (k, k / kinh * kinh + (k + 1) % kinh);
    let tam = (0..vi * kinh).map(o).flat_map(|(a, b)| [[a, b, b + kinh], [a, b + kinh, a + kinh]]).collect();
    (dinh, tam)
}

#[test]
fn tia_tam_giac_dung() {
    let dinh = vec![Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, -1.0, -1.0), Vec3::new(0.0, 1.0, -1.0), Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
    let tam = [[0, 1, 2], [3, 4, 5]];
    let t = Tia { goc: Vec3::new(0.0, 0.0, 5.0), huong: Vec3::new(0.0, 0.0, -1.0) };
    let (i, k) = tia_tam_giac(&t, &dinh, &tam).unwrap();
    assert!(i == 1 && (k - 5.0).abs() < 1e-5, "{i} {k}");
    assert_eq!(tia_tam_giac(&Tia { goc: Vec3::new(3.0, 0.0, 5.0), ..t }, &dinh, &tam), None);
    assert_eq!(tia_tam_giac(&Tia { huong: Vec3::Z, ..t }, &dinh, &tam), None);
    // cầu lưới bán kính 1: so với giao tia–cầu giải tích
    let (cd, ct) = cau_luoi(1.0, 64, 128);
    let mut r = Ngau(42);
    let mut sai_max = 0f32;
    for _ in 0..1000 {
        let goc = Vec3::new(r.k(-1.0, 1.0), r.k(-1.0, 1.0), r.k(-1.0, 1.0)).normalize() * r.k(2.0, 5.0);
        let dich = Vec3::new(r.k(-1.0, 1.0), r.k(-1.0, 1.0), r.k(-1.0, 1.0)).normalize() * r.k(0.0, 0.7);
        let h = (dich - goc).normalize();
        let b = goc.dot(h);
        let k_gt = -b - (b * b - goc.length_squared() + 1.0).sqrt();
        let (_, k) = tia_tam_giac(&Tia { goc, huong: h }, &cd, &ct).expect("tia nhắm vào cầu phải trúng");
        sai_max = sai_max.max((k - k_gt).abs());
    }
    println!("tiêu chí 4: 1000 tia vào cầu lưới 64×128, sai lệch t max = {sai_max:e} m (độ võng lưới ≈ {:e})", 1.0 - (std::f32::consts::PI / 128.0).cos());
    assert!(sai_max < 3e-3);
}

#[test]
fn ca_hong_khong_panic() {
    let (m, d1, tnan) = (MayQuay::default(), [(Vec3::ZERO, Vec3::ONE, [1.0; 3])], Tia { goc: Vec3::NAN, huong: Vec3::NAN });
    for v in [[0, 0, 0, 0], [10, 10, 0, 50], [0, 0, 50, 0]] {
        let t = tia(&m, Vec2::new(5.0, 5.0), v);
        assert!((t.huong + m.truc().2).length() < 1e-6);
        assert_eq!((doan_gan_nhat(&t, &d1, 10.0, &m, v), chieu_px(&m, Vec3::ZERO, v)), (None, None));
    }
    let t = tia(&m, Vec2::new(f32::NAN, 1.0), VUNG);
    assert_eq!(doan_gan_nhat(&t, &[], 10.0, &m, VUNG), None);
    let _ = doan_gan_nhat(&t, &[(Vec3::NAN, Vec3::ONE, [1.0; 3])], f32::NAN, &m, VUNG);
    let _ = doan_gan_nhat(&tnan, &[(Vec3::NAN, Vec3::ONE, [1.0; 3])], 10.0, &m, VUNG);
    let mut hong = m.clone();
    hong.huong = f32::NAN;
    let _ = doan_gan_nhat(&tia(&hong, Vec2::new(500.0, 300.0), VUNG), &d1, 10.0, &hong, VUNG);
    let tz = Tia { goc: Vec3::new(0.0, 0.0, 5.0), huong: -Vec3::Z };
    let dinh = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0, Vec3::NAN];
    assert_eq!(tia_tam_giac(&tz, &[], &[[0, 1, 2]]), None);
    assert_eq!(tia_tam_giac(&tz, &dinh, &[]), None);
    assert_eq!(tia_tam_giac(&tz, &dinh, &[[0, 1, 2], [0, 1, 3], [0, 1, 99], [u32::MAX, 0, 1]]), None);
    assert_eq!(tia_tam_giac(&tnan, &dinh, &[[0, 1, 2]]), None);
}
