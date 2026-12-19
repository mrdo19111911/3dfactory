//! Làm sạch trọng số da (VAI-3.6) trên dữ liệu giả.
use xuong_vai::kieu::{Da, Vec3};
use xuong_vai::trong_so_sach::{lam_sach, ThamSoSach};

fn da(h: &[&[(u32, f32)]]) -> Da {
    let mut d = Da { con_tro: vec![0], ..Default::default() };
    for r in h {
        r.iter().for_each(|&(x, w)| { d.xuong.push(x); d.trong_so.push(w); });
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

/// Thân: một tam giác phẳng, mọi đỉnh nghe xương 1 (0,9) + xương 2 (0,1).
fn than() -> (Vec<Vec3>, Vec<[u32; 3]>, Da) {
    let h: &[(u32, f32)] = &[(1, 0.9), (2, 0.1)];
    (vec![Vec3::ZERO, Vec3::X, Vec3::Y], vec![[0, 1, 2]], da(&[h, h, h]))
}

#[test]
fn dinh_trung_khac_trong_so_thanh_giong_nhau() {
    let (d, t, dt) = than();
    let ao = vec![Vec3::new(0.2, 0.2, 0.003), Vec3::new(0.2, 0.2, 0.0035), Vec3::new(0.7, 0.1, 0.003)];
    let a = da(&[&[(1, 0.9), (2, 0.1)], &[(1, 0.5), (2, 0.5)], &[(1, 1.0)]]);
    let r = lam_sach(&a, &ao, &[], (&d, &t, &dt), &ThamSoSach { kc_gan: 0.0, kc_mo: 0.0, ..Default::default() });
    assert_eq!(r.hang(0), r.hang(1));
    assert!((r.hang(0).1[0] - 0.7).abs() < 1e-6);
    assert_eq!(r.hang(2).1, &[1.0]);
    for i in 0..3 {
        assert!((r.hang(i).1.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }
}

#[test]
fn xuong_la_bi_chan() {
    let (d, t, dt) = than();
    let ao = vec![Vec3::new(0.3, 0.3, 0.01), Vec3::new(0.3, 0.3, 0.2)];
    // Đỉnh 0 gần thân: xương 7 (0,4) là lạ → bỏ; xương lạ nhỏ (0,03) vẫn giữ. Đỉnh 1 cách 0,2 m → không đụng.
    let a = da(&[&[(1, 0.56), (7, 0.4), (9, 0.03), (2, 0.01)], &[(1, 0.6), (7, 0.4)]]);
    let r = lam_sach(&a, &ao, &[], (&d, &t, &dt), &ThamSoSach { kc_gan: 0.0, kc_mo: 0.0, ..Default::default() });
    assert!(!r.hang(0).0.contains(&7) && r.hang(0).0.contains(&9));
    assert!((r.hang(0).1.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    assert_eq!(r.hang(1).0, &[1, 7]);
}

#[test]
fn lap_lai_tung_bit() {
    let (d, t, dt) = than();
    let ao: Vec<Vec3> = (0..50).map(|i| Vec3::new(0.01 * (i % 7) as f32, 0.001 * i as f32, 0.002)).collect();
    let rows: Vec<Vec<(u32, f32)>> = (0..50).map(|i| vec![(1, 0.6), (2 + i % 3, 0.4)]).collect();
    let a = da(&rows.iter().map(|r| r.as_slice()).collect::<Vec<_>>());
    let (x, y) = (lam_sach(&a, &ao, &[], (&d, &t, &dt), &ThamSoSach::default()), lam_sach(&a, &ao, &[], (&d, &t, &dt), &ThamSoSach::default()));
    assert_eq!(x, y);
}

#[test]
fn dinh_sat_than_lay_trong_so_than() {
    let (d, t, dt) = than();
    let ao = vec![Vec3::new(0.3, 0.3, 0.004)];
    let a = da(&[&[(5, 0.7), (6, 0.3)]]);
    let r = lam_sach(&a, &ao, &[], (&d, &t, &dt), &ThamSoSach::default());
    assert_eq!(r.hang(0).0, &[1, 2]);
    assert!((r.hang(0).1[0] - 0.9).abs() < 1e-6);
}
