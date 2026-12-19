use super::*;

/// Dải lưới m×2 hàng (chuỗi tam giác) dọc trục x.
fn dai_luoi(m: u32) -> (usize, Vec<[u32; 3]>) {
    (2 * m as usize, (0..m - 1).flat_map(|i| [[i, i + 1, m + i + 1], [i, m + i + 1, m + i]]).collect())
}

fn ca(m: u32) -> (LapLuoi, Vec<bool>, Vec<Vec3>) {
    let (n, t) = dai_luoi(m);
    let l = LapLuoi::moi(n, &t, None);
    let (mut rang, mut delta, m) = (vec![false; n], vec![Vec3::ZERO; n], m as usize);
    for (i, v) in [(0, 0.09 * Vec3::Z), (m, 0.09 * Vec3::Z), (m - 1, 0.01 * Vec3::X), (2 * m - 1, 0.01 * Vec3::X)] {
        (rang[i], delta[i]) = (true, v);
    }
    (l, rang, delta)
}

#[test]
fn hoi_tu_phan_du_nho_ca_co_trong_so() {
    let m = 20;
    let (mut l, rang, delta) = ca(m);
    for lan in 0..2 {
        if lan == 1 {
            l.dat_trong_so(|a, b| 1.0 + ((a * 7 + b) % 5) as f32);
        }
        let ts = ThamSoLap { kappa: 1e4, vong_cg: 200, sai_so: 1e-20 };
        let mut d = vec![Vec3::ZERO; l.n];
        let v = giai_man(&l, &rang, &delta, &ts, &mut d, &mut NhoLap::default());
        assert!(v > 0 && v < 200, "vong {v}");
        let (x, mut y): (Vec<DVec3>, _) = (d.iter().map(|p| p.as_dvec3()).collect(), vec![DVec3::ZERO; l.n]);
        nhan(&l, &rang.iter().map(|&r| if r { 1e4 } else { 0.0 }).collect::<Vec<_>>(), &x, &mut y);
        for i in 0..l.n {
            let b = if rang[i] { delta[i].as_dvec3() * 1e4 } else { DVec3::ZERO };
            assert!((y[i] - b).length() < 1e-2, "{lan} {i}: {:?} vs {b:?}", y[i]);
        }
        // Nghiệm trơn: đầu ràng gần đúng δ, giữa nằm giữa hai đầu.
        assert!((d[0] - delta[0]).length() < 1e-4 && d[m as usize / 2].z > 0.0 && d[m as usize / 2].z < 0.09);
    }
}

#[test]
fn tat_dinh_tung_bit() {
    let (l, rang, delta) = ca(30);
    let (ts, mut a, mut b) = (ThamSoLap::default(), vec![Vec3::ZERO; l.n], vec![Vec3::ZERO; l.n]);
    let va = giai_man(&l, &rang, &delta, &ts, &mut a, &mut NhoLap::default());
    let vb = giai_man(&l, &rang, &delta, &ts, &mut b, &mut NhoLap::default());
    assert_eq!(va, vb);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits)));
}

#[test]
fn khoi_dong_am_giam_so_vong() {
    let (l, rang, mut delta) = ca(60);
    let ts = ThamSoLap { kappa: 100.0, vong_cg: 500, sai_so: 1e-10 };
    let (mut d, mut nho) = (vec![Vec3::ZERO; l.n], NhoLap::default());
    let lanh = giai_man(&l, &rang, &delta, &ts, &mut d, &mut nho);
    delta.iter_mut().for_each(|x| *x *= 1.01);
    let am = giai_man(&l, &rang, &delta, &ts, &mut d, &mut nho);
    assert!(am < lanh, "am {am} lanh {lanh}");
}

#[test]
fn dinh_trung_dung_chung_dai_dien_va_khong_rang_tra_0() {
    // Hai tam giác rời nối qua cặp đỉnh trùng (2 ≡ 3).
    let l = LapLuoi::moi(6, &[[0u32, 1, 2], [3, 4, 5]], Some(&[0u32, 1, 2, 2, 4, 5]));
    let (mut rang, mut delta, mut d) = (vec![false; 6], vec![Vec3::ZERO; 6], vec![Vec3::ZERO; 6]);
    (rang[0], delta[0]) = (true, Vec3::X);
    giai_man(&l, &rang, &delta, &ThamSoLap { kappa: 1e4, vong_cg: 100, sai_so: 1e-16 }, &mut d, &mut NhoLap::default());
    assert_eq!(d[2], d[3]);
    assert!((d[5].x - 1.0).abs() < 1e-3, "{:?}", d[5]);
    let mut e = vec![Vec3::ONE; 6];
    assert_eq!(giai_man(&l, &vec![false; 6], &delta, &ThamSoLap::default(), &mut e, &mut NhoLap::default()), 0);
    assert!(e.iter().all(|x| *x == Vec3::ZERO));
}
