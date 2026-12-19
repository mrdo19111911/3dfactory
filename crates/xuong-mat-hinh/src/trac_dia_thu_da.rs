//! Test MAT-2.1 vòng 3: đa nguồn trên cube-sphere 15 002 đỉnh (hai kiểu đường chéo), nhiều hạt giống.
//! Khẳng định (1) sai số ≤ 3 % so cung lớn tới nguồn gần nhất, (2) đa nguồn ≤ min các lần đơn nguồn + dung sai.

use super::thu_do::{cau_khoi, ngau_nhien};
use super::*;

/// Dung sai tương đối của "đa nguồn ≤ min đơn nguồn".
const DUNG_SAI_MIN: f64 = 1e-4;

/// Cung lớn trên cầu đơn vị (f64, atan2).
fn cung(a: Vec3, b: Vec3) -> f64 {
    let (a, b) = (a.as_dvec3().normalize(), b.as_dvec3().normalize());
    a.cross(b).length().atan2(a.dot(b))
}

/// (sai số max so cung lớn, độ vượt tương đối max của đa nguồn so với min đơn nguồn) cho một bộ nguồn.
fn mot_bo(d: &[Vec3], ke: &Ke, nguon: &[u32]) -> (f64, f64) {
    let da = khoang_cach(d, ke, nguon, f32::INFINITY);
    let don: Vec<Vec<f32>> = nguon.iter().map(|&s| khoang_cach(d, ke, &[s], f32::INFINITY)).collect();
    let (mut sai, mut vuot) = (0f64, 0f64);
    for (j, &g) in da.iter().enumerate() {
        let m = don.iter().map(|v| v[j]).fold(f32::INFINITY, f32::min) as f64;
        if m > 0.0 {
            vuot = vuot.max((g as f64 - m) / m);
        }
        let c = nguon.iter().map(|&s| cung(d[s as usize], d[j])).fold(f64::MAX, f64::min);
        if c >= 1e-4 && !nguon.contains(&(j as u32)) {
            sai = sai.max((g as f64 - c).abs() / c);
        }
    }
    (sai, vuot)
}

/// Chạy `hat` hạt giống × các số nguồn trên cả hai kiểu đường chéo; khẳng định hai tiêu chí.
fn chay(hat: usize, so_nguon: &[usize]) {
    let (mut sai, mut vuot, mut lan) = (0f64, 0f64, 0usize);
    for xen_ke in [false, true] {
        let (d, t) = cau_khoi(50, xen_ke);
        let ke = Ke::tu_tam(&t, d.len());
        for &so in so_nguon {
            for h in 0..hat {
                let (s, v) = mot_bo(&d, &ke, &ngau_nhien(h as u64 * 104729 + so as u64 * 13 + 2027, so, d.len()));
                (sai, vuot, lan) = (sai.max(s), vuot.max(v), lan + 1);
            }
        }
    }
    println!("cube-sphere đa nguồn {so_nguon:?}, {lan} lần: sai số max {:.3} %, đa − min đơn max {:.2e}", sai * 100.0, vuot);
    assert!(sai <= 0.03, "sai số {sai}");
    assert!(vuot <= DUNG_SAI_MIN, "đa nguồn vượt min đơn nguồn {vuot}");
}

#[test]
fn da_nguon_cau_khoi_nhe() {
    chay(2, &[3, 5]);
}

#[test]
#[ignore = "nặng (đa nguồn cube-sphere 15 k đỉnh, hàng trăm lần); chạy tay bằng --release -- --ignored"]
fn do_da_nguon_cau_khoi_nang() {
    // 2 kiểu chéo × 6 số nguồn × 10 hạt = 120 lần; thêm 2 × 3 lần với 30 nguồn.
    chay(10, &[3, 4, 5, 6, 7, 8]);
    chay(3, &[30]);
}
