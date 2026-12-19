//! TOC-3.3: chia cụm. Gia 30 dải → 30 cụm khớp `nhan_dai` 100 % (theo phân hoạch); gộp 30 → 10 giữ trọn
//! dải; tấm liền 40×20 tách 5 cụm liên thông có chân; lặp lại bit; 50k đỉnh < 200 ms (release, `#[ignore]`).

use std::time::Instant;
use xuong_toc::cum_soi::*;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;

/// Hai nhãn cùng phân hoạch ⇔ ánh xạ a→b và b→a đều là hàm.
fn cung_phan_hoach(a: &[u32], b: &[u32]) -> bool {
    let mut ab = std::collections::BTreeMap::new();
    let mut ba = std::collections::BTreeMap::new();
    a.iter().zip(b).all(|(&x, &y)| *ab.entry(x).or_insert(y) == y && *ba.entry(y).or_insert(x) == x)
}

fn so_cum(n: &[u32]) -> usize {
    n.iter().map(|&c| c as usize + 1).max().unwrap_or(0)
}

#[test]
fn thanh_phan_gia_dung_dai() {
    let g = toc_gia();
    let tp = thanh_phan(&g.luoi);
    assert_eq!(so_cum(&tp), SO_DAI);
    assert!(cung_phan_hoach(&tp, &g.nhan_dai));
    assert_eq!(tp[0], 0, "đánh số theo đỉnh nhỏ nhất");
}

#[test]
fn dinh_le_la_thanh_phan_rieng() {
    let mut g = toc_gia();
    g.luoi.dinh.push(Vec3::ZERO);
    let tp = thanh_phan(&g.luoi);
    assert_eq!(so_cum(&tp), SO_DAI + 1);
    assert_eq!(*tp.last().unwrap(), SO_DAI as u32);
}

#[test]
fn gia_30_cum_khop_dai() {
    let g = toc_gia();
    for k in [0u32, 30] {
        let n = chia_cum(&g.luoi, &g.do_sau_that, k, 7);
        assert_eq!(so_cum(&n), 30, "so_cum = {k}");
        assert!(cung_phan_hoach(&n, &g.nhan_dai), "so_cum = {k}: lệch phân hoạch");
    }
}

#[test]
fn gop_30_thanh_10() {
    let g = toc_gia();
    let n = chia_cum(&g.luoi, &g.do_sau_that, 10, 7);
    assert_eq!(so_cum(&n), 10);
    let mut dem = vec![0usize; 10];
    for d in 0..SO_DAI as u32 {
        let c: Vec<u32> = (0..n.len()).filter(|&i| g.nhan_dai[i] == d).map(|i| n[i]).collect();
        assert!(c.iter().all(|&x| x == c[0]), "dải {d} bị cắt");
        dem[c[0] as usize] += 1;
    }
    assert!(dem.iter().all(|&x| x > 0), "cụm rỗng: {dem:?}");
}

/// Tấm 40 cột × 20 hàng, bước 1 cm, hàng 0 là chân (độ sâu = hàng × 1 cm).
fn tam_lien() -> (LuoiToc, Vec<f32>, Vec<bool>) {
    let (c, h) = (40u32, 20u32);
    let mut t = LuoiToc::default();
    let (mut sau, mut chan) = (Vec::new(), Vec::new());
    for r in 0..h {
        for k in 0..c {
            t.dinh.push(Vec3::new(k as f32 * 0.01, 1.8 - r as f32 * 0.01, 0.0));
            sau.push(r as f32 * 0.01);
            chan.push(r == 0);
        }
    }
    for r in 0..h - 1 {
        for k in 0..c - 1 {
            let a = r * c + k;
            t.tam.push([a, a + c, a + 1]);
            t.tam.push([a + 1, a + c, a + c + 1]);
            t.vat_lieu.extend([0, 0]);
        }
    }
    (t, sau, chan)
}

fn lien_thong(t: &LuoiToc, ds: &[u32]) -> bool {
    let trong: std::collections::BTreeSet<u32> = ds.iter().copied().collect();
    let mut da = std::collections::BTreeSet::from([ds[0]]);
    let mut hang = vec![ds[0]];
    while let Some(u) = hang.pop() {
        for f in &t.tam {
            if f.contains(&u) {
                for &v in f {
                    if trong.contains(&v) && da.insert(v) {
                        hang.push(v);
                    }
                }
            }
        }
    }
    da.len() == ds.len()
}

#[test]
fn tach_tam_lien_5_cum() {
    let (t, sau, chan) = tam_lien();
    let n = chia_cum(&t, &sau, 5, 11);
    assert_eq!(so_cum(&n), 5);
    let cum = tom_cum(&n, &sau, &chan);
    assert_eq!(cum.len(), 5);
    for (j, c) in cum.iter().enumerate() {
        assert!(!c.chan.is_empty(), "cụm {j} không có chân");
        assert!(lien_thong(&t, &c.dinh), "cụm {j} không liên thông");
        assert!(c.dinh.windows(2).all(|w| w[0] < w[1]));
        assert!((c.do_sau_max - 0.19).abs() < 1e-6);
    }
    // Không cắt ngang sợi: mỗi cột cùng một cụm.
    for k in 0..40 {
        assert!((0..20).all(|r| n[r * 40 + k] == n[k]), "cột {k} bị cắt");
    }
}

#[test]
fn lap_lai_bit() {
    let g = toc_gia();
    let (t, sau, _) = tam_lien();
    assert_eq!(chia_cum(&g.luoi, &g.do_sau_that, 10, 3), chia_cum(&g.luoi, &g.do_sau_that, 10, 3));
    assert_eq!(chia_cum(&t, &sau, 5, 3), chia_cum(&t, &sau, 5, 3));
    let khac = (1..20u64).any(|s| chia_cum(&g.luoi, &g.do_sau_that, 10, s) != chia_cum(&g.luoi, &g.do_sau_that, 10, 3));
    println!("đổi seed cho kết quả khác: {khac}");
}

#[test]
fn tom_cum_dung() {
    let nhan = [1u32, 0, 1, 0];
    let sau = [0.0f32, 0.0, f32::INFINITY, 0.3];
    let chan = [true, true, false, false];
    let c = tom_cum(&nhan, &sau, &chan);
    assert_eq!(c[0], CumToc { dinh: vec![1, 3], chan: vec![1], do_sau_max: 0.3 });
    assert_eq!(c[1], CumToc { dinh: vec![0, 2], chan: vec![0], do_sau_max: 0.0 });
}

#[test]
#[ignore = "đo tốc độ 50k đỉnh: chạy tay --release -- --ignored"]
fn do_50k_dinh() {
    let g = toc_gia_voi(2500, 5);
    println!("số đỉnh: {}", g.luoi.dinh.len());
    let (t, sau, _) = tam_lien();
    for k in [0u32, 100, 2500] {
        let t0 = Instant::now();
        let n = chia_cum(&g.luoi, &g.do_sau_that, k, 9);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("so_cum = {k}: {} cụm, {ms:.1} ms", so_cum(&n));
        assert!(ms < 200.0);
    }
    // Tấm liền lớn (tách): 250 cột × 200 hàng = 50k đỉnh, 200 cụm.
    let _ = (t, sau);
    let mut big = LuoiToc::default();
    let (c, h) = (250u32, 200u32);
    let mut s = Vec::new();
    for r in 0..h {
        for k in 0..c {
            big.dinh.push(Vec3::new(k as f32 * 0.002, -(r as f32) * 0.002, 0.0));
            s.push(r as f32 * 0.002);
        }
    }
    for r in 0..h - 1 {
        for k in 0..c - 1 {
            let a = r * c + k;
            big.tam.extend([[a, a + c, a + 1], [a + 1, a + c, a + c + 1]]);
        }
    }
    let t0 = Instant::now();
    let n = chia_cum(&big, &s, 200, 9);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    println!("tấm 50k, so_cum = 200: {} cụm, {ms:.1} ms", so_cum(&n));
    assert!(ms < 200.0);
}

#[test]
fn it_dinh_chan_hon_so_cum_tra_it_cum_hon() {
    // Hợp đồng: số cụm = min(so_cum, Σ max(1, số đỉnh chân mỗi thành phần)).
    let g = toc_gia();
    let n = chia_cum(&g.luoi, &g.do_sau_that, 100, 5);
    assert_eq!(so_cum(&n), 60, "30 dải × 2 đỉnh chân");
    let n = chia_cum(&g.luoi, &g.do_sau_that, 45, 5);
    assert_eq!(so_cum(&n), 45);
    // Mỗi cụm vẫn có chân và không cắt ngang cột: hai đỉnh cùng cột (cách 2 chỉ số trong dải) cùng cụm.
    let n = chia_cum(&g.luoi, &g.do_sau_that, 100, 5);
    let cum = tom_cum(&n, &g.do_sau_that, &g.do_sau_that.iter().map(|&s| s == 0.0).collect::<Vec<_>>());
    assert!(cum.iter().all(|c| !c.chan.is_empty()));
    for i in 2..n.len() {
        if g.nhan_dai[i] == g.nhan_dai[i - 2] {
            assert_eq!(n[i], n[i - 2], "đỉnh {i} cắt ngang cột");
        }
    }
}
