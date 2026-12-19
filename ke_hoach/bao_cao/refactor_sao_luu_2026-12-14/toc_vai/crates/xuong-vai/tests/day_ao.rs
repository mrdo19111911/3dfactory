//! VAI-2.7: đẩy áo ra ngoài thân. Dữ liệu GIẢ: thân trụ 3 xương + áo trụ (gắn da bằng `chuyen_trong_so`),
//! 6 tư thế giả (thay bộ 6 tư thế của DONG chưa có), áo bị lún ngẫu nhiên (hạt giống cố định); thêm ca
//! người kiểm: cúi gập 110–135° (và 150°) ở khớp y 1.15 (thân LBS tự chồng), kc có dấu VÉT CẠN độc lập.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Da, Mat4, Quat, Vec3};
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::chuyen_trong_so::chuyen_trong_so;
use xuong_vai::day_ao::{day_ao, day_ao_dem};
use xuong_vai::gia::{self, ThanGia, TruGiai, R_THAN};
use xuong_vai::kieu::{DayAoNhanh, Manh, KHOANG_HO};

fn quay(y: f32, m: Mat4) -> Mat4 {
    let truc = Vec3::new(0.0, y, 0.0);
    Mat4::from_translation(truc) * m * Mat4::from_translation(-truc)
}

/// 6 tư thế giả (ma trận da 3 xương, khớp y 1.1875 và 1.45): nghỉ, cúi 90° một khớp, 45°+45°, xoắn 60°,
/// nghiêng ngang 40°, ngửa 50° + xoắn 30° ở cổ.
fn sau_tu_the() -> Vec<[Mat4; 3]> {
    let (k1, k2, i) = (1.1875, 1.45, Mat4::IDENTITY);
    let cui90 = quay(1.2, Mat4::from_rotation_x(FRAC_PI_2));
    let c45 = quay(k1, Mat4::from_rotation_x(FRAC_PI_4));
    let xoan = quay(k1, Mat4::from_rotation_y(1.05));
    let nghieng = quay(k1, Mat4::from_rotation_z(0.70));
    let ngua = quay(k1, Mat4::from_rotation_x(-0.87));
    vec![[i, i, i], [i, cui90, cui90], [i, c45, c45 * quay(k2, Mat4::from_rotation_x(FRAC_PI_4))],
         [i, xoan, xoan], [i, nghieng, nghieng], [i, ngua, ngua * quay(k2, Mat4::from_rotation_y(0.52))]]
}

/// Áo trụ lún ngẫu nhiên vào trong 0–13 mm (theo bán kính), hạt giống cố định.
fn ao_lun(seed: u64) -> Vec<Vec3> {
    let mut r = XorShift::moi(seed);
    gia::ao_tru().dinh.iter().map(|p| *p - Vec3::new(p.x, 0.0, p.z).normalize() * r.khoang(0.0, 0.013)).collect()
}

/// Nội suy ma trận a → b (slerp quay, lerp dời).
fn tron(a: &[Mat4; 3], b: &[Mat4; 3], t: f32) -> [Mat4; 3] {
    [0, 1, 2].map(|k| {
        let (sa, ra, ta) = a[k].to_scale_rotation_translation();
        let (_, rb, tb) = b[k].to_scale_rotation_translation();
        Mat4::from_scale_rotation_translation(sa, ra.slerp(rb, t), ta.lerp(tb, t))
    })
}

fn bam(d: &[Vec3]) -> u64 {
    bam_f32(&d.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>())
}

fn ban_dau(d0: &[Vec3], t: &ThanGia) -> (DayAoNhanh, Da) {
    let m = Manh { ten: "x".into(), dinh: d0.to_vec(), tam: vec![[0, 0, 0]], ..Default::default() };
    (DayAoNhanh::moi(d0, &t.dinh, &t.tam).unwrap(), chuyen_trong_so(&m, &t.mac()))
}

/// Một khung: LBS thân + áo theo `mt`, đẩy nhanh.
fn khung(t: &ThanGia, d0: &[Vec3], da: &Da, mt: &[Mat4; 3], nh: &mut DayAoNhanh, than: &mut Vec<Vec3>, dinh: &mut Vec<Vec3>) {
    lbs_dinh(&t.dinh, &t.da, mt, than);
    lbs_dinh(d0, da, mt, dinh);
    nh.day(dinh, than, &t.tam, KHOANG_HO);
}

/// Chạy 6 tư thế, mỗi tư thế 10 khung từ nghỉ; trả (số đỉnh xuyên, kc min mm, băm bit đỉnh cuối).
fn chay(seed: u64, in_bang: bool) -> (u32, f32, u64) {
    let t = gia::than_tru();
    let mut ao = gia::ao_tru();
    ao.dinh = ao_lun(seed);
    let (d0, da_ao) = (ao.dinh.clone(), chuyen_trong_so(&ao, &t.mac()));
    let mut nhanh = DayAoNhanh::moi(&d0, &t.dinh, &t.tam).unwrap();
    let nghi = [Mat4::IDENTITY; 3];
    let (mut xuyen, mut kc_min, mut bam_c) = (0u32, f32::MAX, 0u64);
    let (mut than, mut dinh) = (Vec::new(), Vec::new());
    for (ti, tt) in sau_tu_the().iter().enumerate() {
        for f in 1..=10 {
            khung(&t, &d0, &da_ao, &tron(&nghi, tt, f as f32 / 10.0), &mut nhanh, &mut than, &mut dinh);
        }
        let kc = KcLuoi::moi(&than, &t.tam);
        let d: Vec<f32> = dinh.iter().map(|&p| kc.kc(p).0).collect();
        let x = d.iter().filter(|&&v| v < 0.0).count() as u32;
        let m = d.iter().copied().fold(f32::MAX, f32::min) * 1000.0;
        if in_bang {
            println!("tư thế {ti}: {x} đỉnh xuyên, kc min {m:.3} mm");
        }
        xuyen += x;
        kc_min = kc_min.min(m);
        bam_c ^= bam(&dinh).rotate_left(ti as u32);
        for f in (0..10).rev() {
            khung(&t, &d0, &da_ao, &tron(&nghi, tt, f as f32 / 10.0), &mut nhanh, &mut than, &mut dinh);
        }
    }
    (xuyen, kc_min, bam_c)
}

#[test]
fn sau_tu_the_khong_xuyen() {
    let (x, m, _) = chay(SEED, true);
    println!("6 tư thế: {x} đỉnh xuyên thân hiện, kc min {m:.3} mm (đẩy mọi vùng → vùng ẩn cũng 0 mm xuyên)");
    assert_eq!(x, 0);
    assert!(m >= -0.0, "xuyên {m} mm");
}

#[test]
fn ngau_nhien_nhieu_hat_giong_lap_lai_bit() {
    for s in 1..4u64 {
        let a = chay(SEED ^ (s * 0x9E37_79B9), false);
        let b = chay(SEED ^ (s * 0x9E37_79B9), false);
        assert_eq!(a.2, b.2, "không lặp lại bit");
        assert_eq!(a.0, 0, "hạt giống {s}: {} đỉnh xuyên", a.0);
    }
}

#[test]
fn tong_quat_khop_giai_tich_va_giu_bit_dinh_xa() {
    let mut d = ao_lun(SEED);
    d.push(Vec3::new(0.3, 1.2, 0.0));
    let goc = d.clone();
    let s = day_ao_dem(&mut d, &TruGiai::than(), KHOANG_HO);
    for (p, q) in d.iter().zip(&goc) {
        let r = Vec3::new(p.x, 0.0, p.z).length();
        assert!((r - (R_THAN + KHOANG_HO)).abs() < 2e-6 || p.to_array() == q.to_array());
    }
    assert_eq!(d.last().unwrap().to_array(), goc.last().unwrap().to_array());
    assert_eq!((s.so_lui, s.so_khong_huu_han), (0, 0));
    let mut e = goc.clone();
    day_ao(&mut e, &TruGiai::than(), KHOANG_HO);
    assert_eq!(bam(&e), bam(&d));
}

#[test]
fn dinh_khong_huu_han_duoc_dem() {
    let t = gia::than_tru();
    let mut d = ao_lun(SEED);
    let mut nhanh = DayAoNhanh::moi(&d, &t.dinh, &t.tam).unwrap();
    d[3].x = f32::NAN;
    d[7].y = f32::INFINITY;
    let s = nhanh.day(&mut d, &t.dinh, &t.tam, KHOANG_HO);
    assert_eq!(s.so_khong_huu_han, 2);
    assert!(d[3].x.is_nan());
    let mut e = d.clone();
    assert_eq!(day_ao_dem(&mut e, &TruGiai::than(), KHOANG_HO).so_khong_huu_han, 2);
    assert!(DayAoNhanh::moi(&d, &t.dinh, &t.tam).is_err());
}

// ---------- Ca người kiểm: cúi gập sâu (thân LBS tự chồng) ----------

/// kc có dấu VÉT CẠN, độc lập với code đẩy: điểm gần nhất trên MỌI tam giác (cắt tỉa bằng cầu bao), dấu =
/// tổng dot(p − q, n)/|p − q| của các tam giác hoà khoảng cách (như người kiểm). Trả (kc, tam giác gần nhất).
fn kc_vet(p: Vec3, d: &[Vec3], t: &[[u32; 3]], cau: &[(Vec3, f32)]) -> (f32, usize) {
    let (mut tot, mut bi, mut ung) = (f32::MAX, 0, Vec::new());
    for (k, tr) in t.iter().enumerate() {
        let (c, r) = cau[k];
        let l = ((p - c).length() - r).max(0.0);
        if l * l > tot * 1.0002 + 1e-14 {
            continue;
        }
        let [a, b, c] = tr.map(|i| d[i as usize]);
        let q = diem_gan_tam_giac(p, a, b, c).0;
        let l2 = (p - q).length_squared();
        ung.push((l2, (p - q).dot((b - a).cross(c - a).normalize_or_zero())));
        if l2 < tot {
            (tot, bi) = (l2, k);
        }
    }
    let s: f32 = ung.iter().filter(|u| u.0 <= tot * 1.0002 + 1e-14).map(|u| u.1 / u.0.sqrt().max(1e-9)).sum();
    (if s < 0.0 { -tot.sqrt() } else { tot.sqrt() }, bi)
}

/// Dữ liệu áo như người kiểm (hạt giống khác): lưới ống 64×40 lún 0–35 mm + nhiễu y/góc; hoặc 5000 điểm
/// ngẫu nhiên trong vỏ r 0.05–0.14, y 0.92–1.68.
fn ao_kiem(luoi: bool, seed: u64) -> Vec<Vec3> {
    let mut r = XorShift::moi(seed);
    if !luoi {
        return (0..5000)
            .map(|_| {
                let (g, rr) = (r.khoang(0.0, TAU), r.khoang(0.05, 0.14));
                Vec3::new(rr * g.sin(), r.khoang(0.92, 1.68), rr * g.cos())
            })
            .collect();
    }
    let (d, _) = gia::ong(0.105, 0.105, 0.95, 1.65, 64, 40);
    d.iter()
        .map(|p| {
            let q = Vec3::new(p.x, 0.0, p.z).normalize();
            let (c, s) = { let g = r.khoang(-0.05, 0.05); (g.cos(), g.sin()) };
            let q2 = Vec3::new(q.x * c + q.z * s, 0.0, -q.x * s + q.z * c);
            Vec3::new(p.x, p.y + r.khoang(-0.01, 0.01), p.z) - q * r.khoang(0.0, 0.035) + (q2 - q) * 0.1
        })
        .collect()
}

/// Đo vét cạn: (số đỉnh xuyên gần tam giác HIỆN, số xuyên vùng ẨN, xuyên max vùng ẩn mm, kc min mm).
/// Vùng ẩn = tam giác thân có mọi đỉnh nghỉ y ∈ [1.02, 1.38] (như người kiểm).
fn do_vet(t: &ThanGia, than: &[Vec3], dinh: &[Vec3]) -> (u32, u32, f32, f32) {
    let cau: Vec<(Vec3, f32)> = t.tam.iter().map(|tr| {
        let [a, b, c] = tr.map(|i| than[i as usize]);
        let o = (a + b + c) / 3.0;
        (o, (a - o).length().max((b - o).length()).max((c - o).length()))
    }).collect();
    let (mut hien, mut an, mut xmax, mut mn) = (0, 0, 0.0f32, f32::MAX);
    for &p in dinh {
        let (k, bi) = kc_vet(p, than, &t.tam, &cau);
        mn = mn.min(k * 1000.0);
        if k < 0.0 {
            if t.tam[bi].iter().all(|&i| (1.02..=1.38).contains(&t.dinh[i as usize].y)) {
                (an, xmax) = (an + 1, xmax.max(-k * 1000.0));
            } else {
                hien += 1;
            }
        }
    }
    (hien, an, xmax, mn)
}

/// Từ nghỉ tới cúi `deg`° (khớp y 1.15, xương 1 và 2): đường 10 khung, rồi (DayAoNhanh MỚI) nhảy 1 khung.
fn cui_gap(deg: f32, luoi: bool, seed: u64) -> [(u32, u32, f32, f32); 2] {
    let t = gia::than_tru();
    let d0 = ao_kiem(luoi, seed);
    let a = quay(1.15, Mat4::from_rotation_x(deg.to_radians()));
    let (nghi, tt) = ([Mat4::IDENTITY; 3], [Mat4::IDENTITY, a, a]);
    let (mut than, mut dinh) = (Vec::new(), Vec::new());
    let (mut nh, da) = ban_dau(&d0, &t);
    for f in 1..=10 {
        khung(&t, &d0, &da, &tron(&nghi, &tt, f as f32 / 10.0), &mut nh, &mut than, &mut dinh);
    }
    let duong = do_vet(&t, &than, &dinh);
    let mut nh = ban_dau(&d0, &t).0;
    khung(&t, &d0, &da, &tt, &mut nh, &mut than, &mut dinh);
    [duong, do_vet(&t, &than, &dinh)]
}

#[test]
fn cui_gap_sau_khong_xuyen() {
    let mut loi = Vec::new();
    for deg in [110.0f32, 120.0, 135.0, 150.0] {
        for (luoi, seed) in [(true, 0xC0FFEE), (false, 0xBADA55), (true, 4242), (false, 9191)] {
            for (cach, (h, a, x, m)) in ["đường 10 khung", "nhảy 1 khung"].iter().zip(cui_gap(deg, luoi, seed)) {
                println!("cúi {deg}° {} hạt {seed}, {cach}: hiện {h}, ẩn {a}, xuyên max ẩn {x:.2} mm, kc min {m:.2} mm",
                         if luoi { "lưới lún" } else { "đám" });
                if h > 0 || x > 5.0 {
                    loi.push(format!("{deg}° {seed} {cach}: hiện {h}, ẩn {a}, {x:.2} mm"));
                }
            }
        }
    }
    assert!(loi.is_empty(), "{loi:#?}");
}

/// Đo tốc độ 20k đỉnh trên thân trụ 4096 tam giác, 246 khung qua 6 tư thế (gồm cúi 120°), 5 lần; chỉ đo
/// `DayAoNhanh::day`. `cargo test -p xuong-vai --release --test day_ao -- --ignored --nocapture`.
#[test]
#[ignore]
fn toc_do_20k_release() {
    let t = gia::than_tru();
    let mut r = XorShift::moi(0x7E57_2027);
    let d0: Vec<Vec3> = (0..20000).map(|_| {
        let (g, rr) = (r.khoang(0.0, TAU), r.khoang(0.085, 0.13));
        Vec3::new(rr * g.sin(), r.khoang(0.95, 1.65), rr * g.cos())
    }).collect();
    let da = ban_dau(&d0, &t).1;
    let (rx, ry, rz, i) = (Mat4::from_rotation_x, Mat4::from_rotation_y, Mat4::from_rotation_z, Mat4::IDENTITY);
    let (a, b0) = (quay(1.15, rx(2.09)), quay(0.95, rz(0.5) * rx(-0.4)));
    let b1 = b0 * quay(1.2, ry(1.5));
    let (c1, d1, e1) = (quay(1.3, rx(-1.0)), quay(1.2, rz(-1.0)), quay(1.2, ry(1.6)));
    let f0 = Mat4::from_translation(Vec3::new(0.06, -0.03, 0.04)) * quay(1.0, rx(0.3));
    let f1 = f0 * quay(1.2, rx(1.2) * rz(0.6) * ry(0.9));
    let tts = [[i, a, a], [b0, b1, b1 * quay(1.5, rx(-0.6))], [i, c1, c1 * quay(1.5, rx(-0.6))],
               [i, d1, d1 * quay(1.5, rz(0.5))], [i, e1, e1 * quay(1.5, ry(-0.8))], [f0, f1, f1 * quay(1.5, rx(0.5) * ry(-0.7))]];
    let nghi = [Mat4::from_quat(Quat::IDENTITY); 3];
    let ds: Vec<[Mat4; 3]> = tts.iter().flat_map(|tt| (0..=20).chain((0..20).rev()).map(|f| tron(&nghi, tt, f as f32 / 20.0)))
        .collect();
    let (mut bams, mut p95s) = (Vec::new(), Vec::new());
    for lan in 0..5 {
        let mut nh = ban_dau(&d0, &t).0;
        let (mut than, mut dinh, mut tm, mut h) = (Vec::new(), Vec::new(), Vec::new(), 0u64);
        for (k, mt) in ds.iter().enumerate() {
            lbs_dinh(&t.dinh, &t.da, mt, &mut than);
            lbs_dinh(&d0, &da, mt, &mut dinh);
            let t0 = Instant::now();
            nh.day(&mut dinh, &than, &t.tam, KHOANG_HO);
            tm.push(t0.elapsed().as_secs_f64() * 1e3);
            h ^= bam(&dinh).rotate_left((k % 63) as u32);
        }
        tm.sort_by(f64::total_cmp);
        let (tv, p95, mx) = (tm[tm.len() / 2], tm[tm.len() * 95 / 100], tm[tm.len() - 1]);
        println!("lần {lan}: {} khung, trung vị {tv:.3} ms, p95 {p95:.3} ms, max {mx:.3} ms, băm {h:016x}", tm.len());
        bams.push(h);
        p95s.push(p95);
    }
    assert!(bams.iter().all(|&h| h == bams[0]), "không lặp lại bit");
    p95s.sort_by(f64::total_cmp);
    assert!(p95s[2] < 1.0, "p95 (trung vị 5 lần) {:.3} ms ≥ 1 ms", p95s[2]);
}
