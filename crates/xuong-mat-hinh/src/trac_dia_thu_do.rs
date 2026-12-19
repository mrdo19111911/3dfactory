//! Test MAT-2.1 vòng 2: đa nguồn, cube-sphere (2 kiểu đường chéo), nguồn ngẫu nhiên, cặp gần cực.
//! Mọi lưới nằm trên cầu đơn vị; đích so với cung lớn tới nguồn GẦN NHẤT.

use super::*;
use crate::gia::cau;
use std::collections::HashMap;

/// Cube-sphere n×n ô mỗi mặt (6n² + 2 đỉnh), chiếu lên cầu đơn vị. `xen_ke`: đường chéo xen kẽ hay cùng chiều.
pub fn cau_khoi(n: usize, xen_ke: bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, mut t, mut so) = (Vec::new(), Vec::new(), HashMap::new());
    let mut lay = |p: [i32; 3], d: &mut Vec<Vec3>| -> u32 {
        *so.entry(p).or_insert_with(|| {
            let v = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) * (2.0 / n as f32) - Vec3::ONE;
            d.push(v.normalize());
            (d.len() - 1) as u32
        })
    };
    let ni = n as i32;
    for truc in 0..3 {
        for mat in [0, ni] {
            let diem = |a: i32, b: i32| {
                let mut p = [0; 3];
                (p[truc], p[(truc + 1) % 3], p[(truc + 2) % 3]) = (mat, a, b);
                p
            };
            for a in 0..ni {
                for b in 0..ni {
                    let q = [diem(a, b), diem(a + 1, b), diem(a + 1, b + 1), diem(a, b + 1)].map(|p| lay(p, &mut d));
                    if xen_ke && (a + b) % 2 == 1 {
                        t.extend([[q[0], q[1], q[3]], [q[1], q[2], q[3]]]);
                    } else {
                        t.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                    }
                }
            }
        }
    }
    (d, t)
}

/// Nguồn giả ngẫu nhiên tất định (LCG).
pub fn ngau_nhien(hat: u64, so: usize, n: usize) -> Vec<u32> {
    let mut x = hat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (0..so)
        .map(|_| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % n as u64) as u32
        })
        .collect()
}

/// Sai số tương đối (max mọi cặp, max cặp ≥ 3 cạnh, hụt sâu nhất) so với cung lớn tới nguồn gần nhất.
pub fn sai_so(d: &[Vec3], t: &[[u32; 3]], nguon: &[u32]) -> (f64, f64, f64) {
    let ke = Ke::tu_tam(t, d.len());
    let canh = t.iter().map(|a| (d[a[0] as usize] - d[a[1] as usize]).length() as f64).sum::<f64>() / t.len() as f64;
    let kc = khoang_cach(d, &ke, nguon, f32::INFINITY);
    let (mut max, mut xa, mut hut) = (0f64, 0f64, 0f64);
    for (j, &g) in kc.iter().enumerate() {
        let cung = nguon.iter().map(|&s| cung_lon(d[s as usize], d[j])).fold(f64::MAX, f64::min);
        if nguon.contains(&(j as u32)) || cung < 1e-4 {
            continue;
        }
        let e = (g as f64 - cung) / cung;
        max = max.max(e.abs());
        hut = hut.min(e);
        if cung >= 3.0 * canh {
            xa = xa.max(e.abs());
        }
    }
    (max, xa, hut)
}

/// Cung lớn giữa hai điểm trên cầu đơn vị (atan2, f64: chính xác cả khi rất gần nhau).
fn cung_lon(a: Vec3, b: Vec3) -> f64 {
    let (a, b) = (a.as_dvec3().normalize(), b.as_dvec3().normalize());
    a.cross(b).length().atan2(a.dot(b))
}

/// Gộp nhiều bộ nguồn ngẫu nhiên: (max, max ≥ 3 cạnh, hụt sâu nhất).
fn gop(d: &[Vec3], t: &[[u32; 3]], bo: usize, so_nguon: usize) -> (f64, f64, f64) {
    (0..bo).fold((0.0, 0.0, 0.0), |a, b| {
        let (m, x, h) = sai_so(d, t, &ngau_nhien(b as u64 * 7919 + so_nguon as u64, so_nguon, d.len()));
        (a.0.max(m), a.1.max(x), a.2.min(h))
    })
}

fn in_ra(ten: &str, (m, x, h): (f64, f64, f64)) {
    println!("{ten}: max {:.3} %, max ≥3 cạnh {:.3} %, hụt sâu nhất {:.3} %", m * 100.0, x * 100.0, h * 100.0);
}

#[test]
fn da_nguon_khong_hut() {
    let mut loi = Vec::new();
    for (vong, doan, so) in [(40, 80, 3), (30, 60, 2), (40, 80, 2), (40, 80, 5)] {
        let (d, t) = cau(Vec3::ZERO, 1.0, vong, doan);
        let r = gop(&d, &t, 10, so);
        in_ra(&format!("cầu {vong}×{doan}, {so} nguồn"), r);
        loi.push(r.0.max(-r.2));
    }
    // Đúng cặp nguồn [0, 100] trên cầu 30×60 mà kiểm độc lập đã bắt hụt −5,05 %.
    let (d, t) = cau(Vec3::ZERO, 1.0, 30, 60);
    let r = sai_so(&d, &t, &[0, 100]);
    in_ra("cầu 30×60, nguồn [0,100]", r);
    loi.push(r.0);
    assert!(loi.iter().all(|&e| e <= 0.03), "{loi:?}");
}

#[test]
fn cau_khoi_hai_kieu_cheo() {
    let mut loi = Vec::new();
    for xen_ke in [false, true] {
        let (d, t) = cau_khoi(50, xen_ke);
        assert_eq!(d.len(), 15_002);
        for so in [1, 3] {
            let r = gop(&d, &t, 6, so);
            in_ra(&format!("cube-sphere 15002, xen kẽ {xen_ke}, {so} nguồn"), r);
            loi.push(r.0);
        }
    }
    assert!(loi.iter().all(|&e| e <= 0.03), "{loi:?}");
}

#[test]
fn cau_uv_nguon_ngau_nhien() {
    let mut loi = Vec::new();
    for (vong, doan) in [(40, 80), (80, 160), (30, 60)] {
        let (d, t) = cau(Vec3::ZERO, 1.0, vong, doan);
        let r = gop(&d, &t, 12, 1);
        in_ra(&format!("cầu UV {vong}×{doan}, 1 nguồn ngẫu nhiên"), r);
        loi.push(r.0);
        // Nguồn sát cực (vòng 1..3): cặp gần cực.
        let r = (1..=3 * doan).step_by(7).fold((0.0, 0.0, 0.0), |a: (f64, f64, f64), s| {
            let (m, x, h) = sai_so(&d, &t, &[s as u32]);
            (a.0.max(m), a.1.max(x), a.2.min(h))
        });
        in_ra(&format!("cầu UV {vong}×{doan}, nguồn sát cực"), r);
        loi.push(r.0);
    }
    assert!(loi.iter().all(|&e| e <= 0.03), "{loi:?}");
}
