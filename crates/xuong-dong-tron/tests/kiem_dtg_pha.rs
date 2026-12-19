//! Kiểm độc lập DONG-5.5 vòng 2 (đợt 6): thử PHÁ cách mã hoá "dốc nối tiếp" bằng dấu âm của tron_vao/tron_ra.
//! Cắt nhiều lần trong cùng vùng dốc, cắt rồi xoá / dời một nửa, tron âm do người dùng nhập, JSON giữ dấu,
//! ray cộng cắt đúng biên khung, trần `thu_nuong`.
use xuong_dong::gia::khung_gia;
use xuong_dong_tron::gia::clip_con_lac_gia;
use xuong_dong_tron::kieu::*;

fn doan(nguon: usize, vao: f64, ra: f64, bat_dau: f64) -> DoanClip {
    DoanClip { nguon, vao, ra, bat_dau, toc_do: 1.0, so_lap: 1, tron_vao: 0.0, tron_ra: 0.0 }
}
fn lech(a: &ChuyenDong, b: &ChuyenDong) -> f64 {
    assert_eq!((a.so_khung, a.so_xuong), (b.so_khung, b.so_xuong), "số khung/xương");
    let q = a.xoay.iter().zip(&b.xoay).map(|(x, y)| { let (x, y) = (x.as_dquat(), y.as_dquat()); (x - y).length().min((x + y).length()) });
    let t = a.tinh_tien.iter().zip(&b.tinh_tien).map(|(x, y)| (x.as_dvec3() - y.as_dvec3()).length());
    q.chain(t).fold(0.0, f64::max)
}
fn ghep_het(d: &mut DongThoiGian) {
    for r in 0..d.ray.len() {
        while (0..d.ray[r].doan.len()).any(|i| d.ghep(r, i)) {}
    }
}
/// Hai clip khác nhau để trọng số trộn có ảnh hưởng; ray 0 = a, ray 1 = b trộn vào/ra 0,5 (hoặc ray cộng).
fn dung(cong: bool, so_lap: u32, toc: f64) -> DongThoiGian {
    let k = khung_gia(2, true, &[]);
    let mut d = DongThoiGian::moi();
    let a = d.them_clip(clip_con_lac_gia(&k, 61));
    let mut cb = clip_con_lac_gia(&k, 61);
    cb.xoay.iter_mut().for_each(|q| *q = (glam::Quat::from_rotation_y(0.5) * *q).normalize());
    let b = d.them_clip(cb);
    let r0 = d.them_ray(false);
    d.them_doan(r0, doan(a, 0.0, 2.0, 0.0));
    let r1 = d.them_ray(cong);
    d.them_doan(r1, DoanClip { tron_vao: 0.5, tron_ra: 0.5, so_lap, toc_do: toc, ..doan(b, 0.0, 2.0, 0.0) });
    d
}

#[test]
fn cat_nhieu_lan_trong_cung_vung_doc() {
    for (cong, lap, toc) in [(false, 1, 1.0), (true, 1, 1.0), (false, 3, 1.0), (false, 2, 1.3)] {
        let goc = dung(cong, lap, toc);
        let n0 = goc.nuong(30.0);
        let tong = goc.ray[1].doan[0].so_lap as f64 * 2.0 / toc;
        let mut tot = 0f64;
        // dày đặc trong vùng dốc vào (0..0,5), dốc ra (tong−0,5..tong), kể cả sát biên và cắt lại điểm đã cắt
        for ts in [vec![0.1, 0.2, 0.3, 0.4], vec![0.4, 0.3, 0.2, 0.1], vec![0.05, 0.4999, 0.5001, 0.9], vec![tong - 0.45, tong - 0.3, tong - 0.1], vec![0.25, 0.25, 0.26, 0.2500000001]] {
            let mut d = goc.clone();
            for &t in &ts { d.cat(1, t); }
            let ln = lech(&n0, &d.nuong(30.0));
            let mut e = d.clone();
            ghep_het(&mut e);
            let ls = lech(&n0, &e.nuong(30.0));
            tot = tot.max(ln);
            assert!(ln <= 1e-8 && ls <= 1e-8, "cong={cong} lap={lap} toc={toc} cắt {ts:?}: nướng lệch {ln:e}, sau ghép {ls:e}");
            assert_eq!(e.ray[1].doan.len(), 1, "cong={cong} lap={lap} cắt {ts:?}: ghép không về 1 đoạn ({} đoạn)", e.ray[1].doan.len());
            let (g, h) = (&goc.ray[1].doan[0], &e.ray[1].doan[0]);
            for (u, v) in [(g.vao, h.vao), (g.ra, h.ra), (g.bat_dau, h.bat_dau), (g.toc_do, h.toc_do), (g.tron_vao, h.tron_vao), (g.tron_ra, h.tron_ra)] {
                assert!((u - v).abs() <= 1e-9, "cong={cong} lap={lap} toc={toc} cắt {ts:?}: tham số {g:?} vs {h:?}");
            }
            assert_eq!((g.so_lap, g.nguon), (h.so_lap, h.nguon));
        }
        println!("cong={cong} lap={lap} toc={toc}: nướng hai nửa chưa ghép lệch ≤ {tot:e} (đầu ra f32)");
    }
}

/// Cắt rồi xoá một nửa / dời một nửa: trọng số phần còn lại phải hợp lý (không NaN, trong [0,1] → quaternion chuẩn),
/// và phần còn lại ở vùng chưa bị xoá phải = gốc.
#[test]
fn cat_roi_xoa_hoac_doi_mot_nua() {
    let goc = dung(false, 1, 1.0);
    let n0 = goc.nuong(30.0);
    let nf = n0.so_khung;
    let nb = n0.so_xuong;
    let sach = |c: &ChuyenDong| c.xoay.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-4);
    // (1) cắt ở 0,3 (trong dốc vào) rồi xoá nửa đầu: nửa sau còn lại từ 0,3. Đoạn t ≥ 0,5 của nướng = gốc.
    let mut d = goc.clone();
    d.cat(1, 0.3);
    let nua_sau = d.ray[1].doan[1].clone();
    println!("sau cắt 0,3: nửa sau = {nua_sau:?}");
    d.ray[1].doan.remove(0);
    let n = d.nuong(30.0);
    assert!(sach(&n) && n.so_khung == nf);
    let tu = (0.5f64 * 30.0).ceil() as usize;
    let sai: f64 = (tu * nb..nf * nb).map(|i| (n.xoay[i].as_dquat() - n0.xoay[i].as_dquat()).length().min((n.xoay[i].as_dquat() + n0.xoay[i].as_dquat()).length())).fold(0.0, f64::max);
    println!("xoá nửa đầu (dốc vào): lệch ở t ≥ 0,5 = {sai:e}; tron_vao còn lại {}", d.ray[1].doan[0].tron_vao);
    assert!(sai <= 1e-8, "vùng không bị xoá phải = gốc: {sai:e}");
    // (2) cắt ở 1,7 (trong dốc ra) rồi xoá nửa sau.
    let mut d = goc.clone();
    d.cat(1, 1.7);
    d.ray[1].doan.pop();
    let n = d.nuong(30.0);
    assert!(sach(&n));
    // (3) dời nửa sau sang chỗ khác (không còn liền): dốc không được "rơi" sang chỗ khác, không NaN.
    let mut d = goc.clone();
    d.cat(1, 0.3);
    d.ray[1].doan[1].bat_dau += 10.0;
    let n = d.nuong(30.0);
    assert!(sach(&n));
    println!("dời nửa sau +10 s: {} khung, tron_vao nửa sau = {} (âm, đứng riêng nên không còn dốc)", n.so_khung, d.ray[1].doan[1].tron_vao);
    // (4) đổi chỗ hai nửa trong vec (đảo thứ tự) → nướng không panic.
    let mut d = goc.clone();
    d.cat(1, 1.0);
    d.ray[1].doan.reverse();
    assert!(sach(&d.nuong(30.0)));
}

/// tron âm do người dùng nhập vào đoạn đứng riêng / đoạn kề đoạn có dốc dương: không panic, không NaN, không đổi trọng số bất hợp lý.
#[test]
fn tron_am_nguoi_dung_nhap() {
    let k = khung_gia(2, true, &[]);
    let mut d = DongThoiGian::moi();
    let a = d.them_clip(clip_con_lac_gia(&k, 61));
    let r = d.them_ray(false);
    d.them_doan(r, DoanClip { tron_vao: -0.5, tron_ra: -0.5, ..doan(a, 0.0, 2.0, 0.0) });
    d.them_doan(r, DoanClip { tron_vao: -0.7, tron_ra: -0.2, ..doan(a, 0.0, 1.0, 2.0) });
    let n = d.nuong(30.0);
    assert!(n.xoay.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-4) && n.so_khung == 91, "{}", n.so_khung);
    // Đoạn đứng riêng tron âm ⇒ không dốc ⇒ trọng số 1 ở mọi khung: nướng = clip nguồn (lấy mẫu).
    let mut e = DongThoiGian::moi();
    let a2 = e.them_clip(clip_con_lac_gia(&k, 61));
    let r2 = e.them_ray(false);
    e.them_doan(r2, doan(a2, 0.0, 2.0, 0.0));
    e.them_doan(r2, doan(a2, 0.0, 1.0, 2.0));
    let ne = e.nuong(30.0);
    let l = lech(&n, &ne);
    println!("tron âm nhập tay (đoạn riêng + đoạn liền kề): nướng so với không tron lệch {l:e}");
    // Đoạn thứ 2 tron_ra âm ở CUỐI ray (không có đoạn sau): không dốc.
    assert!(l <= 1e-8, "tron âm ở đoạn không có dốc kề lại tạo dốc/ đổi nướng: {l:e}");
    // Âm cực lớn / -0.0 / âm vô cực: hop_le chặn vô cực; âm cực lớn không panic.
    for x in [-1e300, -0.0, -1e-300] {
        let mut f = DongThoiGian::moi();
        let c = f.them_clip(clip_con_lac_gia(&k, 31));
        let r = f.them_ray(false);
        f.them_doan(r, doan(c, 0.0, 1.0, 0.0));
        f.them_doan(r, DoanClip { tron_vao: x, tron_ra: x, ..doan(c, 0.0, 1.0, 1.0) });
        f.cat(r, 0.5);
        f.cat(r, 1.5);
        assert!(f.nuong(30.0).xoay.iter().all(|q| q.is_finite()), "tron = {x}");
    }
}

#[test]
fn json_giu_dau_am() {
    let mut d = dung(false, 2, 1.0);
    d.cat(1, 0.2);
    d.cat(1, 0.9);
    d.cat(1, 2.0);
    d.cat(1, 3.8);
    let dau_am = d.ray[1].doan.iter().filter(|x| x.tron_vao < 0.0 || x.tron_ra < 0.0).count();
    let s = d.luu_json();
    let e = DongThoiGian::doc_json(&s).unwrap();
    assert_eq!(d.ray, e.ray, "ray đọc lại ≠ ghi ({dau_am} đoạn có tron âm)");
    assert_eq!(lech(&d.nuong(30.0), &e.nuong(30.0)), 0.0);
    println!("JSON: {} đoạn, {dau_am} đoạn mang dấu âm, đọc lại giống hệt", d.ray[1].doan.len());
    assert!(dau_am > 0);
}

/// Ray cộng, cắt đúng biên khung (k/30) và lệch ±1e-10 quanh biên: không khung nào bị cộng hai lần / mất.
#[test]
fn ray_cong_cat_dung_bien_khung() {
    let goc = dung(true, 1, 1.0);
    let n0 = goc.nuong(30.0);
    let mut max_l = 0f64;
    for k in [3, 15, 30, 45, 59] {
        for dt in [0.0, 1e-10, -1e-10, 1e-8, -1e-8] {
            let t = k as f64 / 30.0 + dt;
            let mut d = goc.clone();
            d.cat(1, t);
            let l = lech(&n0, &d.nuong(30.0));
            max_l = max_l.max(l);
            assert!(l <= 1e-8, "ray cộng cắt tại {t:.12}: nướng lệch {l:e}");
        }
    }
    println!("ray cộng, cắt ở biên khung ±1e-8: nướng lệch ≤ {max_l:e}");
}

/// Trần thu_nuong: tốc độ tí hon, số lặp cực lớn, fps cực lớn, nhiều xương → Err (không xin bộ nhớ, không treo).
#[test]
fn thu_nuong_chan_tran() {
    let k = khung_gia(2, true, &[]);
    let mk = |toc: f64, lap: u32| {
        let mut d = DongThoiGian::moi();
        let c = d.them_clip(clip_con_lac_gia(&k, 31));
        let r = d.them_ray(false);
        d.them_doan(r, DoanClip { toc_do: toc, so_lap: lap, ..doan(c, 0.0, 1.0, 0.0) });
        d
    };
    let t = std::time::Instant::now();
    assert!(mk(1e-9, 1).thu_nuong(30.0).is_err(), "tốc độ 1e-9");
    assert!(mk(1e-300, 1).thu_nuong(30.0).is_err(), "tốc độ 1e-300");
    assert!(mk(1.0, u32::MAX).thu_nuong(30.0).is_err(), "lặp u32::MAX");
    assert!(mk(1.0, 1).thu_nuong(1e12).is_err(), "fps 1e12");
    assert!(mk(1e-9, u32::MAX).thu_nuong(30.0).is_err(), "tốc độ 1e-9 × lặp u32::MAX");
    assert!(mk(f64::MIN_POSITIVE, 1).thu_nuong(30.0).is_err());
    assert_eq!(mk(1e-9, 1).nuong(30.0).so_khung, 0, "nuong() phải trả rỗng khi quá trần");
    let mut d = mk(1e-9, 5);
    d.cat(0, 1e8);
    d.cat(0, 5e8);
    assert!(d.thu_nuong(30.0).is_err());
    // sát trần nhưng hợp lệ: 1e5 s × 30 fps = 3e6 khung > 1e6 → Err; 30 000 s × 30 = 9e5 khung × 17 xương < 2e7 → Ok (có thể chậm)
    assert!(mk(1.0, 100_000).thu_nuong(30.0).is_err());
    println!("các ca vượt trần xong trong {:.2} s", t.elapsed().as_secs_f64());
    assert!(t.elapsed().as_secs_f64() < 5.0, "chặn trần phải nhanh");
}
