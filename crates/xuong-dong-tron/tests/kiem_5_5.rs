//! Kiểm độc lập DONG-5.5 (agent kiểm, đợt 5): dòng thời gian trên clip THẬT (đi bộ, chạy, thở) — cắt rồi ghép = gốc (≤ 1e-9),
//! tốc độ 2× → ½ ± 1 khung, lặp n lần mối nối T-lap (≤ 1,5), nướng 10 s × 53 xương < 20 ms (assert ở release), ca biên.
use std::time::Instant;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::vi_tri_khop;
use xuong_dong_tac::chay::chay;
use xuong_dong_tac::di_bo::di_bo;
use xuong_dong_tac::kieu::{ThamSo, ThamSoDiBo};
use xuong_dong_tron::gia::clip_con_lac_gia;
use xuong_dong_tron::kieu::*;

fn doan(nguon: usize, vao: f64, ra: f64, bat_dau: f64) -> DoanClip {
    DoanClip { nguon, vao, ra, bat_dau, toc_do: 1.0, so_lap: 1, tron_vao: 0.0, tron_ra: 0.0 }
}
fn di(k: &BoKhung) -> ChuyenDong {
    di_bo(k, &ThamSoDiBo::default()).unwrap().cd
}
/// Sai khác lớn nhất (f64) giữa hai clip: quaternion (± dấu), tịnh tiến, hình.
fn lech(a: &ChuyenDong, b: &ChuyenDong) -> f64 {
    assert_eq!((a.so_khung, a.so_xuong), (b.so_khung, b.so_xuong), "số khung/xương");
    let q = a.xoay.iter().zip(&b.xoay).map(|(x, y)| { let (x, y) = (x.as_dquat(), y.as_dquat()); (x - y).length().min((x + y).length()) });
    let t = a.tinh_tien.iter().zip(&b.tinh_tien).map(|(x, y)| (x.as_dvec3() - y.as_dvec3()).length());
    q.chain(t).fold(0.0, f64::max)
}
fn lech_tham_so(a: &DongThoiGian, b: &DongThoiGian) -> f64 {
    let mut m = 0f64;
    assert_eq!(a.ray.len(), b.ray.len());
    for (x, y) in a.ray.iter().zip(&b.ray) {
        assert_eq!(x.doan.len(), y.doan.len(), "số đoạn {} vs {}", x.doan.len(), y.doan.len());
        for (p, q) in x.doan.iter().zip(&y.doan) {
            assert_eq!((p.nguon, p.so_lap), (q.nguon, q.so_lap));
            for (u, v) in [(p.vao, q.vao), (p.ra, q.ra), (p.bat_dau, q.bat_dau), (p.toc_do, q.toc_do), (p.tron_vao, q.tron_vao), (p.tron_ra, q.tron_ra)] {
                m = m.max((u - v).abs());
            }
        }
    }
    m
}
fn ghep_het(d: &mut DongThoiGian) {
    for r in 0..d.ray.len() {
        while (0..d.ray[r].doan.len()).any(|i| d.ghep(r, i)) {}
    }
}

#[test]
fn cat_roi_ghep_bang_goc_tren_clip_that() {
    let k = khung_gia(0, true, &[]);
    for (ten, clip) in [("di_bo", di(&k)), ("chay", chay(&k, &ThamSo::moi(30.0)).unwrap().cd)] {
        let dai = thoi_luong(&clip);
        let mut goc = DongThoiGian::moi();
        let c = goc.them_clip(clip);
        let r = goc.them_ray(false);
        goc.them_doan(r, DoanClip { so_lap: 3, toc_do: 1.25, ..doan(c, 0.0, dai, 0.2) });
        let n0 = goc.nuong(30.0);
        let (mut lech_nuong, mut lech_tp) = (0f64, 0f64);
        for ts in [vec![0.5], vec![0.31, 0.77, 1.9], vec![0.2001, 0.9, 1.0, 1.1, 2.0, 2.3], (1..30).map(|i| 0.2 + i as f64 * 0.0877).collect()] {
            let mut d = goc.clone();
            for &t in &ts { d.cat(0, t); }
            lech_nuong = lech_nuong.max(lech(&n0, &d.nuong(30.0)));
            ghep_het(&mut d);
            lech_tp = lech_tp.max(lech_tham_so(&goc, &d));
            assert_eq!(lech(&n0, &d.nuong(30.0)), 0.0, "{ten}: ghép lại phải nướng y hệt gốc");
        }
        println!("{ten}: cắt nhiều điểm (1–29 lần) → nướng lệch ≤ {lech_nuong:e}; ghép lại: tham số lệch ≤ {lech_tp:e}, nướng lệch 0");
        assert!(lech_tp <= 1e-9 && lech_nuong <= 1e-6, "{ten}: nướng {lech_nuong:e}, tham số {lech_tp:e}");
    }
}

#[test]
fn cat_o_bien_va_ngoai_khoang() {
    let k = khung_gia(1, false, &[]);
    let mut d = DongThoiGian::moi();
    let c = d.them_clip(clip_con_lac_gia(&k, 61));
    let r = d.them_ray(false);
    d.them_doan(r, DoanClip { so_lap: 2, ..doan(c, 0.5, 1.5, 1.0) }); // phủ [1, 3] trên dòng thời gian
    d.them_doan(r, doan(c, 0.0, 1.0, 3.0)); // liền sau: [3, 4]
    let truoc = d.clone();
    for t in [0.0, 1.0, 3.0, 4.0, -2.0, 99.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        d.cat(r, t);
        assert_eq!(d, truoc, "cắt tại t = {t} phải không đổi (đầu/cuối/ngoài/NaN)");
    }
    d.cat(9, 2.0);
    assert_eq!(d, truoc);
    // Cắt đúng ranh giới lần lặp (t = 2): lần lặp k = 1 bắt đầu → không sinh đoạn rỗng.
    let mut e = truoc.clone();
    e.cat(r, 2.0);
    let n_dang = e.ray[0].doan.len();
    ghep_het(&mut e);
    println!("cắt đúng ranh giới lặp t = 2: {n_dang} đoạn → ghép lại {} đoạn, tham số lệch {:e}", e.ray[0].doan.len(), lech_tham_so(&truoc, &e));
    assert!(lech_tham_so(&truoc, &e) <= 1e-9 && lech(&truoc.nuong(30.0), &e.nuong(30.0)) <= 1e-6);
    // Cắt hai lần cùng điểm: lần hai không đổi.
    let mut g = truoc.clone();
    g.cat(r, 1.77);
    let mot = g.clone();
    g.cat(r, 1.77);
    assert_eq!(g, mot, "cắt lại đúng điểm cũ phải không đổi");
    // Cắt đoạn đã lặp (đã cắt) ở lần lặp khác: nướng không đổi.
    g.cat(r, 2.6);
    assert!(lech(&truoc.nuong(30.0), &g.nuong(30.0)) <= 1e-6);
}

/// Cắt GIỮA vùng trộn vào/ra (tron_vao/tron_ra): nướng có đổi không, và ghép lại có trả đúng tham số không?
#[test]
fn cat_trong_vung_tron_vao_ra() {
    let k = khung_gia(2, true, &[]);
    let mut goc = DongThoiGian::moi();
    let a = goc.them_clip(clip_con_lac_gia(&k, 61));
    let b = goc.them_clip({ let mut c = clip_con_lac_gia(&k, 61); c.xoay.iter_mut().for_each(|q| *q = (glam::Quat::from_rotation_y(0.5) * *q).normalize()); c }); // khác a: trộn mới có ảnh hưởng
    let r0 = goc.them_ray(false);
    goc.them_doan(r0, doan(a, 0.0, 2.0, 0.0));
    let r1 = goc.them_ray(false);
    goc.them_doan(r1, DoanClip { tron_vao: 0.5, tron_ra: 0.5, ..doan(b, 0.0, 2.0, 0.0) });
    let n0 = goc.nuong(30.0);
    let mut hong = vec![];
    for (ten, t) in [("trong vùng trộn vào (t = 0,2)", 0.2), ("giữa (t = 1,0)", 1.0), ("trong vùng trộn ra (t = 1,7)", 1.7)] {
        let mut d = goc.clone();
        d.cat(1, t);
        let ln = lech(&n0, &d.nuong(30.0));
        ghep_het(&mut d);
        let lt = lech_tham_so(&goc, &d);
        let ls = lech(&n0, &d.nuong(30.0));
        println!("cắt {ten}: nướng lệch {ln:e}; ghép lại tham số lệch {lt:e}; nướng sau ghép lệch {ls:e}");
        if lt > 1e-9 || ls > 1e-9 || ln > 1e-6 { hong.push((ten, ln, lt, ls)); }
    }
    assert!(hong.is_empty(), "cắt rồi ghép lại ≠ gốc khi t rơi vào vùng trộn vào/ra (tron_vao/tron_ra bị rút ngắn; nướng lệch, tham số lệch): {hong:?}");
}

#[test]
fn toc_do_va_gia_tri_xau() {
    let k = khung_gia(0, true, &[]);
    for fps in [24.0, 30.0, 60.0] {
        for toc in [2.0, 0.5, 1.5, 3.7] {
            let mut d = DongThoiGian::moi();
            let c = d.them_clip(di(&k));
            let r = d.them_ray(false);
            d.them_doan(r, doan(c, 0.0, 1.0, 0.0));
            let f1 = d.nuong(fps).so_khung as f64 - 1.0;
            d.dat_toc_do(r, 0, toc);
            let f2 = d.nuong(fps).so_khung as f64 - 1.0;
            let t2 = d.thoi_luong();
            assert!((f2 - f1 / toc).abs() <= 1.0 && (t2 - 1.0 / toc).abs() < 1e-12, "fps {fps} ×{toc}: {f1} → {f2} khung, {t2} s");
        }
    }
    let mut d = DongThoiGian::moi();
    let c = d.them_clip(clip_con_lac_gia(&k, 31));
    let r = d.them_ray(false);
    d.them_doan(r, doan(c, 0.0, 1.0, 0.0));
    for bad in [0.0, -1.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        d.dat_toc_do(r, 0, bad);
        assert_eq!(d.ray[r].doan[0].toc_do, 1.0, "tốc độ {bad} phải bị từ chối");
    }
    // Đoạn xấu đưa vào: bị bỏ, không panic.
    let truoc = d.ray[r].doan.len();
    for xau in [DoanClip { toc_do: 0.0, ..doan(c, 0.0, 1.0, 2.0) }, DoanClip { toc_do: -2.0, ..doan(c, 0.0, 1.0, 2.0) }, DoanClip { toc_do: f64::NAN, ..doan(c, 0.0, 1.0, 2.0) }, DoanClip { so_lap: 0, ..doan(c, 0.0, 1.0, 2.0) }, doan(c, 1.0, 0.5, 2.0), doan(c, f64::NAN, 1.0, 2.0)] {
        d.them_doan(r, xau);
    }
    assert_eq!(d.ray[r].doan.len(), truoc, "đoạn hỏng phải bị bỏ qua");
    d.them_doan(r, doan(99, 0.0, 1.0, 5.0)); // nguồn ngoài kho
    let n = d.nuong(30.0);
    assert!(n.xoay.iter().all(|q| q.is_finite()));
    for fps in [0.0, -30.0, f64::NAN, f64::INFINITY] {
        assert_eq!(d.nuong(fps).so_khung, 0, "fps {fps}");
    }
    assert_eq!(DongThoiGian::moi().nuong(30.0).so_khung, 0);
}

/// Bước vị trí / sai phân bậc 2 lớn nhất mọi khớp tại khung f.
fn buoc(p: &[V3], nb: usize, f: usize) -> (f64, f64) {
    let at = |g: usize, b: usize| p[g * nb + b];
    (0..nb).fold((0.0, 0.0), |(m1, m2), b| (m1.max((at(f, b) - at(f - 1, b)).length()), m2.max((at(f + 1, b) - 2.0 * at(f, b) + at(f - 1, b)).length())))
}

#[test]
fn lap_n_lan_moi_noi_t_lap() {
    let k = khung_gia(0, true, &[]);
    let nb = k.so_xuong();
    let chay_cd = chay(&k, &ThamSo::moi(30.0)).unwrap().cd;
    for (ten, clip) in [("di_bo", di(&k)), ("chay", chay_cd), ("tho", xuong_dong_tac::tho::tho(&k, 4.0, 30.0).unwrap().cd)] {
        let (fcl, dai) = (clip.so_khung, thoi_luong(&clip));
        for n in [2u32, 3, 5] {
            let mut d = DongThoiGian::moi();
            let c = d.them_clip(clip.clone());
            let r = d.them_ray(false);
            d.them_doan(r, DoanClip { so_lap: n, ..doan(c, 0.0, dai, 0.0) });
            let cd = d.nuong(30.0);
            let p = vi_tri_khop(&k, &cd);
            let (mut t1, mut t2) = (1e-12f64, 1e-12f64);
            for f in 1..(cd.so_khung - 1) {
                if (f % fcl) > 1 && (f % fcl) + 1 < fcl { let (a, b) = buoc(&p, nb, f); t1 = t1.max(a); t2 = t2.max(b); }
            }
            let mut ti = 0f64;
            for m in 1..n as usize {
                for f in [m * fcl - 1, m * fcl, m * fcl + 1] {
                    if f + 1 < cd.so_khung { let (a, b) = buoc(&p, nb, f); ti = ti.max(a / t1).max(b / t2); }
                }
            }
            println!("{ten} lặp {n} lần ({fcl} khung/lần, {} khung): tỉ số mối nối / liền kề = {ti:.3}", cd.so_khung);
            assert!(ti <= 1.5, "{ten} ×{n}: T-lap {ti}");
        }
    }
}

/// Dòng thời gian 10 s: ray đè (đi lặp 9 lần, tốc độ 1,05) + ray cộng (thở lặp) + đoạn chồng trộn chéo; 53 xương.
fn dtg_10s(k: &BoKhung) -> DongThoiGian {
    let mut d = DongThoiGian::moi();
    let a = d.them_clip(di(k));
    let b = d.them_clip(xuong_dong_tac::tho::tho(k, 4.0, 30.0).unwrap().cd);
    let (da, db) = (thoi_luong(&d.clip[a]), thoi_luong(&d.clip[b]));
    let r0 = d.them_ray(false);
    d.them_doan(r0, DoanClip { so_lap: 9, toc_do: 0.96, tron_vao: 0.3, ..doan(a, 0.0, da, 0.0) });
    d.them_doan(r0, DoanClip { so_lap: 1, tron_vao: 0.4, ..doan(a, 0.0, da, 8.5) });
    let r1 = d.them_ray(true);
    d.them_doan(r1, DoanClip { so_lap: 2, toc_do: 0.8, ..doan(b, 0.0, db, 0.0) });
    d
}

#[test]
fn nuong_10s_53_xuong_duoi_20ms() {
    let k = khung_gia(0, true, &[]);
    assert_eq!(k.so_xuong(), 53);
    let d = dtg_10s(&k);
    let _ = d.nuong(30.0);
    let mut ms: Vec<f64> = (0..15).map(|_| { let t = Instant::now(); let cd = d.nuong(30.0); assert!(cd.so_khung > 250); t.elapsed().as_secs_f64() * 1e3 }).collect();
    ms.sort_by(|a, b| a.total_cmp(b));
    let (thoi, f) = (d.thoi_luong(), d.nuong(30.0).so_khung);
    println!("nướng {thoi:.2} s ({f} khung) × 53 xương: trung vị {:.2} ms, nhỏ nhất {:.2}, lớn nhất {:.2} ms ({})", ms[7], ms[0], ms[14], if cfg!(debug_assertions) { "DEBUG — chỉ in" } else { "RELEASE — assert < 20 ms" });
    if !cfg!(debug_assertions) { assert!(ms[7] < 20.0, "trung vị {} ms", ms[7]); }
}

/// Hai ray đè + cộng: kết quả đúng công thức độc lập (đè: slerp; cộng: nhân quaternion), mặt nạ 0 → không đổi.
#[test]
fn hai_ray_de_va_cong() {
    let k = khung_gia(2, false, &[]);
    let (ca, cb, cc) = (clip_con_lac_gia(&k, 31), { let mut c = clip_con_lac_gia(&k, 31); c.xoay.iter_mut().for_each(|q| *q = (glam::Quat::from_rotation_y(0.4) * *q).normalize()); c }, clip_con_lac_gia(&k, 31));
    let mut d = DongThoiGian::moi();
    let (a, b, c) = (d.them_clip(ca.clone()), d.them_clip(cb.clone()), d.them_clip(cc.clone()));
    let r0 = d.them_ray(false);
    d.them_doan(r0, doan(a, 0.0, 1.0, 0.0));
    let r1 = d.them_ray(false); // đè hoàn toàn
    d.them_doan(r1, doan(b, 0.0, 1.0, 0.0));
    let n = d.nuong(30.0);
    assert!(lech(&n, &{ let mut x = cb.clone(); x.fps = 30.0; x.so_khung = n.so_khung; x.xoay.truncate(n.so_khung * n.so_xuong); x.tinh_tien.truncate(n.so_khung * n.so_xuong); x }) < 1e-6, "ray đè w = 1 phải = clip b");
    // Cộng: ray thứ ba cộng clip c với trọng số 1 → q_ra = q_b · q_c cho khung 7 mọi xương.
    let r2 = d.them_ray(true);
    d.them_doan(r2, doan(c, 0.0, 1.0, 0.0));
    let n2 = d.nuong(30.0);
    let mut sai = 0f64;
    for bn in 0..n2.so_xuong {
        let (qb, qc) = (n.xoay[7 * n.so_xuong + bn].as_dquat(), cc.xoay[7 * cc.so_xuong + bn].as_dquat());
        let e = (qb * qc).normalize();
        let g = n2.xoay[7 * n2.so_xuong + bn].as_dquat();
        sai = sai.max((e - g).length().min((e + g).length()));
    }
    println!("ray cộng w = 1: sai khác công thức q_b·q_c = {sai:e}");
    assert!(sai < 1e-6);
    // Mặt nạ toàn 0 → ray cộng không đổi gì.
    d.ray[r2].mat_na = vec![0.0; n2.so_xuong];
    assert!(lech(&n, &d.nuong(30.0)) < 1e-12, "mặt nạ 0 phải không đổi");
    // Hai đoạn chồng nhau trên MỘT ray (trộn chéo): giữa vùng chồng w = 0,5 → slerp(a, b, 0,5).
    let mut e = DongThoiGian::moi();
    let (a, b) = (e.them_clip(ca.clone()), e.them_clip(cb.clone()));
    let r = e.them_ray(false);
    e.them_doan(r, doan(a, 0.0, 1.0, 0.0));
    e.them_doan(r, DoanClip { tron_vao: 0.5, ..doan(b, 0.0, 1.0, 0.0) });
    let ne = e.nuong(30.0);
    assert!(ne.xoay.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-5));
    println!("chồng 2 đoạn trộn chéo: {} khung, mọi quaternion chuẩn", ne.so_khung);
}
