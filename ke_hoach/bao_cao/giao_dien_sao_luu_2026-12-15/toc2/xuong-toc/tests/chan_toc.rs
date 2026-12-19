//! TOC-3.2: chân tóc + độ sâu. Gia: độ sâu tăng đơn điệu dọc dải, lệch so với độ sâu thật < 2 %,
//! chân = 0, đỉnh cô lập → ∞, lặp lại bit; 50k đỉnh < 200 ms (release, `#[ignore]`).
//! Dải nhiều cột (`dai_gia`): thẳng/xiên/uốn ngoài/uốn trong/không chân × 3 hướng chéo, lệch ≤ 2 %.

use std::time::Instant;
use xuong_toc::chan_toc::*;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;

fn kc_da(g: &TocGia) -> Vec<f32> {
    g.luoi.dinh.iter().map(|p| p.distance(g.tam_dau) - g.r_dau).collect()
}

const NGUONG: f32 = 0.005;

#[test]
fn chan_dung_hang_goc() {
    let g = toc_gia();
    let (chan, sau) = chan_va_do_sau(&g.luoi, &kc_da(&g), NGUONG);
    for i in 0..chan.len() {
        assert_eq!(chan[i], g.do_sau_that[i] == 0.0, "đỉnh {i}: chân sai");
        if chan[i] {
            assert_eq!(sau[i], 0.0);
        }
    }
}

#[test]
fn don_dieu_va_lech_duoi_2_phan_tram() {
    let g = toc_gia();
    let (_, sau) = chan_va_do_sau(&g.luoi, &kc_da(&g), NGUONG);
    let n = sau.len();
    // Đỉnh dải: goc + 2k + c; đi theo từng dải, từng cột.
    let mut i = 0;
    while i < n {
        let d = g.nhan_dai[i];
        let mut j = i;
        while j < n && g.nhan_dai[j] == d {
            j += 1;
        }
        for c in 0..2 {
            let cot: Vec<usize> = (i + c..j).step_by(2).collect();
            for w in cot.windows(2) {
                assert!(sau[w[1]] > sau[w[0]], "dải {d} cột {c}: không đơn điệu tại {}", w[1]);
            }
        }
        i = j;
    }
    let mut lech_max = 0.0f32;
    for i in 0..n {
        assert!(sau[i].is_finite());
        if g.do_sau_that[i] > 0.01 {
            lech_max = lech_max.max((sau[i] - g.do_sau_that[i]).abs() / g.do_sau_that[i]);
        }
    }
    println!("lệch tương đối max = {:.4} %", lech_max * 100.0);
    assert!(lech_max < 0.02, "lệch {lech_max}");
}

#[test]
fn dinh_co_lap_la_vo_cung() {
    let mut g = toc_gia();
    let n0 = g.luoi.dinh.len();
    g.luoi.dinh.push(Vec3::new(5.0, 5.0, 5.0));
    let mut chan = tim_chan(&g.luoi, &kc_da(&g), NGUONG);
    // Thành phần một đỉnh không đạt ngưỡng → tự thành chân (luật thành phần thiếu chân).
    assert!(chan[n0]);
    chan[n0] = false;
    let sau = do_sau(&g.luoi, &chan);
    assert_eq!(sau[n0], f32::INFINITY);
    assert!(sau[..n0].iter().all(|s| s.is_finite()));
}

#[test]
fn thanh_phan_thieu_chan_lay_dinh_gan_nhat() {
    let g = toc_gia();
    let mut kc = kc_da(&g);
    // Đẩy cả dải 0 ra xa da: không đỉnh nào ≤ ngưỡng → chân = 2 đỉnh hàng 0 (cùng kc nhỏ nhất).
    for i in 0..kc.len() {
        if g.nhan_dai[i] == 0 {
            kc[i] += 0.1;
        }
    }
    kc[1] = kc[0];
    let (chan, sau) = chan_va_do_sau(&g.luoi, &kc, NGUONG);
    assert!(chan[0] && chan[1]);
    let so: usize = (0..kc.len()).filter(|&i| g.nhan_dai[i] == 0 && chan[i]).count();
    assert_eq!(so, 2);
    assert!(sau.iter().all(|s| s.is_finite()));
}

#[test]
fn lap_lai_bit() {
    let g = toc_gia();
    let kc = kc_da(&g);
    let (c1, s1) = chan_va_do_sau(&g.luoi, &kc, NGUONG);
    let (c2, s2) = chan_va_do_sau(&g.luoi, &kc, NGUONG);
    assert_eq!(c1, c2);
    let b = |s: &[f32]| s.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(b(&s1), b(&s2));
}

#[test]
#[ignore = "đo tốc độ 50k đỉnh: chạy tay --release -- --ignored"]
fn do_toc_do_50k_dinh() {
    let g = toc_gia_voi(2600, 7);
    let n = g.luoi.dinh.len();
    assert!(n >= 50_000, "chỉ {n} đỉnh");
    let kc = kc_da(&g);
    let _ = chan_va_do_sau(&g.luoi, &kc, NGUONG);
    let t = Instant::now();
    let (chan, sau) = chan_va_do_sau(&g.luoi, &kc, NGUONG);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("{n} đỉnh: {ms:.2} ms");
    assert!(chan.iter().any(|&c| c) && sau.iter().all(|s| s.is_finite()));
    assert!(ms < 200.0, "{ms} ms");
}

fn ts(dang: DangDai, so_cot: usize, rong: f32, lech: f32, nhac: f32) -> ThongSoDai {
    ThongSoDai { dang, so_cot, rong, so_hang: 12, buoc: 0.02, lech_chan: lech, cheo: HuongCheo::Xuoi, nhac_len: nhac }
}

#[test]
fn bang_lech_dai_nhieu_cot() {
    let ca = [
        ("thang 4c 3cm", ts(DangDai::Thang, 4, 0.03, 0.0, 0.0)),
        ("xien 2mm 5c 5cm", ts(DangDai::Thang, 5, 0.05, 0.002, 0.0)),
        ("xien 10mm 4c 3cm", ts(DangDai::Thang, 4, 0.03, 0.010, 0.0)),
        ("xien 10mm 3c 1cm", ts(DangDai::Thang, 3, 0.01, 0.010, 0.0)),
        ("uon ngoai r8 4c 3cm", ts(DangDai::UonNgoai(0.08), 4, 0.03, 0.0, 0.0)),
        ("uon trong R10 5c 5cm", ts(DangDai::UonTrong(0.1), 5, 0.05, 0.0, 0.0)),
        ("uon trong R10 3c 1cm", ts(DangDai::UonTrong(0.1), 3, 0.01, 0.0, 0.0)),
        ("uon trong R10 4c 3cm xien 2mm", ts(DangDai::UonTrong(0.1), 4, 0.03, 0.002, 0.0)),
        ("khong chan, uon ngoai 4c 3cm", ts(DangDai::UonNgoai(0.08), 4, 0.03, 0.0, 0.02)),
    ];
    let (mut te_nhat, mut khong_dd) = (0.0f32, Vec::new());
    println!("{:<32} {:>8} {:>8} {:>8}  (lệch max %, độ sâu thật > 1 cm)", "dải", "xuoi", "nguoc", "xen_ke");
    for (ten, t0) in ca {
        let mut dong = Vec::new();
        for cheo in [HuongCheo::Xuoi, HuongCheo::Nguoc, HuongCheo::XenKe] {
            let g = dai_gia(&ThongSoDai { cheo, ..t0 });
            let (chan, sau) = chan_va_do_sau(&g.luoi, &g.kc_da, NGUONG);
            let nc = t0.so_cot;
            for i in 0..sau.len() {
                assert_eq!(chan[i], i < nc, "{ten} {cheo:?}: chân sai tại {i}");
                assert!(!chan[i] || sau[i] == 0.0);
                assert!(sau[i].is_finite());
                if i >= nc && sau[i] <= sau[i - nc] {
                    khong_dd.push(format!("{ten} {cheo:?} @{i}"));
                }
            }
            let lech = (0..sau.len())
                .filter(|&i| g.do_sau_that[i] > 0.01)
                .map(|i| (sau[i] - g.do_sau_that[i]).abs() / g.do_sau_that[i])
                .fold(0.0f32, f32::max);
            te_nhat = te_nhat.max(lech);
            dong.push(format!("{:>8.3}", lech * 100.0));
        }
        println!("{ten:<32} {}", dong.join(" "));
    }
    assert!(khong_dd.is_empty(), "không đơn điệu: {khong_dd:?}");
    assert!(te_nhat <= 0.02, "lệch max {:.3} %", te_nhat * 100.0);
}

#[test]
fn luoi_xau_khong_nan_khong_panic() {
    // Dải thật: đỉnh tách theo seam (trùng vị trí), tam giác suy biến, đỉnh NaN, cạnh trùng ≥ 3 tam giác.
    let mut g = dai_gia(&ts(DangDai::UonTrong(0.1), 4, 0.03, 0.002, 0.0));
    let n = g.luoi.dinh.len() as u32;
    let p = g.luoi.dinh[9];
    g.luoi.dinh.extend([p, Vec3::NAN, p + Vec3::X * 1e-9]);
    g.kc_da.extend([0.03, f32::NAN, 0.03]);
    g.luoi.tam.extend([[9, 9, 10], [n, 13, 14], [n + 1, 5, 6], [5, 6, n + 2], [5, 6, 2], [n + 2, n + 2, n + 2]]);
    let (_, sau) = chan_va_do_sau(&g.luoi, &g.kc_da, NGUONG);
    assert!(sau.iter().all(|s| !s.is_nan()), "có NaN");
}
