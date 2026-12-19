//! Kiểm độc lập DONG-5.2 (agent kiểm): w = 0/1, slerp giải tích, chuẩn hoá trọng số, đồng bộ pha (so nội suy tuyến
//! tính góc TỰ VIẾT), T-trượt/T-lặp trên clip đi golden, ca xấu có panic không.
mod chung_tron;

use chung_tron::{cham_theo_pha, nap_di};
use glam::{Quat, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::khung_gia;
use xuong_dong_do::kieu::{do_lap, do_truot};
use xuong_dong_tron::kieu::*;

/// Clip một xương `b` xoay quanh trục `ax`: góc(k) = bd·sin(2π·k/F·chu_ky + pha); tịnh tiến y = 0,01·góc; kênh "x" = góc.
fn clip(k: &BoKhung, b: usize, ax: Vec3, bd: f32, f: usize, fps: f32, lap: bool, pha: f32) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, fps, "kiem");
    cd.lap = lap;
    let g: Vec<f32> = (0..f).map(|i| bd * (std::f32::consts::TAU * i as f32 / f as f32 + pha).sin()).collect();
    for i in 0..f {
        let o = cd.o(i, b);
        cd.xoay[o] = Quat::from_axis_angle(ax, g[i]);
        cd.tinh_tien[o] = Vec3::new(0.0, 0.01 * g[i], 0.0);
    }
    cd.hinh.push(("x".into(), g));
    cd
}
fn bits(c: &ChuyenDong) -> (Vec<[u32; 4]>, Vec<[u32; 3]>, Vec<(String, Vec<u32>)>) {
    (
        c.xoay.iter().map(|q| q.to_array().map(f32::to_bits)).collect(),
        c.tinh_tien.iter().map(|v| v.to_array().map(f32::to_bits)).collect(),
        c.hinh.iter().map(|(n, v)| (n.clone(), v.iter().map(|x| x.to_bits()).collect())).collect(),
    )
}
fn goc_tren_x(q: Quat) -> f64 {
    2.0 * (q.x as f64).atan2(q.w as f64)
}
/// Góc nội suy TUYẾN TÍNH của clip tại vị trí u (đơn vị khung), lặp/không lặp.
fn goc_u(cd: &ChuyenDong, b: usize, u: f64) -> f64 {
    let f = cd.so_khung as f64;
    let u = if cd.lap { u.rem_euclid(f) } else { u.clamp(0.0, f - 1.0) };
    let (i, a) = (u.floor() as usize, u - u.floor());
    let j = if cd.lap { (i + 1) % cd.so_khung } else { (i + 1).min(cd.so_khung - 1) };
    goc_tren_x(cd.xoay[cd.o(i, b)]) * (1.0 - a) + goc_tren_x(cd.xoay[cd.o(j, b)]) * a
}

#[test]
fn w_0_1_va_trong_so_xau() {
    let k = khung_gia(0, true, &[]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let a = clip(&k, b, Vec3::X, 0.4, 30, 30.0, true, 0.0);
    let c = clip(&k, b, Vec3::Y, 0.7, 41, 24.0, false, 1.0);
    for dbp in [false, true] {
        assert_eq!(bits(&tron(&[(&a, 1.0), (&c, 0.0)], dbp)), bits(&a));
        assert_eq!(bits(&tron(&[(&a, 0.0), (&c, 1.0)], dbp)), bits(&c));
        assert_eq!(bits(&tron(&[(&a, 3.0), (&c, 0.0)], dbp)), bits(&a), "w chưa chuẩn hoá");
        assert_eq!(bits(&tron(&[(&a, 1.0), (&c, f64::NAN)], dbp)), bits(&a));
        assert_eq!(bits(&tron(&[(&a, 1.0), (&c, -2.0)], dbp)), bits(&a));
        assert_eq!(bits(&tron(&[(&a, 1.0), (&c, f64::INFINITY)], dbp)), bits(&a), "w = inf bị coi 0");
        assert_eq!(bits(&tron(&[(&a, 2.0), (&c, 2.0)], dbp)), bits(&tron(&[(&a, 0.5), (&c, 0.5)], dbp)), "chuẩn hoá tổng 1");
        assert_eq!(bits(&tron(&[(&a, 0.0), (&c, 0.0)], dbp)), bits(&tron(&[(&a, 1.0), (&c, 1.0)], dbp)), "toàn 0 → chia đều");
    }
    // w rất nhỏ: sát clip gốc ≤ 1e-9 (tiêu chuẩn 1e-9).
    let r = tron(&[(&a, 1.0), (&c, 1e-12)], false);
    let d = (0..30).map(|f| (goc_tren_x(r.xoay[r.o(f, b)]) - goc_tren_x(a.xoay[a.o(f, b)])).abs()).fold(0.0, f64::max);
    println!("w = 1e-12: lệch clip gốc {d:e}");
    assert!(d <= 1e-9);
}

#[test]
fn slerp_giai_tich_hai_va_ba_clip() {
    let k = khung_gia(0, true, &[]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let (a, c) = (clip(&k, b, Vec3::X, 0.6, 30, 30.0, true, 0.0), clip(&k, b, Vec3::X, 0.3, 30, 30.0, true, 2.0));
    let mut m = 0f64;
    for w in [0.1, 0.37, 0.5, 0.9] {
        let r = tron(&[(&a, 1.0 - w), (&c, w)], false);
        for f in 0..30 {
            m = m.max((goc_tren_x(r.xoay[r.o(f, b)]) - ((1.0 - w) * goc_tren_x(a.xoay[a.o(f, b)]) + w * goc_tren_x(c.xoay[c.o(f, b)]))).abs());
            m = m.max((r.tinh_tien[r.o(f, b)].y - ((1.0 - w) as f32 * a.tinh_tien[a.o(f, b)].y + w as f32 * c.tinh_tien[c.o(f, b)].y)).abs() as f64);
            m = m.max((r.hinh[0].1[f] as f64 - ((1.0 - w) * a.hinh[0].1[f] as f64 + w * c.hinh[0].1[f] as f64)).abs());
        }
    }
    // Khác trục, so công thức slerp tự viết (f64).
    let d = clip(&k, b, Vec3::Y, 0.5, 30, 30.0, true, 0.5);
    let r = tron(&[(&a, 0.6), (&d, 0.4)], false);
    for f in 0..30 {
        let (qa, qd) = (a.xoay[a.o(f, b)].as_dquat(), d.xoay[d.o(f, b)].as_dquat());
        let qd = if qa.dot(qd) < 0.0 { -qd } else { qd };
        let om = qa.dot(qd).clamp(-1.0, 1.0).acos();
        let e = if om < 1e-9 { qa } else { (qa * (0.4 * om).cos().mul_add(0.0, ((0.6 * om).sin()) / om.sin()) + qd * (0.4 * om).sin() / om.sin()).normalize() };
        m = m.max(((e - r.xoay[r.o(f, b)].as_dquat()).length()).min((e + r.xoay[r.o(f, b)].as_dquat()).length()));
    }
    // Ba clip cùng trục: tổng có trọng số của góc.
    let e3 = clip(&k, b, Vec3::X, 0.2, 30, 30.0, true, 4.0);
    let r3 = tron(&[(&a, 0.2), (&c, 0.3), (&e3, 0.5)], false);
    for f in 0..30 {
        let ex = 0.2 * goc_tren_x(a.xoay[a.o(f, b)]) + 0.3 * goc_tren_x(c.xoay[c.o(f, b)]) + 0.5 * goc_tren_x(e3.xoay[e3.o(f, b)]);
        m = m.max((goc_tren_x(r3.xoay[r3.o(f, b)]) - ex).abs());
    }
    println!("slerp giải tích (2 clip cùng trục, khác trục, 3 clip): lệch lớn nhất {m:e}");
    assert!(m < 1e-6);
}

#[test]
fn dong_bo_pha_so_noi_suy_tu_viet() {
    let k = khung_gia(0, true, &[]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let (a, c) = (clip(&k, b, Vec3::X, 0.5, 30, 30.0, true, 0.0), clip(&k, b, Vec3::X, 0.3, 40, 30.0, true, 0.0));
    let mut m = 0f64;
    for w in [0.25, 0.5] {
        let r = tron(&[(&a, 1.0 - w), (&c, w)], true);
        let t = (1.0 - w) * 1.0 + w * 40.0 / 30.0;
        assert_eq!(r.so_khung, (t * 30.0).round() as usize, "F' = round(T·fps)");
        assert!(r.lap);
        for f in 0..r.so_khung {
            let p = f as f64 / r.so_khung as f64;
            let ex = (1.0 - w) * goc_u(&a, b, p * 30.0) + w * goc_u(&c, b, p * 40.0);
            m = m.max((goc_tren_x(r.xoay[r.o(f, b)]) - ex).abs());
        }
    }
    println!("đồng bộ pha (30 khung + 40 khung): lệch nội suy tự viết {m:e}");
    assert!(m < 1e-6);
    // Không lặp: F' = round(T·fps) + 1, khung đầu = đầu hai clip, khung cuối = cuối hai clip.
    let (an, cn) = (ChuyenDong { lap: false, ..a.clone() }, ChuyenDong { lap: false, ..c.clone() });
    let r = tron(&[(&an, 0.5), (&cn, 0.5)], true);
    let t: f64 = 0.5 * 29.0 / 30.0 + 0.5 * 39.0 / 30.0;
    assert_eq!((r.so_khung, r.lap), ((t * 30.0).round() as usize + 1, false));
    let cuoi = goc_tren_x(r.xoay[r.o(r.so_khung - 1, b)]);
    assert!((cuoi - 0.5 * (goc_tren_x(an.xoay[an.o(29, b)]) + goc_tren_x(cn.xoay[cn.o(39, b)]))).abs() < 1e-6);
}

#[test]
fn t_truot_t_lap_di_p1_p3_p2() {
    let (k, p1) = nap_di("di_bo_p1_tien_chot_sau");
    let (_, p2) = nap_di("di_bo_p2_tien_chot_sau");
    let (_, p3) = nap_di("di_bo_p3_tien_chot_sau");
    for (ten, x, y) in [("P1+P3", &p1, &p3), ("P1+P2", &p1, &p2)] {
        for dbp in [true, false] {
            let cd = tron(&[(x, 0.5), (y, 0.5)], dbp);
            let ra = DongTacRa { cham: cham_theo_pha(&cd), cd, moc: vec![] };
            let (t, l) = (do_truot(&k, &ra), do_lap(&k, &ra.cd));
            println!("{ten} w=0,5 đồng bộ pha = {dbp}: {} khung, T-trượt {t:.4} mm, T-lặp {l:.3}", ra.cd.so_khung);
            if dbp {
                assert!(t <= 3.0 && l <= 1.5, "{ten}: trượt {t}, lặp {l}");
                let qd = |c: &ChuyenDong| c.meta["quang_duong_chu_ky"].parse::<f64>().unwrap();
                assert!((qd(&ra.cd) - 0.5 * (qd(x) + qd(y))).abs() < 1e-9, "meta quãng đường chu kỳ trộn");
            }
        }
    }
}

#[test]
fn ca_xau_ghi_nhan_panic() {
    let k = khung_gia(0, true, &[]);
    let k2 = khung_gia(1, false, &[TenVrm::LeftHand, TenVrm::RightHand]);
    let b = k.vrm_xuong(TenVrm::Chest).unwrap();
    let ok = clip(&k, b, Vec3::X, 0.4, 20, 30.0, true, 0.0);
    let mut cac: Vec<(&str, ChuyenDong)> = vec![];
    let mut x = ok.clone();
    x.xoay.truncate(7);
    cac.push(("xoay ngắn", x));
    let mut x = ok.clone();
    x.tinh_tien.truncate(7);
    cac.push(("tịnh tiến ngắn", x));
    let mut x = ok.clone();
    x.hinh[0].1.truncate(3);
    cac.push(("kênh hình ngắn", x));
    cac.push(("0 khung", ChuyenDong::nghi(&k, 0, 30.0, "x")));
    cac.push(("fps 0", ChuyenDong { fps: 0.0, ..ok.clone() }));
    cac.push(("fps NaN", ChuyenDong { fps: f32::NAN, ..ok.clone() }));
    cac.push(("fps inf", ChuyenDong { fps: f32::INFINITY, ..ok.clone() }));
    cac.push(("0 xương", ChuyenDong { so_xuong: 0, xoay: vec![], tinh_tien: vec![], hinh: vec![], ..ok.clone() }));
    cac.push(("ít xương hơn", ChuyenDong::nghi(&k2, 20, 30.0, "it")));
    let mut x = ok.clone();
    x.xoay.iter_mut().for_each(|q| *q = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0));
    cac.push(("xoay NaN", x));
    let mut x = ok.clone();
    x.meta.insert("quang_duong_chu_ky".into(), "nan".into());
    x.meta.insert("lech_pha".into(), "1e300".into());
    cac.push(("meta rác", x));
    let mut dem = 0;
    for (ten, h) in &cac {
        for dbp in [false, true] {
            for (ds, tag) in [(vec![(&ok, 0.5), (h, 0.5)], "hỏng sau"), (vec![(h, 0.7), (&ok, 0.3)], "hỏng trước")] {
                let r = catch_unwind(AssertUnwindSafe(|| tron(&ds, dbp)));
                if r.is_err() { dem += 1; println!("PANIC: {ten} ({tag}, đồng bộ {dbp})"); }
            }
        }
    }
    for ds in [vec![], vec![(&ok, 0.0)], vec![(&ok, f64::NAN), (&ok, f64::NAN)]] {
        assert!(catch_unwind(AssertUnwindSafe(|| tron(&ds, true))).is_ok());
    }
    assert_eq!(tron(&[], false), ChuyenDong::default());
    // Clip hỏng bị bỏ: kết quả = clip tốt còn lại (từng bit).
    for (ten, h) in cac.iter().filter(|(t, _)| ["xoay ngắn", "tịnh tiến ngắn", "0 khung", "fps 0", "fps NaN", "fps inf"].contains(t)) {
        assert_eq!(bits(&tron(&[(&ok, 0.5), (h, 0.5)], true)), bits(&ok), "{ten}: clip hỏng phải bị bỏ");
    }
    println!("TỔNG ca panic: {dem}");
    assert_eq!(dem, 0, "tron.rs phải không panic với clip hỏng");
}

/// Ca của mục: đi 1,2 + chạy 3,0 (bộ sinh THẬT `xuong_dong_tac`, tiến) ở w = 0,5 đồng bộ pha, rồi `bam_san` thật. Đo tự viết cả ba cách khoảng chạm.
#[test]
fn di_1_2_cong_chay_3_0_bo_sinh_that_roi_bam_san() {
    use xuong_dong_tac::kieu::{BoSinhDongTac, Chay, DiBo, ThamSo};
    let k = khung_gia(0, true, &[]);
    for tai_cho in [0.0, 1.0] {
        let di = DiBo.sinh(&k, &ThamSo::moi(30.0).dat("toc_do", 1.2).dat("tai_cho", tai_cho)).unwrap();
        let ch = Chay.sinh(&k, &ThamSo::moi(30.0).dat("toc_do", 3.0).dat("tai_cho", tai_cho)).unwrap();
        for (w, dbp) in [(0.5, true), (0.5, false), (0.2, true), (0.8, true)] {
            let mut cd = tron(&[(&di.cd, 1.0 - w), (&ch.cd, w)], dbp);
            let (t_truoc, l_truoc) = (do_truot(&k, &DongTacRa { cham: xuong_dong_ik::bam_san::do_khoang_cham(&k, &cd), cd: cd.clone(), moc: vec![] }), do_lap(&k, &cd));
            let cham = xuong_dong_ik::bam_san::bam_san(&k, &mut cd, None);
            let ra = DongTacRa { cd: cd.clone(), cham: cham.clone(), moc: vec![] };
            let (t, l, chim) = (do_truot(&k, &ra), do_lap(&k, &ra.cd), xuong_dong_do::kieu::do_chim(&k, &cd));
            let t_do_lai = do_truot(&k, &DongTacRa { cham: xuong_dong_ik::bam_san::do_khoang_cham(&k, &cd), cd: cd.clone(), moc: vec![] });
            println!("tai_cho {tai_cho} w {w} đồng bộ {dbp}: {} khung; trước bam_san trượt {t_truoc:.3} mm, T-lặp {l_truoc:.3}; SAU: trượt {t:.3} mm (khoảng bam_san), {t_do_lai:.3} (dò lại), T-lặp {l:.3}, chìm {chim:.3}", cd.so_khung);
            if dbp && w == 0.5 {
                assert!(t <= 3.0 && t_do_lai <= 3.0 && l <= 1.5, "đi 1,2 + chạy 3,0: trượt {t}, lặp {l}");
            }
        }
    }
}
