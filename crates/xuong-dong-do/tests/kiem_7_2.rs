//! Kiểm độc lập DONG-7.2 (agent kiểm, không phải tác giả): T-lap và T-gia-toc với dữ liệu khác tác giả.
//! Cập nhật đợt 5 (2026-12-11): GAI = ĐỈNH MỘT KHUNG (không còn max/p95); test `h_*` thêm độ nhạy/lỗ hổng của định nghĩa mới
//! (chèn một khung ở mọi vị trí kể cả đầu/cuối clip không lặp, hai khung liền, gai nhỏ). Số cũ (max/p95) chỉ còn để so.

use std::f64::consts::TAU;
use xuong_dong::gia::{con_lac_gia, khung_gia};
use xuong_dong_do::gia::ra_gai_gia;
use xuong_dong_do::gia_toc::{do_gia_toc_chi_tiet, gia_toc_mang, thong_ke_gia_toc};
use xuong_dong_do::kieu::*;
use xuong_dong_do::lap_kin::ti_so_lap_mang;

const NGUONG_LAP: f64 = 1.5;

fn ti_so(p: &[V3], b: usize) -> f64 {
    let (r_p, r_v) = ti_so_lap_mang(p, b, V3::ZERO);
    r_p.max(r_v)
}

/// Tổng 3 sin, chu kỳ `chu_ky` giây, `b` khớp với biên độ/pha khác nhau; lấy mẫu n khung từ khung `tu`.
fn ba_sin(b: usize, chu_ky: f64, fps: f64, tu: usize, n: usize) -> Vec<V3> {
    let mut p = Vec::with_capacity(n * b);
    for f in tu..tu + n {
        let w = TAU * f as f64 / (chu_ky * fps);
        for j in 0..b {
            let s = j as f64;
            let x = 0.10 * (w + 0.3 * s).sin() + 0.04 * (2.0 * w + 1.1).sin() + 0.015 * (5.0 * w + s).cos();
            let y = 0.05 * (w + 0.7 + s).cos() + 0.02 * (3.0 * w).sin() + 0.01 * (4.0 * w + 0.2 * s).sin();
            let z = 0.08 * (2.0 * w + 0.5 * s).sin() + 0.03 * (w).cos() + 0.012 * (6.0 * w).sin();
            p.push(V3::new(x + s, y, z));
        }
    }
    p
}

/// Clip trên khung giả: gốc ("dat", xương 0) tịnh tiến theo `quy_dao(t)` (thế giới), fps cho trước.
fn clip_goc(k: &BoKhung, n: usize, fps: f64, lap: bool, quy_dao: impl Fn(f64) -> V3) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, n, fps as f32, "kiem_7_2");
    cd.lap = lap;
    for f in 0..n {
        let v = quy_dao(f as f64 / fps);
        let o = cd.o(f, 0);
        cd.tinh_tien[o] = glam::Vec3::new(v.x as f32, v.y as f32, v.z as f32);
    }
    cd
}

#[test]
fn a_tron_deu() {
    let (r, hz) = (0.3, 1.0);
    let w = TAU * hz;
    let dung = r * w * w;
    for fps in [30.0, 60.0, 120.0] {
        let n = fps as usize;
        let p: Vec<V3> = (0..n).map(|f| (w * f as f64 / fps).sin_cos()).map(|(s, c)| V3::new(r * c, 1.0, r * s)).collect();
        let t = thong_ke_gia_toc(&gia_toc_mang(&p, 1, fps, true, V3::ZERO));
        let lech = (t.max - dung).abs() / dung;
        // Cấp cao: gốc chạy tròn bán kính 0,5 m, mọi khớp cùng gia tốc.
        let k = khung_gia(3, true, &[]);
        let cd = clip_goc(&k, n, fps, true, |t| V3::new(0.5 * (w * t).cos(), 0.0, 0.5 * (w * t).sin()));
        let (max_cc, gai_cc) = do_gia_toc(&k, &cd);
        let lech_cc = (max_cc - 0.5 * w * w).abs() / (0.5 * w * w);
        eprintln!("tron {fps} fps: mang lech = {lech:.3e}, gai = {:.4}; cap cao lech = {lech_cc:.3e}, gai = {gai_cc:.4}", t.gai);
        if fps >= 60.0 {
            assert!(lech <= 0.01 && lech_cc <= 0.01, "{fps}: {lech} {lech_cc}");
        }
        assert!(t.gai <= 4.0 && gai_cc <= 4.0);
    }
}

#[test]
fn b_roi_tu_do_va_c_thang_deu() {
    let (g, fps, n) = (9.81, 30.0, 40usize);
    let p: Vec<V3> = (0..n).map(|f| f as f64 / fps).map(|t| V3::new(0.2, 2.0 - 0.5 * g * t * t, 0.0)).collect();
    let a = gia_toc_mang(&p, 1, fps, false, V3::ZERO);
    let lech = a.a.iter().map(|x| (x - g).abs() / g).fold(0.0, f64::max);
    eprintln!("roi tu do (mang f64): lech tuong doi max = {lech:.3e}");
    assert_eq!(a.a.len(), n - 2);
    assert!(lech <= 1e-9);
    let k = khung_gia(5, false, &[]);
    let cd = clip_goc(&k, n, fps, false, |t| V3::new(0.0, -0.5 * g * t * t, 0.0));
    let (max, _) = do_gia_toc(&k, &cd);
    eprintln!("roi tu do (cap cao, tinh_tien f32): max = {max:.6}, lech = {:.3e}", (max - g).abs() / g);
    assert!((max - g).abs() / g <= 1e-3, "f32 lượng tử: {max}");
    // Thẳng đều.
    let p: Vec<V3> = (0..n).map(|f| V3::new(0.3, 0.9, -1.0) * (f as f64 / fps) + V3::new(1.0, 0.5, 2.0)).collect();
    let t = thong_ke_gia_toc(&gia_toc_mang(&p, 1, fps, false, V3::ZERO));
    eprintln!("thang deu: max = {:.3e}, gai = {}", t.max, t.gai);
    assert!(t.max <= 1e-9 && t.gai == 0.0);
}

#[test]
fn d_lap_ba_sin_cat_lech() {
    let (b, chu_ky) = (4usize, 1.2f64);
    for fps in [30.0f64, 120.0] {
        let n = (chu_ky * fps).round() as usize;
        let kin = ti_so(&ba_sin(b, chu_ky, fps, 0, n), b);
        let bo1 = ti_so(&ba_sin(b, chu_ky, fps, 0, n - 1), b);
        let them1 = ti_so(&ba_sin(b, chu_ky, fps, 0, n + 1), b);
        let bo2 = ti_so(&ba_sin(b, chu_ky, fps, 0, n - 2), b);
        let (rp1, rv1) = ti_so_lap_mang(&ba_sin(b, chu_ky, fps, 0, n - 1), b, V3::ZERO);
        eprintln!("ba sin {fps} fps (F={n}): kin = {kin:.4}, bo 1 = {bo1:.3} (r_p {rp1:.3}, r_v {rv1:.3}), them 1 = {them1:.3}, bo 2 = {bo2:.3}");
        assert!(kin <= NGUONG_LAP, "kín {kin}");
        assert!(bo1 > NGUONG_LAP && them1 > NGUONG_LAP && bo2 > NGUONG_LAP);
    }
    // Ca khó: một sin, mối nối tại đỉnh (vận tốc ≈ 0) ở 120 fps — bước vị trí gần như không đổi.
    let (fps, n) = (120.0, 120usize);
    let dinh = |m: usize| -> Vec<V3> { (0..m).map(|f| V3::new(0.0, 0.1 * (TAU * f as f64 / fps).cos(), 0.0)).collect() };
    let (rp, rv) = ti_so_lap_mang(&dinh(n - 1), 1, V3::ZERO);
    let (rp_k, rv_k) = ti_so_lap_mang(&dinh(n), 1, V3::ZERO);
    eprintln!("mot sin noi tai dinh 120 fps: kin r_p {rp_k:.3} r_v {rv_k:.3}; bo 1 r_p {rp:.4} r_v {rv:.3}");
    assert!(rp_k.max(rv_k) <= NGUONG_LAP);
    assert!(rp.max(rv) > NGUONG_LAP, "vận tốc vẫn phải bắt");
}

#[test]
fn e_di_toi_quang_duong() {
    let k = khung_gia(7, true, &[]);
    let (fps, n, v) = (30.0, 40usize, 0.9);
    let qd = v * n as f64 / fps;
    let w = TAU * fps / n as f64;
    let mut cd = clip_goc(&k, n, fps, true, |t| V3::new(0.02 * (w * t).sin(), 0.015 * (2.0 * w * t).cos(), v * t));
    let i = k.vrm_xuong(TenVrm::RightUpperArm).unwrap();
    for f in 0..n {
        let g = 0.4 * (w * f as f64 / fps).sin() + 0.1 * (2.0 * w * f as f64 / fps).cos();
        let o = cd.o(f, i);
        cd.xoay[o] = glam::Quat::from_axis_angle(glam::Vec3::X, g as f32);
    }
    let tai_cho = do_lap(&k, &cd);
    cd.meta.insert("tai_cho".into(), "false".into());
    let uoc = do_lap(&k, &cd);
    let gia_uoc = do_gia_toc_chi_tiet(&k, &cd);
    let mut ket = vec![];
    for sai in [0.0, 0.05, -0.05] {
        cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd + sai));
        ket.push(do_lap(&k, &cd));
    }
    let gia_dung = {
        cd.meta.insert("quang_duong_chu_ky".into(), format!("{qd}"));
        do_gia_toc_chi_tiet(&k, &cd)
    };
    eprintln!("di toi: tai_cho = {tai_cho:.2}, uoc = {uoc:.4}, dung = {:.4}, +5cm = {:.3}, -5cm = {:.3}", ket[0], ket[1], ket[2]);
    eprintln!("  gia toc: khi uoc max {:.3} gai {:.3}; khi dung max {:.3} gai {:.3}", gia_uoc.max, gia_uoc.gai, gia_dung.max, gia_dung.gai);
    assert!(tai_cho > NGUONG_LAP && ket[0] <= NGUONG_LAP && ket[1] > NGUONG_LAP && ket[2] > NGUONG_LAP);
    assert!(gia_dung.gai <= 4.0);
}

#[test]
fn f_gai() {
    let (b, chu_ky, fps, n) = (6, 4.0, 30.0, 120usize);
    let muot = ba_sin(b, chu_ky, fps, 0, n);
    let t0 = thong_ke_gia_toc(&gia_toc_mang(&muot, b, fps, true, V3::ZERO));
    let mut gai = muot.clone();
    for j in 0..b {
        gai[60 * b + j].y += 0.02;
    }
    let t1 = thong_ke_gia_toc(&gia_toc_mang(&gai, b, fps, true, V3::ZERO));
    eprintln!("muot: max {:.3} p95 {:.3} gai {:.3}; chen 2 cm: max {:.3} khung {} p95 {:.3} gai {:.3}", t0.max, t0.p95, t0.gai, t1.max, t1.khung, t1.p95, t1.gai);
    assert!(t0.gai <= 4.0 && t1.gai > 4.0 && t1.khung == 60);
    // Clip giả của DONG-0.3 theo độ dài.
    let k = khung_gia(0, true, &[]);
    for m in [20, 30, 40, 59, 60, 120] {
        let t = do_gia_toc_chi_tiet(&k, &ra_gai_gia(&k, m).cd);
        eprintln!("ra_gai_gia({m}): max {:.1} p95 {:.1} gai {:.1}", t.max, t.p95, t.gai);
    }
    // Clip mượt nhưng chỉ ít khớp chuyển động: p95 gộp mọi khớp ⇒ gai phồng.
    for (ten, co_ngon) in [(TenVrm::LeftUpperArm, true), (TenVrm::LeftLowerArm, false), (TenVrm::LeftHand, false)] {
        let k = khung_gia(0, co_ngon, &[]);
        let mut cd = con_lac_gia(&k, k.vrm_xuong(ten).unwrap(), 0.5, 1.0, 30, 30.0);
        cd.lap = true;
        let t = do_gia_toc_chi_tiet(&k, &cd);
        eprintln!("con lac muot {ten:?} (B={}): max {:.3} p95 {:.3e} gai {:.3e}", k.so_xuong(), t.max, t.p95, t.gai);
    }
}

#[test]
fn g_ca_bien() {
    let k = khung_gia(0, true, &[]);
    for n in [0usize, 1, 2, 3] {
        for lap in [false, true] {
            for fps in [30.0, 0.0, f64::NAN] {
                let cd = clip_goc(&k, n, fps, lap, |t| V3::new(0.1 * t, 0.0, 0.0));
                let r = do_lap(&k, &cd);
                let (m, g) = do_gia_toc(&k, &cd);
                assert!(r.is_finite() && !g.is_nan(), "n={n} lap={lap} fps={fps}: {r} {m} {g}");
            }
        }
    }
    for n in [0usize, 1, 2, 3] {
        let p = vec![V3::ONE; n * 2];
        assert_eq!(ti_so_lap_mang(&p, 2, V3::ZERO), (0.0, 0.0));
        let t = thong_ke_gia_toc(&gia_toc_mang(&p, 2, 30.0, true, V3::ZERO));
        assert_eq!((t.max, t.gai), (0.0, 0.0));
    }
    assert_eq!(ti_so_lap_mang(&[V3::ONE; 5], 0, V3::ZERO), (0.0, 0.0));
    // Vị trí NaN: không panic; ghi lại hàm trả gì (NaN bị nuốt thành 0 ⇒ PASS giả?).
    let mut p = ba_sin(2, 1.0, 30.0, 0, 30);
    p[10] = V3::NAN;
    let lap = ti_so_lap_mang(&p, 2, V3::ZERO);
    let t = thong_ke_gia_toc(&gia_toc_mang(&p, 2, 30.0, true, V3::ZERO));
    let p_nan = vec![V3::NAN; 20];
    let t_nan = thong_ke_gia_toc(&gia_toc_mang(&p_nan, 2, 30.0, true, V3::ZERO));
    let lap_nan = ti_so_lap_mang(&p_nan, 2, V3::ZERO);
    let t_fps = thong_ke_gia_toc(&gia_toc_mang(&ba_sin(2, 1.0, 30.0, 0, 30), 2, f64::NAN, true, V3::ZERO));
    eprintln!("NaN mot o: lap {lap:?}, gia toc max {} p95 {} gai {}", t.max, t.p95, t.gai);
    eprintln!("NaN toan bo: lap {lap_nan:?}, gia toc max {} p95 {} gai {}; fps NaN: max {} gai {}", t_nan.max, t_nan.p95, t_nan.gai, t_fps.max, t_fps.gai);
}

/// Định nghĩa MỚI (đỉnh một khung): chèn 2 cm một khung vào clip ba-sin ở MỌI khung; clip lặp bắt hết (kể cả mối nối);
/// clip không lặp: khung 0, 1, F−2, F−1 không đủ hai khung kề → LỖ HỔNG (in ra). Hai khung liền, 3 khung liền, gai nhỏ: in số.
#[test]
fn h_gai_dinh_mot_khung_do_nhay_va_lo_hong() {
    let (b, fps, n) = (3usize, 30.0, 90usize);
    let nen = ba_sin(b, 3.0, fps, 0, n);
    let gai = |p: &[V3], lap: bool| thong_ke_gia_toc(&gia_toc_mang(p, b, fps, lap, V3::ZERO)).gai;
    let chen = |ds: &[usize], mm: f64| { let mut q = nen.clone(); for &f in ds { q[f * b + 1].y += mm * 1e-3; } q };
    for lap in [true, false] {
        let khong_bat: Vec<usize> = (0..n).filter(|&f| gai(&chen(&[f], 20.0), lap) <= 4.0).collect();
        println!("ba-sin lap={lap}: nền gai {:.3}; chèn 2 cm MỘT khung ở mọi f: khung KHÔNG bắt = {khong_bat:?}", gai(&nen, lap));
        // Đợt 6: định nghĩa gai mới (phần dư nội suy cửa 7, ngoại suy một phía ở hai đầu) KHÔNG còn lỗ hổng 0, 1, F−2, F−1.
        assert!(khong_bat.is_empty(), "lap={lap}: gai 2 cm một khung phải bị bắt ở MỌI khung (kể cả đầu/cuối clip không lặp): {khong_bat:?}");
    }
    let f = n / 2;
    let nho: Vec<String> = [1.0, 2.0, 3.0, 5.0, 10.0].iter().map(|&mm| format!("{mm}mm→{:.1}", gai(&chen(&[f], mm), true))).collect();
    let hai: Vec<String> = [5.0, 20.0, 100.0].iter().map(|&mm| format!("{mm}mm→{:.2}", gai(&chen(&[f, f + 1], mm), true))).collect();
    let ba: Vec<String> = [20.0, 100.0].iter().map(|&mm| format!("{mm}mm→{:.2}", gai(&chen(&[f, f + 1, f + 2], mm), true))).collect();
    println!("gai nhỏ MỘT khung: {nho:?}; HAI khung liền: {hai:?}; BA khung liền: {ba:?}");
    // Độ nhạy trên clip ba-sin (nền gia tốc ~ vài m/s²): 5 mm → 1,8; 10 mm → 3,7 (lọt); ≥ 2 cm bắt (xem trên).
    assert!(gai(&chen(&[f], 12.0), true) > 4.0);
    // NaN ở bất kỳ đâu → +∞ (FAIL).
    let mut q = nen.clone();
    q[7 * b] = V3::NAN;
    assert!(gai(&q, true).is_infinite() && gai(&q, false).is_infinite());
}
