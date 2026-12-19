//! VAI-2.5: bám áo vào thân rồi áp lại khi thân biến dạng (phép cứng, 10 thanh trượt giả ±1).

use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Quat, Vec3};
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::bam_truot::{ap_bam, ap_bam_pt, bam, bam_luoi_dem};
use xuong_vai::gia;

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max)
}

#[test]
fn luc_nghi_dung_lai_dung_dinh_goc() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let (ax, xap_xi) = bam_luoi_dem(&ao.dinh, &t.dinh, &t.tam).unwrap();
    let e = lech_max(&ap_bam(&ax, &t.dinh, &t.tam), &ao.dinh);
    println!("lúc nghỉ: lệch {e:.2e} m, {xap_xi} đỉnh xấp xỉ");
    assert_eq!(xap_xi, 0);
    assert!(e < 1e-6);
}

#[test]
fn than_bien_doi_cung_ao_di_theo() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let ax = bam(&ao, &t.mac());
    let q = Quat::from_axis_angle(Vec3::new(0.3, 1.0, 0.2).normalize(), 0.7);
    let dich = Vec3::new(0.1, -0.2, 0.3);
    let f = |p: Vec3| q * p + dich;
    let than_moi: Vec<Vec3> = t.dinh.iter().map(|&p| f(p)).collect();
    let mong: Vec<Vec3> = ao.dinh.iter().map(|&p| f(p)).collect();
    let e = lech_max(&ap_bam(&ax, &than_moi, &t.tam), &mong);
    println!("phép cứng: lệch max {e:.2e} m");
    assert!(e < 1e-5);
}

/// Thanh trượt giả k (0..10) giá trị s: co/nở bán kính thân r → r·(1 + 0.15·s·f_k(y, θ)).
fn truot(p: Vec3, k: usize, s: f32) -> Vec3 {
    let g = |y: f32, c: f32, w: f32| (-((y - c) / w).powi(2)).exp();
    let th = p.x.atan2(p.z);
    let f = if k < 5 { g(p.y, 1.0 + 0.1 * k as f32, 0.08) } else { (((k - 4) as f32) * th).cos() * g(p.y, 1.2, 0.2) };
    let he = 1.0 + 0.15 * s * f;
    Vec3::new(p.x * he, p.y, p.z * he)
}

fn trung_vi(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

#[test]
fn muoi_thanh_truot_giu_khoang_ho() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let ax = bam(&ao, &t.mac());
    let kc0 = KcLuoi::moi(&t.dinh, &t.tam);
    let tv0 = trung_vi(ao.dinh.iter().map(|&p| kc0.kc(p).0).collect());
    let (mut doi_max, mut xuyen_max) = (0.0f32, 0.0f32);
    for k in 0..10 {
        for s in [-1.0, 1.0] {
            let than_moi: Vec<Vec3> = t.dinh.iter().map(|&p| truot(p, k, s)).collect();
            let ao_moi = ap_bam(&ax, &than_moi, &t.tam);
            let kc = KcLuoi::moi(&than_moi, &t.tam);
            let d: Vec<f32> = ao_moi.iter().map(|&p| kc.kc(p).0).collect();
            let so_xuyen = d.iter().filter(|&&x| x < -0.001).count();
            assert_eq!(so_xuyen, 0, "thanh {k} = {s}: {so_xuyen} đỉnh xuyên > 1 mm");
            xuyen_max = xuyen_max.max(-d.iter().copied().fold(f32::MAX, f32::min));
            doi_max = doi_max.max((trung_vi(d) - tv0).abs());
        }
    }
    println!("10 thanh trượt ±1: kc trung vị nghỉ {:.3} mm, đổi max {:.3} mm, kc nhỏ nhất {:.3} mm", tv0 * 1e3, doi_max * 1e3, -xuyen_max * 1e3);
    assert!(doi_max < 0.001);
}

#[test]
fn lap_lai_tung_bit() {
    let (t, vay) = (gia::than_tru(), gia::vay_non());
    let chay = || {
        let ax = bam(&vay, &t.mac());
        let p = ap_bam(&ax, &t.dinh, &t.tam);
        let mut v: Vec<f32> = p.iter().flat_map(|x| x.to_array()).collect();
        v.extend(ax.cao.iter());
        v.extend(ax.bary.iter().flat_map(|x| x.to_array()));
        (bam_f32(&v), ax.tam_than)
    };
    assert_eq!(chay(), chay());
}

#[test]
fn dau_vao_hong_tra_loi() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let mut d = ao.dinh.clone();
    d[3].y = f32::INFINITY;
    assert!(bam_luoi_dem(&d, &t.dinh, &t.tam).is_err());
    assert!(bam_luoi_dem(&ao.dinh, &vec![Vec3::ONE; t.dinh.len()], &t.tam).is_err());
    assert!(bam_luoi_dem(&ao.dinh, &t.dinh, &[[0, 1, 99_999]]).is_err());
    // Thân mới có NaN → đỉnh áo ra NaN và được đếm, không bị che.
    let (ax, _) = bam_luoi_dem(&ao.dinh, &t.dinh, &t.tam).unwrap();
    let mut than = t.dinh.clone();
    than.iter_mut().for_each(|p| p.x = f32::NAN);
    let mut pt = Vec::new();
    phap_tuyen(&than, &t.tam, &mut pt);
    let mut ra = vec![Vec3::ZERO; ao.dinh.len()];
    assert_eq!(ap_bam_pt(&ax, &than, &t.tam, &pt, &mut ra) as usize, ao.dinh.len());
}

/// Đo tốc độ: `cargo test -p xuong-vai --release --test bam_truot -- --ignored --nocapture`.
#[test]
#[ignore = "đo tốc độ: chạy tay --release -- --ignored --nocapture"]
fn toc_do_release() {
    let (dinh, tam) = xuong_va_cham::gia::luoi_than_kin_gia();
    for (vong, tang) in [(250usize, 200usize), (100, 200)] {
        let (ao, _) = gia::ong(0.145, 0.145, 0.95, 1.45, vong, tang);
        let t0 = Instant::now();
        let (ax, xx) = bam_luoi_dem(&ao, &dinh, &tam).unwrap();
        let t_bam = t0.elapsed().as_secs_f64() * 1e3;
        let mut pt = Vec::new();
        let mut ra = vec![Vec3::ZERO; ao.len()];
        let lan = 200;
        let t1 = Instant::now();
        for _ in 0..lan {
            phap_tuyen(&dinh, &tam, &mut pt);
            ap_bam_pt(&ax, &dinh, &tam, &pt, &mut ra);
        }
        let t_ap = t1.elapsed().as_secs_f64() * 1e3 / lan as f64;
        let t2 = Instant::now();
        for _ in 0..lan {
            ap_bam_pt(&ax, &dinh, &tam, &pt, &mut ra);
        }
        let t_ap0 = t2.elapsed().as_secs_f64() * 1e3 / lan as f64;
        println!(
            "{} đỉnh áo × {} tam giác thân: bám {t_bam:.1} ms ({xx} xấp xỉ, lệch nghỉ {:.1e}); áp {t_ap:.3} ms/lần kể cả pháp tuyến thân, {t_ap0:.3} ms chỉ áp",
            ao.len(), tam.len(), lech_max(&ra, &ao)
        );
    }
}
