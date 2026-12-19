//! DA-4.1: Cholesky tự viết, RBF Gauss nội suy đúng mẫu ≤ 1e-9, kích = góc lắc không đổi khi chỉ vặn.
//! Chạy: `cargo test -p xuong-hinh-sua --test kich_rbf`.

use xuong_hinh_sua::gia::{ma_tran_gap, nv_gia, tam_gia, xuong};
use xuong_hinh_sua::kich::{do_lon, kich_mot, khop_lai, tach_lac_van};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::rbf::{cholesky, giai_cholesky};
use xuong_kieu::kieu::{DQuat, DVec3};

#[test]
fn cholesky_giai_dung() {
    // A = Bᵀ·B + I (xác định dương), x đã biết.
    let n = 7;
    let b: Vec<f64> = (0..n * n).map(|k| ((k * 37 % 11) as f64 - 5.0) / 3.0).collect();
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            a[i * n + j] = (0..n).map(|k| b[k * n + i] * b[k * n + j]).sum::<f64>() + if i == j { 1.0 } else { 0.0 };
        }
    }
    let x: Vec<f64> = (0..n).map(|i| i as f64 - 2.5).collect();
    let mut y: Vec<f64> = (0..n).map(|i| (0..n).map(|j| a[i * n + j] * x[j]).sum()).collect();
    let mut l = a.clone();
    cholesky(&mut l, n).unwrap();
    giai_cholesky(&l, n, &mut y);
    let lech = x.iter().zip(&y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
    println!("DO cholesky_lech={lech:e}");
    assert!(lech <= 1e-12, "{lech}");
    let mut kxd = vec![1.0, 2.0, 2.0, 1.0];
    assert!(cholesky(&mut kxd, 2).is_err(), "ma trận không xác định dương phải báo lỗi");
}

#[test]
fn rbf_noi_suy_dung_mau() {
    let mut lech_max = 0.0f64;
    for n in [1usize, 3, 8, 17, 31] {
        let tam = tam_gia(n);
        let r = Rbf::dung(tam.clone(), None).unwrap();
        let mut w = vec![0.0; n];
        for (k, x) in tam.iter().enumerate() {
            r.trong_so(x, &mut w);
            for (i, wi) in w.iter().enumerate() {
                let dung = if k == i + 1 { 1.0 } else { 0.0 };
                lech_max = lech_max.max((wi - dung).abs());
            }
        }
    }
    println!("DO rbf_lech_mau={lech_max:e}");
    assert!(lech_max <= 1e-9, "{lech_max}");
    assert!(Rbf::dung(tam_gia(TOI_DA_TAM), None).is_err(), "quá TOI_DA_TAM tâm phải báo lỗi");
    assert!(Rbf::dung(vec![[0.0; 3], [0.5, 0.0, 0.0], [0.5, 0.0, 0.0]], None).is_err(), "tâm trùng phải báo lỗi");
}

#[test]
fn tach_lac_van_dung() {
    let truc = DVec3::new(0.3, 0.9, -0.2).normalize();
    let lac = DQuat::from_axis_angle(truc.any_orthonormal_vector(), 0.8);
    for g in [-2.5f64, -0.7, 0.0, 0.4, 1.9, 3.0] {
        let q = lac * DQuat::from_axis_angle(truc, g);
        let (l, v) = tach_lac_van(q, truc);
        assert!((l * v).dot(q).abs() > 1.0 - 1e-12, "lắc·vặn = q");
        assert!((l - lac).length() < 1e-12, "vặn {g}: lắc lệch {}", (l - lac).length());
    }
}

#[test]
fn kich_khong_doi_khi_chi_van() {
    let nv = nv_gia();
    let kh = khop_lai(&nv.khung).into_iter().find(|k| k.xuong == xuong(&nv, "cang_tay")).unwrap();
    let mut lech = 0.0f64;
    for gap in [0.0, 30.0, 75.0, 120.0, 150.0] {
        let x0 = kich_mot(&ma_tran_gap(&nv, gap, 0.0), &kh);
        assert!((do_lon(&x0) - gap.to_radians()).abs() < 1e-5, "gập {gap}: |kích| {}", do_lon(&x0));
        for van in [-170.0, -90.0, -20.0, 45.0, 90.0, 179.0] {
            let x = kich_mot(&ma_tran_gap(&nv, gap, van), &kh);
            lech = lech.max((0..3).map(|i| (x[i] - x0[i]).abs()).fold(0.0, f64::max));
        }
    }
    println!("DO kich_lech_khi_van_rad={lech:e}");
    assert!(lech <= 1e-5, "{lech}");
}
