//! TOC-3.5: da tóc. Tiêu chí: tổng trọng số 1 ± 1e-5; ≤ 3 xương/đỉnh; tư thế nghỉ: lưới gắn da lệch gốc
//! < 1e-6 m. Thêm: Da::kiem với khung gộp; giảm dần; chân nghe Head nhiều nhất, ngọn nghe đốt cuối; lặp lại
//! bit; ca ngẫu nhiên có hạt giống + 6 dạng dải giả; 50k đỉnh cả đường ống < 2 s (release, `#[ignore]`).

mod chung_toc;
use chung_toc::*;
use std::time::Instant;
use xuong_kieu::kieu::{lbs_dinh, ma_tran_da, the_gioi, nghi_cuc_bo, TuThe};
use xuong_toc::gia::*;
use xuong_toc::kieu::*;

/// Kiểm da; trả lệch tư thế nghỉ max (m) và lệch tổng max.
fn kiem(t: &LuoiToc, k: &KetQua, ten: &str) -> (f32, f64) {
    let than = than_toc_gia();
    let mut xs = than.khung.xuong.clone();
    xs.extend(k.xuong.iter().cloned());
    let khung = BoKhung::moi(xs, vec![]).expect("khung gộp");
    let n = t.dinh.len();
    k.da.kiem(n, khung.so_xuong()).unwrap_or_else(|e| panic!("{ten}: Da::kiem {e:?}"));
    let mut lech_tong = 0.0f64;
    for i in 0..n {
        let (b, w) = k.da.hang(i);
        assert!(!b.is_empty() && b.len() <= 3, "{ten}: đỉnh {i} có {} xương", b.len());
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "{ten}: đỉnh {i} không giảm dần {w:?}");
        lech_tong = lech_tong.max((w.iter().map(|&x| x as f64).sum::<f64>() - 1.0).abs());
    }
    assert!(lech_tong <= 1e-5, "{ten}: lệch tổng {lech_tong}");
    // Tư thế nghỉ: LBS với ma trận da của khung gộp.
    let tt = TuThe { cuc_bo: nghi_cuc_bo(&khung), hinh: vec![] };
    let (mut tg, mut md, mut ra) = (Vec::new(), Vec::new(), Vec::new());
    the_gioi(&khung, &tt, &mut tg);
    ma_tran_da(&khung, &tg, &mut md);
    lbs_dinh(&t.dinh, &k.da, &md, &mut ra);
    let lech = t.dinh.iter().zip(&ra).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    assert!(lech < 1e-6, "{ten}: tư thế nghỉ lệch {lech} m");
    (lech, lech_tong)
}

#[test]
fn toc_gia_30_cum() {
    let g = toc_gia();
    let k = chay(&g.luoi, &kc_cau(&g), SO_DAI as u32, 4, 7);
    let (l, s) = kiem(&g.luoi, &k, "toc_gia");
    println!("30 dải: nghỉ lệch {l:.2e} m, tổng lệch {s:.2e}");
    // Chân: Head nặng nhất; đỉnh sâu nhất mỗi cụm: đốt cuối của chuỗi nặng nhất.
    for (i, &d) in g.do_sau_that.iter().enumerate() {
        let (b, _) = k.da.hang(i);
        if d == 0.0 {
            assert_eq!(b[0] as usize, GOC, "chân {i}");
        }
    }
    let mut j = 0;
    for c in k.cum.iter().filter(|c| !c.dinh.is_empty()) {
        let sau_nhat = *c.dinh.iter().max_by(|&&a, &&b| k.sau[a as usize].total_cmp(&k.sau[b as usize])).unwrap();
        assert_eq!(k.da.hang(sau_nhat as usize).0[0] as usize, *k.chuoi[j].last().unwrap());
        j += 1;
    }
}

#[test]
fn ngau_nhien_co_hat_giong() {
    for seed in 1..=6u64 {
        for so_dot in [1u32, 2, 4, 7] {
            let g = toc_gia_voi(10 + 4 * seed as usize, seed);
            let so_cum = [0u32, 5, 40][seed as usize % 3];
            let k = chay(&g.luoi, &kc_cau(&g), so_cum, so_dot, seed);
            kiem(&g.luoi, &k, &format!("seed {seed} dot {so_dot} cum {so_cum}"));
            assert_eq!(bit(&k), bit(&chay(&g.luoi, &kc_cau(&g), so_cum, so_dot, seed)));
        }
    }
}

#[test]
fn sau_dang_dai_gia() {
    let dang = [DangDai::Thang, DangDai::UonNgoai(0.08), DangDai::UonTrong(0.1), DangDai::OngKin(0.01),
        DangDai::ThuonNhon(0.2), DangDai::QuatTron(0.02)];
    for d in dang {
        for cheo in [HuongCheo::Xuoi, HuongCheo::Nguoc, HuongCheo::XenKe] {
            let rong = if d.kin() { 0.0 } else { 0.03 };
            let ts = ThongSoDai { dang: d, so_cot: 6, rong, so_hang: 12, buoc: 0.02, lech_chan: 0.0, cheo, nhac_len: 0.0 };
            let g = dai_gia(&ts);
            for so_cum in [0u32, 3] {
                kiem(&g.luoi, &chay(&g.luoi, &g.kc_da, so_cum, 4, 1), &format!("{d:?} {cheo:?} {so_cum}"));
            }
        }
    }
}

#[test]
#[ignore = "đo tốc độ đường ống 50k đỉnh: chạy tay --release -- --ignored"]
fn duong_ong_50k_duoi_2_giay() {
    let g = toc_gia_voi(2600, 7);
    let n = g.luoi.dinh.len();
    assert!(n >= 50_000, "chỉ {n} đỉnh");
    let kc = kc_cau(&g);
    let t0 = Instant::now();
    let k = chay(&g.luoi, &kc, 200, 5, 7);
    let s = t0.elapsed().as_secs_f64();
    println!("{n} đỉnh, {} xương: chân→cụm→chuỗi→da {s:.3} s", k.xuong.len());
    kiem(&g.luoi, &k, "50k");
    assert!(s < 2.0, "{s} s");
}
