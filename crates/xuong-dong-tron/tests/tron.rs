//! DONG-5.2: trộn N clip, đồng bộ pha. Tiêu chuẩn: w = 0/1 → y clip gốc (≤ 1e-9); đi 1,2 + chạy 3,0 ở w = 0,5 rồi
//! bam_san: T-truot ≤ 3 mm, T-lap (≤ 1,5) — ca cuối dùng đi + chạy THẬT của `xuong_dong_tac`. Thêm đi P1 + P3
//! golden đo khi CHƯA bam_san.

mod chung_tron;

use chung_tron::{bang_bit, cham_theo_pha, nap_di, so};
use glam::Quat;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::lap_kin::do_lap;
use xuong_dong_do::truot::do_truot;
use xuong_dong_tron::gia::clip_con_lac_gia;
use xuong_dong_tron::kieu::*;

/// Clip một xương `b` xoay quanh x góc biên_độ·sin(2π·k/F) (đúng một chu kỳ, lặp kín) + nút gạt "g" = góc.
fn clip_sin(k: &BoKhung, b: usize, bien_do: f64, f: usize, fps: f32) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, fps, "sin");
    let mut g = Vec::new();
    for i in 0..f {
        let a = bien_do * (std::f64::consts::TAU * i as f64 / f as f64).sin();
        let o = cd.o(i, b);
        cd.xoay[o] = Quat::from_rotation_x(a as f32);
        g.push(a as f32);
    }
    cd.hinh.push(("g".into(), g));
    cd
}

fn goc_x(q: Quat) -> f64 {
    2.0 * (q.x as f64).atan2(q.w as f64)
}

#[test]
fn w_0_1_giu_nguyen_clip_goc() {
    let k = khung_gia(0, true, &[]);
    let a = clip_con_lac_gia(&k, 45);
    let b = clip_sin(&k, 3, 0.4, 30, 24.0);
    for dong_bo in [false, true] {
        bang_bit(&tron(&[(&a, 1.0), (&b, 0.0)], dong_bo), &a);
        bang_bit(&tron(&[(&a, 0.0), (&b, 1.0)], dong_bo), &b);
        bang_bit(&tron(&[(&a, f64::NAN), (&b, 2.5), (&a, -1.0)], dong_bo), &b);
        bang_bit(&tron(&[(&a, 0.7)], dong_bo), &a);
    }
    let (_, di) = nap_di("di_bo_p1_tien_chot_sau");
    let (_, di3) = nap_di("di_bo_p3_tien_chot_sau");
    bang_bit(&tron(&[(&di, 1.0), (&di3, 0.0)], true), &di);
    assert_eq!(tron(&[], true), ChuyenDong::default());
    println!("w = 0/1: kết quả bằng clip gốc TỪNG BIT (sai lệch 0 ≤ 1e-9)");
}

#[test]
fn w_nua_khong_dong_bo_la_slerp() {
    let k = khung_gia(0, false, &[]);
    let b = k.vrm_xuong(TenVrm::Spine).unwrap();
    let (c1, c2) = (clip_sin(&k, b, 0.6, 30, 30.0), clip_sin(&k, b, -0.2, 30, 30.0));
    for w in [0.25, 0.5, 0.9] {
        let ra = tron(&[(&c1, 1.0 - w), (&c2, w)], false);
        assert_eq!((ra.so_khung, ra.fps, ra.lap), (30, 30.0, true));
        let mut sai: f64 = 0.0;
        for f in 0..30 {
            let mong = (1.0 - w) * goc_x(c1.xoay[c1.o(f, b)]) + w * goc_x(c2.xoay[c2.o(f, b)]);
            sai = sai.max((goc_x(ra.xoay[ra.o(f, b)]) - mong).abs());
            let h = (1.0 - w) * c1.hinh[0].1[f] as f64 + w * c2.hinh[0].1[f] as f64;
            assert!((ra.hinh[0].1[f] as f64 - h).abs() <= 1e-6);
        }
        println!("w = {w}: góc trộn lệch slerp giải tích max {sai:.2e} rad");
        assert!(sai <= 1e-6);
    }
}

#[test]
fn dong_bo_pha_co_gian_chu_ky() {
    let k = khung_gia(0, false, &[]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let mut c1 = clip_sin(&k, b, 0.3, 30, 30.0);
    let mut c2 = clip_sin(&k, b, 0.1, 40, 30.0);
    c1.meta.insert("quang_duong_chu_ky".into(), "1.0".into());
    c2.meta.insert("quang_duong_chu_ky".into(), "2.0".into());
    let ra = tron(&[(&c1, 0.5), (&c2, 0.5)], true);
    assert_eq!((ra.so_khung, ra.lap), (35, true), "chu kỳ trộn = (1 + 4/3)/2 s → 35 khung");
    let mut sai: f64 = 0.0;
    for f in 0..35 {
        // Cùng pha p = f/35: c1 ở giây p·1, c2 ở giây p·4/3 (nội suy của `lay_mau`), góc trộn = trung bình.
        let p = f as f64 / 35.0;
        let (g1, g2) = (goc_x(lay_mau(&c1, p).cuc_bo[b].r), goc_x(lay_mau(&c2, p * 4.0 / 3.0).cuc_bo[b].r));
        sai = sai.max((goc_x(ra.xoay[ra.o(f, b)]) - 0.5 * (g1 + g2)).abs());
    }
    println!("đồng bộ pha: 30 + 40 khung → 35 khung; góc lệch trung bình hai clip cùng pha max {sai:.2e} rad");
    assert!(sai <= 1e-6);
    assert!((so(&ra, "quang_duong_chu_ky") - 1.5).abs() < 1e-12);
    assert!((so(&ra, "toc_do") - 1.5 / (35.0 / 30.0)).abs() < 1e-12);
    // Lệch pha: c2 dời 1/4 chu kỳ → trộn với chính nó (không dời) ra cos-sin trung bình.
    let mut c3 = c2.clone();
    c3.meta.insert("lech_pha".into(), "0.25".into());
    let ra = tron(&[(&c2, 0.5), (&c3, 0.5)], true);
    let p = std::f64::consts::TAU * 7.0 / 40.0;
    let mong = 0.05 * (p.sin() + p.cos());
    assert!((goc_x(ra.xoay[ra.o(7, b)]) - mong).abs() <= 1e-6 && !ra.meta.contains_key("lech_pha"));
}

/// Trộn hai clip đi golden (tiến) ở w = 0,5: trả (clip trộn, trượt mm, T-lap).
fn do_tron_di(ca1: &str, ca2: &str, dong_bo: bool) -> (f64, f64, usize) {
    let (k, d1) = nap_di(ca1);
    let (_, d2) = nap_di(ca2);
    let cd = tron(&[(&d1, 0.5), (&d2, 0.5)], dong_bo);
    let f = cd.so_khung;
    let ra = DongTacRa { cham: cham_theo_pha(&cd), cd, moc: vec![] };
    (do_truot(&k, &ra), do_lap(&k, &ra.cd), f)
}

#[test]
fn di_p1_p3_w_nua_dong_bo_pha_chua_bam_san() {
    for ca in ["di_bo_p1_tien_chot_sau", "di_bo_p3_tien_chot_sau"] {
        let (k, cd) = nap_di(ca);
        let ra = DongTacRa { cham: cham_theo_pha(&cd), cd, moc: vec![] };
        println!("{ca}: trượt {:.4} mm, T-lap {:.3}", do_truot(&k, &ra), do_lap(&k, &ra.cd));
    }
    let (truot, lap, f) = do_tron_di("di_bo_p1_tien_chot_sau", "di_bo_p3_tien_chot_sau", true);
    println!("P1 + P3 w = 0,5 đồng bộ pha ({f} khung): trượt {truot:.3} mm, T-lap {lap:.3}");
    let (t2, l2, f2) = do_tron_di("di_bo_p1_tien_chot_sau", "di_bo_p3_tien_chot_sau", false);
    println!("P1 + P3 w = 0,5 KHÔNG đồng bộ ({f2} khung): trượt {t2:.3} mm, T-lap {l2:.3}");
    let (t3, l3, f3) = do_tron_di("di_bo_p1_tien_chot_sau", "di_bo_p2_tien_chot_sau", true);
    println!("P1 + P2 w = 0,5 đồng bộ pha ({f3} khung): trượt {t3:.3} mm, T-lap {l3:.3}");
    assert!(lap <= 1.5 && l3 <= 1.5, "T-lap");
    assert!(truot <= 3.0 && t3 <= 3.0, "trượt trước bam_san đã ≤ 3 mm");
}

/// Đi 1,2 m/s + chạy 3,0 m/s (bộ sinh thật `xuong_dong_tac`, tiến, 30 fps) ở w = 0,5, đồng bộ pha, rồi bam_san.
#[test]
fn di_chay_w_nua_bam_san_truot_va_lap() {
    use xuong_dong_tac::kieu::{BoSinhDongTac, Chay, DiBo, ThamSo};
    let k = khung_gia(0, true, &[]);
    let di = DiBo.sinh(&k, &ThamSo::moi(30.0).dat("toc_do", 1.2).dat("tai_cho", 0.0)).unwrap();
    let chay = Chay.sinh(&k, &ThamSo::moi(30.0).dat("toc_do", 3.0).dat("tai_cho", 0.0)).unwrap();
    for (ten, r) in [("đi 1,2", &di), ("chạy 3,0", &chay)] {
        println!("{ten}: {} khung, trượt {:.3} mm, T-lap {:.3}", r.cd.so_khung, do_truot(&k, r), do_lap(&k, &r.cd));
    }
    let mut cd = tron(&[(&di.cd, 0.5), (&chay.cd, 0.5)], true);
    let lap_truoc = do_lap(&k, &cd);
    let cham = xuong_dong_ik::bam_san::bam_san(&k, &mut cd, None);
    let ra = DongTacRa { cd, cham, moc: vec![] };
    let (truot, lap) = (do_truot(&k, &ra), do_lap(&k, &ra.cd));
    println!("đi + chạy w = 0,5 ({} khung, {} khoảng chạm): T-lap trước bam_san {lap_truoc:.3}; sau bam_san trượt {truot:.3} mm, T-lap {lap:.3}", ra.cd.so_khung, ra.cham.len());
    assert!(!ra.cham.is_empty() && truot <= 3.0 && lap <= 1.5);
}
