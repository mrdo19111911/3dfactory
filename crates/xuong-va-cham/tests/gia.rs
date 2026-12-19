//! TOC-0.1: kiểm dữ liệu giả hợp lệ (số đỉnh, lưới kín, da hợp lệ, xorshift lặp lại).

use std::collections::BTreeMap;
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;

/// Lưới kín + hướng nhất quán: mỗi cạnh có hướng xuất hiện đúng 1 lần và cạnh ngược cũng có
/// (⇔ mỗi cạnh vô hướng đúng 2 tam giác, hai chiều ngược nhau).
fn kiem_kin(dinh: &[Vec3], tam: &[[u32; 3]]) {
    let mut canh: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for t in tam {
        for k in 0..3 {
            assert!((t[k] as usize) < dinh.len());
            *canh.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    for (&(a, b), &so) in &canh {
        assert_eq!(so, 1, "cạnh ({a},{b}) lặp");
        assert_eq!(canh.get(&(b, a)), Some(&1), "cạnh ({a},{b}) hở");
    }
}

/// Thể tích có dấu (dương ⇔ pháp tuyến hướng ra).
fn the_tich(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    tam.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| dinh[i as usize].as_dvec3());
            a.dot(b.cross(c)) / 6.0
        })
        .sum()
}

fn kiem_da(da: &Da, n: usize, so_xuong: usize) {
    assert_eq!(da.con_tro.len(), n + 1);
    assert_eq!(da.con_tro[0], 0);
    assert_eq!(*da.con_tro.last().unwrap() as usize, da.xuong.len());
    assert_eq!(da.xuong.len(), da.trong_so.len());
    for i in 0..n {
        assert!(da.con_tro[i] <= da.con_tro[i + 1]);
        let (x, w) = da.hang(i);
        assert!(!x.is_empty());
        assert!(x.iter().all(|&b| (b as usize) < so_xuong));
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "đỉnh {i} chưa giảm dần");
        let tong: f32 = w.iter().sum();
        assert!((tong - 1.0).abs() <= 1e-5, "đỉnh {i} tổng {tong}");
    }
}

#[test]
fn xorshift_lap_lai_va_trong_mien() {
    let (mut a, mut b) = (XorShift::moi(SEED), XorShift::moi(SEED));
    for _ in 0..10_000 {
        let x = a.f32();
        assert_eq!(x.to_bits(), b.f32().to_bits());
        assert!((0.0..1.0).contains(&x));
    }
    let (lo, hi) = (Vec3::new(-1.0, 0.0, 2.0), Vec3::new(1.0, 0.5, 3.0));
    for _ in 0..1000 {
        let p = a.vec3(lo, hi);
        assert!(p.cmpge(lo).all() && p.cmple(hi).all());
        assert!(a.chi_so(7) < 7);
    }
    assert_ne!(XorShift::moi(0).tiep(), 0);
}

#[test]
fn hinh_gia_hop_le() {
    let bo = bo_va_cham_gia();
    assert_eq!(bo.hinh.len(), 2);
    assert_eq!(bo.nhom.len(), 2);
    assert!(cau_gia().r > 0.0 && vien_nang_gia().r > 0.0);
}

#[test]
fn than_tru_hop_le() {
    let t = than_tru_gia();
    assert_eq!(t.dinh.len(), 2050);
    assert_eq!(t.tam.len(), 4096);
    kiem_kin(&t.dinh, &t.tam);
    assert!(the_tich(&t.dinh, &t.tam) > 0.0);
    assert_eq!(t.khung.so_xuong(), 3);
    for (i, x) in t.khung.xuong.iter().enumerate() {
        assert!(x.cha.map_or(true, |c| c < i));
    }
    assert_eq!(t.khung.vrm("head"), Some(2));
    kiem_da(&t.da, t.dinh.len(), 3);
    assert!((t.r - 0.10).abs() < 1e-9);
    assert_eq!(ma_tran_nghi(&t.khung).len(), 3);
}

#[test]
fn luoi_cau_kin_dung_ban_kinh() {
    let (r, c) = (0.09f32, Vec3::new(0.0, 1.6, 0.0));
    let (dinh, tam) = luoi_cau_gia(r, c);
    assert!((1900..=2100).contains(&dinh.len()));
    kiem_kin(&dinh, &tam);
    for p in &dinh {
        assert!(((*p - c).length() - r).abs() < 1e-6);
    }
    let v = the_tich(&dinh, &tam);
    let v_that = 4.0 / 3.0 * std::f64::consts::PI * (r as f64).powi(3);
    assert!(v > 0.97 * v_that && v < v_that, "thể tích {v} vs {v_that}");
}

#[test]
fn than_kin_20k() {
    let (dinh, tam) = luoi_than_kin_gia();
    assert_eq!(tam.len(), 20_000);
    kiem_kin(&dinh, &tam);
    assert!(the_tich(&dinh, &tam) > 0.0);
}

#[test]
fn khung_rong_van_chay() {
    // Thân giả của các module khung phải chạy được (không panic) trên dữ liệu giả.
    let bo = bo_va_cham_gia();
    let vc = xuong_va_cham::the_gioi::ra_the_gioi(&bo, &[Mat4::IDENTITY]);
    assert_eq!(vc.nhom, vec![vec![0], vec![1]]);
    let p = Vec3::new(0.3, 0.2, 0.1);
    let _ = xuong_va_cham::the_gioi::day_ra(p, 0.01, &vc, &[0, 1, 9]);
    let _ = vc.kc(p);
}
