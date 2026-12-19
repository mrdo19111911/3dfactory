//! (B1–B5) DA-1.6: CoR áp dụng — công thức tự viết f64, vặn/cứng, 1 xương/đỉnh, đa luồng, Antonia nghỉ + tốc độ.

use crate::a_nhanh::bits;
use crate::chung_cor::*;
use std::f64::consts::PI;
use std::time::Instant;
use xuong_da::cor::{cor_song_song, GanCor};
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat3, DMat4, DQuat, DVec3, Quat};

pub(crate) fn cor(nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let tam = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 2);
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    cor_csr(nv.da.as_ref().unwrap(), &tam, ma, &nv.dinh, &mut ra);
    ra
}
pub(crate) fn lbs(nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    lbs_csr(nv.da.as_ref().unwrap(), ma, &nv.dinh, &mut ra);
    ra
}
pub(crate) fn ma_khop(nv: &NhanVat, xoay: DQuat) -> Vec<Mat4> {
    let j = nv.khung.xuong[1].nghi.w_axis.truncate().as_dvec3();
    let bd = DMat4::from_translation(j) * DMat4::from_quat(xoay) * DMat4::from_translation(-j);
    let tg: Vec<DMat4> = nv.khung.xuong.iter().enumerate().map(|(i, x)| if i == 0 { x.nghi.as_dmat4() } else { bd * x.nghi.as_dmat4() }).collect();
    gia::ma_tran_da_tu(&nv.khung, &tg)
}

/// CoR viết lại độc lập bằng f64 thuần: q = norm(Σ s·w·q_j), v' = q(v−c) + (Σ w M_j)·c.
fn cor_f64(nv: &NhanVat, ma: &[Mat4], tam: &TamXoay) -> Vec<DVec3> {
    let da = nv.da.as_ref().unwrap();
    let quat = |m: &Mat4| DQuat::from_mat3(&DMat3::from_cols(m.x_axis.truncate().as_dvec3(), m.y_axis.truncate().as_dvec3(), m.z_axis.truncate().as_dvec3()));
    (0..nv.dinh.len())
        .map(|i| {
            let (xs, ws) = da.hang(i);
            let v = nv.dinh[i].as_dvec3();
            let c = tam.tam[i].as_dvec3();
            let troi = xs.iter().zip(ws).fold((0usize, -1.0f32), |b, (&x, &w)| if w > b.1 { (x as usize, w) } else { b }).0;
            let qt = quat(&ma[troi]);
            let (mut qs, mut lc) = ([0.0f64; 4], DVec3::ZERO);
            for (&x, &w) in xs.iter().zip(ws) {
                let m = ma[x as usize].as_dmat4();
                lc += m.transform_point3(c) * w as f64;
                let q = quat(&ma[x as usize]);
                let s = if q.dot(qt) >= 0.0 { 1.0 } else { -1.0 };
                for (a, b) in qs.iter_mut().zip([q.x, q.y, q.z, q.w]) {
                    *a += s * w as f64 * b;
                }
            }
            let r = DQuat::from_xyzw(qs[0], qs[1], qs[2], qs[3]).normalize();
            r * (v - c) + lc
        })
        .collect()
}

fn lech_f64(a: &[Vec3], b: &[DVec3]) -> f64 {
    a.iter().zip(b).map(|(p, q)| (p.as_dvec3() - *q).length()).fold(0.0, f64::max)
}

/// (B1) CoR Rust = công thức Le&Hodgins tự viết f64 (≤ 2e-6 m) trên ống gập/vặn; in LBS để so.
#[test]
fn b1_cong_thuc_tu_viet() {
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let tam = tinh_tam_nhanh(&nv, SIGMA_MAC_DINH, 1);
        for (ten, q) in [("gập z 120", DQuat::from_rotation_z(2.0 * PI / 3.0)), ("vặn x 180", DQuat::from_rotation_x(PI)), ("vặn x 100", DQuat::from_rotation_x(1.75)), ("gập y 70", DQuat::from_rotation_y(1.2))] {
            let ma = ma_khop(&nv, q);
            let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
            cor_csr(nv.da.as_ref().unwrap(), &tam, &ma, &nv.dinh, &mut ra);
            let l = lech_f64(&ra, &cor_f64(&nv, &ma, &tam));
            println!("{} {ten}: CoR − công thức f64 = {l:e} m", nv.ten);
            assert!(l <= 2e-6, "{} {ten}: {l:e}", nv.ten);
        }
    }
}

/// (B2) Vặn 180° giữ bán kính (CoR ≥ 0,98, LBS thấp hơn nhiều); mọi xương cùng một biến đổi cứng → CoR = LBS = M·v.
#[test]
fn b2_van_va_cung() {
    let nv = gia::ong_2_xuong();
    let r = |ra: &[Vec3]| ra.iter().map(|p| Vec3::new(0.0, p.y - gia::CAO, p.z).length() / gia::BAN_KINH).fold(f32::INFINITY, f32::min);
    for g in [60.0, 120.0, 180.0] {
        let ma = ma_khop(&nv, DQuat::from_rotation_x(g * PI / 180.0));
        println!("vặn {g}°: r_min CoR {:.4} LBS {:.4}", r(&cor(&nv, &ma)), r(&lbs(&nv, &ma)));
        if g == 180.0 {
            assert!(r(&cor(&nv, &ma)) >= 0.98 && r(&lbs(&nv, &ma)) < 0.5);
        }
    }
    let m = Mat4::from_rotation_translation(Quat::from_euler(glam::EulerRot::XYZ, 0.7, -1.1, 0.3), Vec3::new(0.3, -0.2, 0.5));
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let ma = vec![m; nv.khung.so_xuong()];
        let ra = cor(&nv, &ma);
        let l = ra.iter().zip(&nv.dinh).map(|(a, v)| (*a - m.transform_point3(*v)).length()).fold(0.0, f32::max);
        println!("{} biến đổi cứng chung: |CoR − M·v| = {l:e}", nv.ten);
        assert!(l <= 1e-5);
    }
}

/// (B3) 1 xương/đỉnh: CoR = LBS (bit); nghỉ đứng yên; ống 3 xương nhiều hạt.
#[test]
fn b3_mot_xuong_lbs_nghi() {
    let mut khac = 0;
    for n in [1usize, 2, 3, 5] {
        let nv = gia::ong_cung(n);
        for h in 0..30u64 {
            let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(n, 100 + h));
            khac += cor(&nv, &ma).iter().zip(lbs(&nv, &ma)).filter(|(a, b)| bits(**a) != bits(*b)).count();
        }
    }
    println!("1 xương/đỉnh: {khac} đỉnh khác bit LBS");
    assert_eq!(khac, 0);
    let nv = gia::ong_3_xuong();
    let tg: Vec<DMat4> = nv.khung.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
    let l = lech(&cor(&nv, &gia::ma_tran_da_tu(&nv.khung, &tg)), &nv.dinh);
    println!("nghỉ: lệch {l:e}");
    assert!(l <= 1e-6);
}

/// (B4) Đa luồng trùng bit: lưới 66k đỉnh (đủ chia luồng thật), tâm thật. Nặng ở debug → release.
#[test]
#[ignore = "nặng ở debug (lưới 66k đỉnh), chạy tay: --release -- --ignored"]
fn b4_da_luong_bit_tam_that() {
    let nv = luoi_ngau(257, 16, 9);
    let mut g = GanCor { so_luong: 8, ..Default::default() };
    g.chuan_bi(&nv);
    let ma = gia::ma_tran_da_tu(&gia::khung_ong(16), &gia::bien_doi_cung(16, 77));
    let da = nv.da.as_ref().unwrap();
    let mut mot = vec![Vec3::ZERO; nv.dinh.len()];
    cor_csr(da, &g.tam, &ma, &nv.dinh, &mut mot);
    for sl in [2usize, 3, 8] {
        let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
        cor_song_song(da, &g.tam, &ma, &nv.dinh, &mut ra, sl);
        assert!(ra.iter().zip(&mot).all(|(a, b)| bits(*a) == bits(*b)), "{sl} luồng");
    }
}

/// (B5, release) Antonia: nghỉ đứng yên + ms/khung 17 tư thế (1 luồng).
#[test]
#[ignore = "bản release: Antonia nghỉ + ms/khung 17 tư thế; chạy tay bằng --ignored"]
fn b5_antonia_nghi_va_toc_do() {
    let mut ca = Vec::new();
    ca.extend(antonia_54().map(|(nv, _, m)| (nv, m)));
    ca.extend(antonia_phu().map(|a| (a.nv, a.ma_tran_da)));
    for (nv, ma) in ca {
        let tam = tinh_tam_nhanh(&nv, SIGMA_MAC_DINH, 8);
        let da = nv.da.as_ref().unwrap();
        let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
        let id = vec![Mat4::IDENTITY; ma[0].len()];
        cor_csr(da, &tam, &id, &nv.dinh, &mut ra);
        println!("{} nghỉ: lệch {:e}", nv.ten, lech(&ra, &nv.dinh));
        assert!(lech(&ra, &nv.dinh) <= 1e-6);
        let t = Instant::now();
        for _ in 0..10 {
            for m in &ma {
                cor_csr(da, &tam, m, &nv.dinh, &mut ra);
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1e3 / (10 * ma.len()) as f64;
        println!("{}: CoR {ms:.3} ms/khung", nv.ten);
        assert!(ms <= 3.0);
    }
}
