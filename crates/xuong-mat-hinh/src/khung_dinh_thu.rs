//! Test MAT-2.2 trên đầu giả: trực chuẩn, bất biến quay cứng 37°, khứ hồi thế giới ↔ khung.

use super::*;
use crate::gia::{cau, dau_gia};
use glam::Quat;

/// Delta giả tất định từng đỉnh, cỡ vài mm.
fn delta_gia(n: usize) -> Vec<Vec3> {
    (0..n).map(|i| {
        let x = i as f32;
        Vec3::new((x * 0.37).sin(), (x * 0.91).cos(), (x * 1.73).sin() * 0.5) * 0.004
    }).collect()
}

#[test]
fn truc_chuan_dau_gia() {
    let (d, t) = dau_gia();
    let k = khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len()));
    let mut lech = 0f32;
    for f in &k {
        let m = [f.t.length() - 1.0, f.b.length() - 1.0, f.n.length() - 1.0, f.t.dot(f.b), f.t.dot(f.n), f.b.dot(f.n)];
        lech = m.iter().fold(lech, |a, x| a.max(x.abs()));
        // Thuận tay phải: t × b = n.
        lech = lech.max((f.t.cross(f.b) - f.n).abs().max_element());
    }
    println!("đầu giả {} đỉnh: lệch trực chuẩn max {lech:.2e}", d.len());
    assert!(lech < 1e-5);
}

#[test]
fn bat_bien_quay_37() {
    let (d, t) = dau_gia();
    let ke = Ke::tu_tam(&t, d.len());
    let k = khung_dinh(&d, &t, &ke);
    let delta = delta_gia(d.len());
    let chi_so: Vec<u32> = (0..d.len() as u32).collect();
    let goc = delta_ra_khung(&k, &chi_so, &delta).unwrap_or_default();
    let mut lech = 0f32;
    let truc = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(1.0, 2.0, -0.5), Vec3::new(-0.3, 0.2, 0.9)];
    for a in truc {
        let q = Quat::from_axis_angle(a.normalize(), 37f32.to_radians());
        let d2: Vec<Vec3> = d.iter().map(|p| q * *p + Vec3::new(0.1, 1.6, -0.02)).collect();
        let k2 = khung_dinh(&d2, &t, &ke);
        let quay: Vec<Vec3> = delta.iter().map(|v| q * *v).collect();
        let moi = delta_ra_khung(&k2, &chi_so, &quay).unwrap_or_default();
        assert_eq!(moi.len(), goc.len());
        for (x, y) in goc.iter().zip(&moi) {
            lech = (0..3).fold(lech, |m, c| m.max((x[c] - y[c]).abs()));
        }
    }
    println!("bất biến quay 37° (5 trục + tịnh tiến): lệch max {lech:.2e} m");
    assert!(lech < 1e-6);
}

#[test]
fn khu_hoi_va_loi() {
    let (d, t) = dau_gia();
    let k = khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len()));
    let delta = delta_gia(d.len());
    let chi_so: Vec<u32> = (0..d.len() as u32).rev().step_by(3).collect();
    let con: Vec<Vec3> = chi_so.iter().map(|&i| delta[i as usize]).collect();
    let kh = delta_ra_khung(&k, &chi_so, &con).unwrap_or_default();
    let ve = delta_vao_the_gioi(&k, &chi_so, &kh).unwrap_or_default();
    assert_eq!(ve.len(), con.len());
    let lech = con.iter().zip(&ve).fold(0f32, |m, (a, b)| m.max((*a - *b).abs().max_element()));
    println!("khứ hồi thế giới → khung → thế giới: lệch max {lech:.2e} m");
    assert!(lech < 1e-6);
    assert!(delta_ra_khung(&k, &[0, 1], &[Vec3::X]).is_err());
    assert!(delta_vao_the_gioi(&k, &[d.len() as u32], &[[0.0; 3]]).is_err());
    assert_eq!(delta_ra_khung(&k, &[], &[]), Ok(vec![]));
}

#[test]
fn dinh_le_va_cau_cu() {
    // Đỉnh lẻ (không tam giác, không láng giềng) vẫn có khung trực chuẩn.
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z * 5.0];
    let t = vec![[0u32, 1, 2]];
    let k = khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len()));
    assert!((k[3].t.length() - 1.0).abs() < 1e-6 && k[3].t.dot(k[3].n).abs() < 1e-6);
    assert!(k[0].n.abs_diff_eq(Vec3::Z, 1e-6));
    let (d, t) = cau(Vec3::ZERO, 0.09, 12, 24);
    assert_eq!(khung_dinh(&d, &t, &Ke::tu_tam(&t, d.len())).len(), d.len());
}
