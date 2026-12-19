//! TOC-2.5: đồng hồ bước cố định.

use xuong_lo_xo::dong_ho::TRAN_BUOC;
use xuong_lo_xo::kieu::{DongHo, DT_CHUAN};

/// Chạy `so_khung` khung, mỗi khung `dt_that`; trả (tổng bước, dãy bước từng khung).
fn chay(d: &mut DongHo, dt_that: f32, so_khung: usize) -> (u64, Vec<u32>) {
    let day: Vec<u32> = (0..so_khung).map(|_| d.so_buoc(dt_that)).collect();
    (day.iter().map(|&n| n as u64).sum(), day)
}

#[test]
fn mot_giay_ra_dung_60_buoc() {
    for fps in [30u32, 60, 144] {
        let mut d = DongHo::default();
        let (tong, day) = chay(&mut d, 1.0 / fps as f32, fps as usize);
        println!("{fps} fps: {tong} bước, dư {:e} s", d.du());
        assert_eq!(tong, 60, "{fps} fps");
        assert!(d.du() >= 0.0 && d.du() < 1e-5);
        if fps == 144 {
            assert!(day.iter().filter(|&&n| n == 0).count() > 0, "144 fps phải có khung 0 bước");
            assert!(day.iter().all(|&n| n <= 1));
        }
        if fps == 30 {
            assert!(day.iter().all(|&n| n == 2));
        }
    }
}

#[test]
fn du_giu_dung() {
    let mut d = DongHo::default();
    assert_eq!(d.so_buoc(0.01), 0);
    assert!((d.du() - 0.01).abs() < 1e-7);
    assert_eq!(d.so_buoc(0.01), 1);
    assert!((d.du() - (0.02 - DT_CHUAN)).abs() < 1e-6);
}

#[test]
fn chay_lau_khong_troi() {
    let mut d = DongHo::default();
    let (tong, _) = chay(&mut d, 1.0 / 144.0, 144 * 3600);
    println!("3600 s @144 fps: {tong} bước");
    assert!(tong.abs_diff(216_000) <= 1);
    assert!(d.du() >= 0.0 && d.du() < DT_CHUAN);
}

#[test]
fn dt_khong_hop_le_khong_doi_du() {
    let mut d = DongHo::default();
    d.so_buoc(0.005);
    let du = d.du();
    for x in [-0.1f32, 0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(d.so_buoc(x), 0);
        assert_eq!(d.du(), du);
    }
}

#[test]
fn dt_rat_lon_bi_chan_tran() {
    let mut d = DongHo::default();
    assert_eq!(d.so_buoc(1.0), TRAN_BUOC);
    assert!(d.du() >= 0.0 && d.du() < DT_CHUAN);
    assert_eq!(d.so_buoc(1e30), TRAN_BUOC);
    assert!(d.du() >= 0.0 && d.du() < DT_CHUAN);
    assert_eq!(d.so_buoc(f32::MAX), TRAN_BUOC);
    assert!(d.du().is_finite());
}

#[test]
fn xac_dinh() {
    let day_dt: Vec<f32> = (0..500).map(|i| 0.003 + 0.002 * ((i * 7919 % 31) as f32)).collect();
    let mut a = DongHo::default();
    let mut b = DongHo::default();
    let ra_a: Vec<u32> = day_dt.iter().map(|&x| a.so_buoc(x)).collect();
    let ra_b: Vec<u32> = day_dt.iter().map(|&x| b.so_buoc(x)).collect();
    assert_eq!(ra_a, ra_b);
    assert_eq!(a, b);
}

#[test]
fn moi_dt_sai_dung_chuan() {
    assert_eq!(DongHo::moi(-1.0).dt, DT_CHUAN);
    assert_eq!(DongHo::moi(f32::NAN).dt, DT_CHUAN);
    assert_eq!(DongHo::moi(0.01).dt, 0.01);
}
