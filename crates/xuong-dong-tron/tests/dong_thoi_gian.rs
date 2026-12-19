//! DONG-5.5: dòng thời gian — cắt tại t rồi ghép lại = gốc (≤ 1e-9); tốc độ 2× → thời lượng ½ ± 1 khung;
//! lặp n lần: mối nối T-lap (≤ 1,5 × bước liền kề, vị trí và vận tốc); nướng 10 s × 53 xương < 20 ms (bản release;
//! bản debug chỉ in số). Thêm: JSON khứ hồi, đầu vào hỏng không panic.

use std::time::Instant;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::vi_tri_khop;
use xuong_dong_tron::gia::{clip_con_lac_gia, clip_gia};
use xuong_dong_tron::kieu::*;

fn doan(nguon: usize, vao: f64, ra: f64, bat_dau: f64) -> DoanClip {
    DoanClip { nguon, vao, ra, bat_dau, toc_do: 1.0, so_lap: 1, tron_vao: 0.0, tron_ra: 0.0 }
}

/// Hai ray: đè (đoạn tốc độ 1,3, trộn vào/ra 0,2 s) + cộng (đoạn lặp 3 lần, mặt nạ nửa trên).
fn dtg_mau(k: &BoKhung) -> DongThoiGian {
    let mut d = DongThoiGian::moi();
    let a = d.them_clip(clip_con_lac_gia(k, 60));
    let mut b_clip = clip_con_lac_gia(k, 30);
    b_clip.hinh.push(("cuoi".into(), (0..30).map(|f| f as f32 / 30.0).collect()));
    let b = d.them_clip(b_clip);
    let r0 = d.them_ray(false);
    d.them_doan(r0, DoanClip { toc_do: 1.3, tron_vao: 0.2, tron_ra: 0.2, ..doan(a, 0.1, 1.9, 0.0) });
    let r1 = d.them_ray(true);
    d.ray[r1].mat_na = (0..k.so_xuong()).map(|i| if i % 2 == 0 { 1.0 } else { 0.5 }).collect();
    d.them_doan(r1, DoanClip { so_lap: 3, ..doan(b, 0.0, 1.0, 0.1) });
    d
}

fn lech_cd(a: &ChuyenDong, b: &ChuyenDong) -> f64 {
    assert_eq!((a.so_khung, a.so_xuong), (b.so_khung, b.so_xuong));
    let q = a.xoay.iter().zip(&b.xoay).map(|(x, y)| {
        let (x, y) = (x.as_dquat(), y.as_dquat());
        (x - y).length().min((x + y).length())
    });
    let t = a.tinh_tien.iter().zip(&b.tinh_tien).map(|(x, y)| (x.as_dvec3() - y.as_dvec3()).length());
    let h = a.hinh.iter().zip(&b.hinh).flat_map(|(x, y)| x.1.iter().zip(&y.1).map(|(p, q)| (p - q).abs() as f64));
    q.chain(t).chain(h).fold(0.0, f64::max)
}

fn lech_dtg(a: &DongThoiGian, b: &DongThoiGian) -> f64 {
    assert_eq!(a.ray.len(), b.ray.len());
    let mut m = 0f64;
    for (x, y) in a.ray.iter().zip(&b.ray) {
        assert_eq!(x.doan.len(), y.doan.len(), "số đoạn");
        for (p, q) in x.doan.iter().zip(&y.doan) {
            assert_eq!((p.nguon, p.so_lap), (q.nguon, q.so_lap));
            for (u, v) in [(p.vao, q.vao), (p.ra, q.ra), (p.bat_dau, q.bat_dau), (p.toc_do, q.toc_do), (p.tron_vao, q.tron_vao), (p.tron_ra, q.tron_ra)] {
                m = m.max((u - v).abs());
            }
        }
    }
    m
}

#[test]
fn cat_roi_ghep_bang_goc() {
    let k = khung_gia(0, true, &[]);
    let goc = dtg_mau(&k);
    let mut d = goc.clone();
    d.cat(0, 0.77);
    d.cat(1, 1.55); // trong lần lặp thứ 2 → 4 đoạn
    assert_eq!((d.ray[0].doan.len(), d.ray[1].doan.len()), (2, 4));
    let (n0, n1) = (goc.nuong(30.0), d.nuong(30.0));
    let lech_nuong = lech_cd(&n0, &n1);
    for r in 0..d.ray.len() {
        while (0..d.ray[r].doan.len()).any(|i| d.ghep(r, i)) {}
    }
    let lech = lech_dtg(&goc, &d);
    println!("cắt: nướng lệch {lech_nuong:e}; ghép lại: tham số lệch {lech:e}");
    assert!(lech_nuong <= 1e-6 && lech <= 1e-9, "nướng f32 (≤ 1e-6), tham số f64 ≤ 1e-9");
    assert_eq!(lech_cd(&n0, &d.nuong(30.0)), 0.0);
    // Cắt ngoài đoạn / ray ngoài / NaN: không đổi.
    let truoc = d.clone();
    d.cat(0, 50.0);
    d.cat(9, 0.5);
    d.cat(0, f64::NAN);
    d.cat(0, 0.0);
    assert_eq!(d, truoc);
    assert!(!d.ghep(0, 5) && !d.ghep(7, 0));
}

#[test]
fn toc_do_gap_doi_nua_thoi_luong() {
    let k = khung_gia(1, false, &[]);
    let mut d = DongThoiGian::moi();
    let c = d.them_clip(clip_con_lac_gia(&k, 91));
    let r = d.them_ray(false);
    d.them_doan(r, doan(c, 0.0, 3.0, 0.0));
    let (t1, f1) = (d.thoi_luong(), d.nuong(30.0).so_khung);
    d.dat_toc_do(r, 0, 2.0);
    let (t2, f2) = (d.thoi_luong(), d.nuong(30.0).so_khung);
    println!("tốc độ 1×: {t1} s, {f1} khung; 2×: {t2} s, {f2} khung");
    assert!((t2 - t1 / 2.0).abs() < 1e-12);
    assert!(((f2 as f64 - 1.0) - (f1 as f64 - 1.0) / 2.0).abs() <= 1.0);
    d.dat_toc_do(r, 0, -1.0);
    d.dat_toc_do(r, 0, f64::NAN);
    assert_eq!(d.ray[r].doan[0].toc_do, 2.0);
}

/// Bước lớn nhất (vị trí, sai phân bậc hai) mọi khớp tại khung f (dùng f−1, f, f+1).
fn buoc(p: &[V3], nb: usize, f: usize) -> (f64, f64) {
    let at = |g: usize, b: usize| p[g * nb + b];
    (0..nb).fold((0.0, 0.0), |(m1, m2), b| {
        (m1.max((at(f, b) - at(f - 1, b)).length()), m2.max((at(f + 1, b) - 2.0 * at(f, b) + at(f - 1, b)).length()))
    })
}

#[test]
fn lap_n_lan_moi_noi_kin() {
    let k = khung_gia(2, true, &[]);
    let mut d = DongThoiGian::moi();
    let mut clip = clip_con_lac_gia(&k, 30); // 1 Hz, 30 khung: khung 30 ≡ khung 0 → lặp kín
    clip.lap = true;
    let dai = thoi_luong(&clip);
    let c = d.them_clip(clip);
    let r = d.them_ray(false);
    d.them_doan(r, doan(c, 0.0, dai, 0.0));
    d.dat_so_lap(r, 0, 4);
    let cd = d.nuong(30.0);
    assert_eq!(cd.so_khung, 121);
    let nb = k.so_xuong();
    let p = vi_tri_khop(&k, &cd);
    let (mut trong1, mut trong2) = (0f64, 0f64);
    for f in 1..29 {
        let (a, b) = buoc(&p, nb, f);
        trong1 = trong1.max(a);
        trong2 = trong2.max(b);
    }
    let mut ti = 0f64;
    for moi in [30, 60, 90] {
        for f in [moi - 1, moi, moi + 1] {
            let (a, b) = buoc(&p, nb, f);
            ti = ti.max(a / trong1).max(b / trong2);
        }
    }
    println!("lặp 4 lần: tỉ số bước tại mối nối / bước liền kề = {ti:.4}");
    assert!(ti <= 1.5);
}

#[test]
fn nuong_10_giay_53_xuong() {
    let k = khung_gia(0, true, &[]);
    assert_eq!(k.so_xuong(), 53);
    let mut d = DongThoiGian::moi();
    let c = d.them_clip(clip_con_lac_gia(&k, 30));
    let r = d.them_ray(false);
    d.them_doan(r, DoanClip { so_lap: 10, ..doan(c, 0.0, 1.0, 0.0) });
    let _ = d.nuong(30.0);
    let t0 = Instant::now();
    let cd = d.nuong(30.0);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let ban = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("nướng 10 s × 53 xương ({} khung) [{ban}]: {ms:.2} ms", cd.so_khung);
    assert_eq!(cd.so_khung, 301);
    if !cfg!(debug_assertions) {
        assert!(ms < 20.0);
    }
}

#[test]
fn json_khu_hoi_va_dau_vao_hong() {
    let k = khung_gia(0, false, &[]);
    let d = dtg_mau(&k);
    let doc = DongThoiGian::doc_json(&d.luu_json()).unwrap();
    assert_eq!(doc, d, "khứ hồi JSON đúng từng bit");
    assert!(matches!(DongThoiGian::doc_json("{"), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(DongThoiGian::doc_json(r#"{"clip":[{"so_khung":2,"so_xuong":1,"fps":30,"xoay":[0],"tinh_tien":[]}],"ray":[]}"#), Err(LoiDong::ThamSoSai(_))));
    // Rỗng, fps hỏng, nguồn không tồn tại, đoạn hỏng.
    assert_eq!(DongThoiGian::moi().nuong(30.0).so_khung, 0);
    assert_eq!(d.nuong(0.0).so_khung, 0);
    let mut x = DongThoiGian::moi();
    x.them_clip(clip_gia(&k, 5));
    let r = x.them_ray(false);
    x.them_doan(r, doan(7, 0.0, 1.0, 0.0));
    x.them_doan(r, DoanClip { toc_do: 0.0, ..doan(0, 0.0, 1.0, 0.0) });
    x.them_doan(r, doan(0, 1.0, 0.5, 0.0));
    assert_eq!(x.ray[r].doan.len(), 1);
    let cd = x.nuong(30.0);
    assert!(cd.xoay.iter().all(|q| *q == glam::Quat::IDENTITY));
}

/// Tác giả (DONG-5.5): cắt GIỮA vùng trộn vào/ra (cả đoạn lặp nhiều lần, cắt nhiều lần liên tiếp) — nướng hai nửa
/// chưa ghép = gốc, ghép lại = gốc từng tham số.
#[test]
fn cat_trong_vung_tron_roi_ghep() {
    let k = khung_gia(0, true, &[]);
    let mut goc = DongThoiGian::moi();
    let a = goc.them_clip(clip_con_lac_gia(&k, 40));
    let b = goc.them_clip({
        let mut c = clip_con_lac_gia(&k, 40);
        c.xoay.iter_mut().for_each(|q| *q = (glam::Quat::from_rotation_y(0.7) * *q).normalize());
        c
    });
    let r0 = goc.them_ray(false);
    goc.them_doan(r0, doan(a, 0.0, 1.0, 0.0));
    let r1 = goc.them_ray(false);
    // dốc dài 0,8 s trên đoạn 3 lần lặp (dốc vắt qua vài lần lặp), và đoạn ngắn có dốc chồng nhau.
    goc.them_doan(r1, DoanClip { so_lap: 3, tron_vao: 0.8, tron_ra: 0.8, ..doan(b, 0.0, 1.0, 0.0) });
    let r2 = goc.them_ray(false);
    goc.them_doan(r2, DoanClip { toc_do: 2.0, tron_vao: 0.3, tron_ra: 0.3, ..doan(b, 0.0, 1.0, 0.5) });
    let n0 = goc.nuong(30.0);
    let chuoi: [&[f64]; 5] = [&[0.2], &[2.7], &[0.2, 0.5, 0.9], &[1.1, 2.4, 0.3, 2.9, 0.65], &[0.7]];
    for ts in chuoi {
        let mut d = goc.clone();
        for &t in ts {
            for r in 0..3 {
                d.cat(r, t);
            }
        }
        let ln = lech_cd(&n0, &d.nuong(30.0));
        for r in 0..3 {
            while (0..d.ray[r].doan.len()).any(|i| d.ghep(r, i)) {}
        }
        let (lt, ls) = (lech_dtg(&goc, &d), lech_cd(&n0, &d.nuong(30.0)));
        assert!(ln <= 1e-6 && lt <= 1e-9 && ls <= 1e-6, "cắt {ts:?}: nướng lệch {ln:e}, tham số {lt:e}, sau ghép {ls:e}");
    }
}

/// Tác giả: nướng có trần số khung — tốc độ cực nhỏ / lặp cực lớn → ThamSoSai (và `nuong` trả clip rỗng), không OOM.
#[test]
fn nuong_chan_tran_so_khung() {
    let k = khung_gia(0, true, &[]);
    let mut d = DongThoiGian::moi();
    let c = d.them_clip(clip_con_lac_gia(&k, 30));
    let r = d.them_ray(false);
    d.them_doan(r, doan(c, 0.0, 1.0, 0.0));
    assert!(d.thu_nuong(30.0).is_ok());
    d.dat_toc_do(r, 0, 1e-9);
    assert!(matches!(d.thu_nuong(30.0), Err(LoiDong::ThamSoSai(_))));
    assert_eq!(d.nuong(30.0).so_khung, 0);
    d.dat_toc_do(r, 0, 1.0);
    d.dat_so_lap(r, 0, u32::MAX);
    assert!(matches!(d.thu_nuong(60.0), Err(LoiDong::ThamSoSai(_))));
    d.dat_so_lap(r, 0, 1);
    assert!(matches!(d.thu_nuong(1e12), Err(LoiDong::ThamSoSai(_))));
}
