//! DA-1.9 (đa luồng + pháp tuyến).
use super::chung::*;
use glam::{DVec3, Vec3};
use std::time::Instant;
use xuong_da::kieu::*;
use xuong_da::song_song::*;

#[test]
fn t19_trung_bit_nhieu_luong() {
    let mut r = R(9);
    let n = 300_000; // ≥ 9 × DINH_MOI_LUONG: đường công khai THẬT SỰ chia luồng
    let (dinh, tam, da) = luoi(n, 60, 8, &mut r);
    let ma = mats(60, &mut r);
    let ke = ke_tam(n, &tam);
    let (mut d1, mut p1) = (gan_lbs(&da, &ma, &dinh), vec![Vec3::NAN; n]);
    phap_tuyen_gather(&d1, &tam, &ke, &mut p1);
    let mut mat = Vec::new();
    for k in [0usize, 1, 2, 3, 8, 24] {
        let (mut d, mut p) = (vec![Vec3::NAN; n], vec![Vec3::NAN; n]);
        lbs_song_song(&da, &ma, &dinh, &mut d, k);
        phap_song_song(&d, &tam, &ke, &mut mat, &mut p, k);
        println!("T19 xin {k} luồng → dùng {}", so_luong_hieu_luc(n, k));
        assert!(bits(&d) == bits(&d1) && bits(&p) == bits(&p1), "khác bit ở {k} luồng");
    }
    for k in [2usize, 7, 13, 1000, n + 5] {
        let (mut d, mut p) = (vec![Vec3::NAN; n], vec![Vec3::NAN; n]);
        lbs_chia(&da, &ma, &dinh, &mut d, k);
        phap_chia(&d, &tam, &ke, &mut mat, &mut p, k);
        assert!(bits(&d) == bits(&d1) && bits(&p) == bits(&p1), "chia {k} khối khác bit");
    }
    // trùng bản xem cũ (scatter, tự chép) và đáp số f64
    assert_eq!(bits(&p1), bits(&xem_phap(&d1, &tam)), "pháp tuyến gather ≠ scatter xem cũ");
    d1.truncate(20_000);
    // biên: n nhỏ hơn số luồng, rỗng
    let (d, t, a) = luoi(5, 3, 2, &mut r);
    let m3 = mats(3, &mut r);
    let mut o = vec![Vec3::NAN; 5];
    lbs_chia(&a, &m3, &d, &mut o, 8);
    assert_eq!(bits(&o), bits(&gan_lbs(&a, &m3, &d)));
    lbs_chia(&a, &m3, &[], &mut [], 8);
    let _ = (t, chia_khoi(0, 4));
    for (n, k) in [(10usize, 3usize), (7, 7), (100, 8), (1, 5)] {
        let c = chia_khoi(n, k);
        assert!(c.first().unwrap().start == 0 && c.last().unwrap().end == n && c.windows(2).all(|w| w[0].end == w[1].start));
        let (mn, mx) = c.iter().fold((n, 0), |a, r| (a.0.min(r.len()), a.1.max(r.len())));
        assert!(mx - mn <= 1 && c.len() == k.min(n));
    }
}
#[test]
fn t19_phap_tuyen_dung() {
    let mut r = R(13);
    let (dinh, tam, _) = luoi(2000, 3, 1, &mut r);
    let ke = ke_tam(dinh.len(), &tam);
    assert!(ke.con_tro.windows(2).all(|w| w[0] <= w[1]) && (0..dinh.len()).all(|i| ke.tam[ke.con_tro[i] as usize..ke.con_tro[i + 1] as usize].windows(2).all(|w| w[0] <= w[1])));
    assert_eq!(ke.tam.len(), tam.len() * 3);
    let mut p = vec![Vec3::NAN; dinh.len()];
    phap_tuyen_gather(&dinh, &tam, &ke, &mut p);
    let mut s = vec![DVec3::ZERO; dinh.len()];
    for t in &tam { let [a, b, c] = t.map(|v| dinh[v as usize].as_dvec3()); let m = (b - a).cross(c - a); for &v in t { s[v as usize] += m; } }
    let l = p.iter().zip(&s).map(|(q, s)| (q.as_dvec3() - s.try_normalize().unwrap_or(DVec3::Y)).length()).fold(0.0, f64::max);
    println!("T19 pháp tuyến vs f64 scatter tự viết: {l:.3e}");
    assert!(l <= 1e-5 && p.iter().all(|q| (q.length() - 1.0).abs() < 1e-5));
    // mặt phẳng z=0 → ±Z; đỉnh cô lập / tam giác suy biến / tam giác ngoài lưới → Y, không panic
    let d = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(5.0, 5.0, 5.0), Vec3::new(9.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 0.0), Vec3::new(11.0, 0.0, 0.0)];
    let t = [[0u32, 1, 2], [4, 5, 6], [0, 1, 99]];
    let k = ke_tam(d.len(), &t);
    let mut o = vec![Vec3::NAN; d.len()];
    phap_tuyen_gather(&d, &t, &k, &mut o);
    assert_eq!((o[0], o[3], o[4]), (Vec3::Z, Vec3::Y, Vec3::Y));
}
#[test]
#[ignore = "đo tốc độ đa luồng, chạy tay: --release -- --ignored --nocapture"]
fn t19_toc_do() {
    let mut r = R(17);
    let ms = |so: usize, mut f: Box<dyn FnMut() + '_>| { for _ in 0..3 { f() } let t = Instant::now(); for _ in 0..so { f() } t.elapsed().as_secs_f64() * 1e3 / so as f64 };
    println!("T19 máy: {} luồng logic", std::thread::available_parallelism().unwrap());
    let n = 500_000;
    let (dinh, _, da) = luoi(n, 110, 4, &mut r);
    // tam giác kiểu lưới (kề nhau có chỉ số gần nhau như mô hình thật), ~1 triệu mặt
    let tam: Vec<[u32; 3]> = (0..n as u32 - 800).flat_map(|i| [[i, i + 1, i + 800], [i + 1, i + 801, i + 800]]).collect();
    let ma = mats(110, &mut r);
    let ke = ke_tam(n, &tam);
    let (mut d, mut p, mut mat) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n], Vec::new());
    for k in [1usize, 8] {
        let l = ms(100, Box::new(|| lbs_song_song(&da, &ma, &dinh, &mut d, k)));
        let ph = ms(100, Box::new(|| phap_song_song(&d, &tam, &ke, &mut mat, &mut p, k)));
        println!("T19 500k đỉnh, {k} luồng: LBS {l:.3} ms, pháp tuyến {ph:.3} ms, tổng {:.3} ms", l + ph);
    }
    let (dinh, tam, da) = luoi(36_030, 110, 4, &mut r);
    let ke = ke_tam(36_030, &tam);
    let (mut d, mut p, mut mat) = (vec![Vec3::ZERO; 36_030], vec![Vec3::ZERO; 36_030], Vec::new());
    let mut kq = [0.0; 2];
    for (i, k) in [1usize, 8].iter().enumerate() {
        let a = ms(3000, Box::new(|| lbs_song_song(&da, &ma, &dinh, &mut d, *k)));
        let b = ms(3000, Box::new(|| phap_song_song(&d, &tam, &ke, &mut mat, &mut p, *k)));
        kq[i] = a + b;
    }
    println!("T19 36k đỉnh: 1 luồng {:.4} ms, xin 8 luồng {:.4} ms", kq[0], kq[1]);
}
