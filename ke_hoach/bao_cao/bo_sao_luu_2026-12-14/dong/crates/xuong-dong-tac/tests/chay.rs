//! DONG-4.2: chạy — pha bay đo được = tham số ± 2% chu kỳ; tốc độ 2,5–5 m/s; gối chân đáp 15–30°; T-truot ≤ 1 mm;
//! T-chim ≥ −0,5 mm; T-lap ≤ 1,5; T-doi-xung ≤ 1 mm / 0,5°; gia tốc ≤ 250 m/s². Lưới tham số × 4 khung giả.

use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::kieu::{do_chim, do_gia_toc, do_lap, do_truot};
use xuong_dong_tac::chay::tham_so_buoc_chay;
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

fn ts(v: f64, s: f64, bay: f64, fps: f64, tai_cho: bool) -> ThamSo {
    ThamSo::moi(fps).dat("toc_do", v).dat("sai_buoc", s).dat("ti_le_bay", bay).dat("tai_cho", if tai_cho { 1.0 } else { 0.0 })
}

/// Tỉ lệ khung mà MỌI điểm tì của cả hai chân cao hơn 0,1 mm (pha bay).
fn ti_le_bay_do(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    let tg = the_gioi_moi_khung(k, cd);
    let qd: Vec<Vec<V3>> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(k, b)).map(|d| quy_dao(&tg, &d)).collect();
    let bay = (0..cd.so_khung).filter(|&f| qd.iter().all(|q| q[f].y - SAN > 1e-4)).count();
    bay as f64 / cd.so_khung as f64
}

/// Góc gối tuyệt đối (độ) của chân `ben` ở khung `f`.
fn goc_goi(k: &BoKhung, cd: &ChuyenDong, f: usize, ben: Ben) -> f64 {
    let w = the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(ben, t)).unwrap()].w_axis.truncate();
    let (a, b, c) = (p(TenVrm::LeftUpperLeg), p(TenVrm::LeftLowerLeg), p(TenVrm::LeftFoot));
    let (u, v) = (b - a, c - b);
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}

/// Đối xứng trái ↔ phản chiếu phải lệch nửa chu kỳ (mm, độ); clip tại chỗ.
fn doi_xung(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let n = cd.so_khung;
    let w: Vec<Vec<M4>> = (0..n).map(|f| the_gioi_d(k, cd, f)).collect();
    let g = |v: V3| V3::new(-v.x, v.y, v.z);
    let (mut mp, mut mh): (f64, f64) = (0.0, 0.0);
    for t in TenVrm::TAT_CA.into_iter().filter(|t| t.ben() == Some(Ben::Trai)) {
        let (Some(i), Some(j)) = (k.vrm_xuong(t), k.vrm_xuong(t.doi_ben())) else { continue };
        for f in 0..n {
            let (a, b) = (&w[f][i], &w[(f + n / 2) % n][j]);
            mp = mp.max((a.w_axis.truncate() - g(b.w_axis.truncate())).length());
            let (da, db) = (a.y_axis.truncate(), g(b.y_axis.truncate()));
            mh = mh.max(da.cross(db).length().atan2(da.dot(db)));
        }
    }
    (mp * 1000.0, mh.to_degrees())
}

#[test]
fn pha_bay_va_goi_dap_do_o_fps_cao() {
    let k = &cac_khung_gia()[0].1;
    let mut lech_bay: f64 = 0.0;
    let (mut goi_min, mut goi_max) = (f64::INFINITY, 0.0f64);
    for v in [2.5, 3.5, 5.0] {
        for s in [0.7, 1.0, 1.4] {
            for bay in [0.10, 0.15, 0.20, 0.25] {
                let ra = chay(k, &ts(v, s, bay, 600.0, true)).unwrap();
                let n = ra.cd.so_khung;
                let b = ti_le_bay_do(k, &ra.cd);
                lech_bay = lech_bay.max((b - bay).abs());
                // Khung đáp gót: trái t = 1 − dap_got, phải t = 0,5 − dap_got.
                let d = tham_so_buoc_chay(bay).dap_got;
                let fl = ((1.0 - d) * n as f64).round() as usize % n;
                let fr = ((0.5 - d) * n as f64).round() as usize % n;
                let (gl, gr) = (goc_goi(k, &ra.cd, fl, Ben::Trai), goc_goi(k, &ra.cd, fr, Ben::Phai));
                println!("v={v} S={s} bay={bay}: F={n}, bay đo {b:.4}, gối đáp {gl:.2}° / {gr:.2}°");
                goi_min = goi_min.min(gl.min(gr));
                goi_max = goi_max.max(gl.max(gr));
            }
        }
    }
    println!("pha bay lệch max {lech_bay:.4} chu kỳ; gối đáp {goi_min:.2}°…{goi_max:.2}°");
    assert!(lech_bay <= 0.02, "pha bay lệch {lech_bay}");
    assert!(goi_min >= 15.0 && goi_max <= 30.0, "gối đáp {goi_min}…{goi_max}");
}

#[test]
fn tieu_chuan_30_fps_moi_khung() {
    let mut xau = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, f64::INFINITY);
    for (ten, k) in cac_khung_gia() {
        for v in [2.5, 3.5, 5.0] {
            for s in [0.7, 1.0, 1.4] {
                for bay in [0.10, 0.15, 0.25] {
                    for tai_cho in [true, false] {
                        let ra = chay(&k, &ts(v, s, bay, 30.0, tai_cho)).unwrap();
                        let toc: f64 = ra.cd.meta["toc_do"].parse().unwrap();
                        let (truot, chim, lap) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
                        let (gt, gai) = do_gia_toc(&k, &ra.cd);
                        let (dx, dh) = if tai_cho { doi_xung(&k, &ra.cd) } else { (0.0, 0.0) };
                        assert!((2.5..=5.0).contains(&toc), "{ten} v={v} S={s}: tốc độ {toc}");
                        xau = (xau.0.max(truot), xau.1.max(lap), xau.2.max(gt), xau.3.max(gai), xau.4.max(dx), xau.5.max(dh), xau.6.min(chim));
                        assert!(truot <= 1.0 && chim >= -0.5 && lap <= 1.5 && gt <= 250.0 && dx <= 1.0 && dh <= 0.5,
                            "{ten} v={v} S={s} bay={bay} tai_cho={tai_cho}: trượt {truot} chìm {chim} lặp {lap} gia tốc {gt} đối xứng {dx} mm {dh}°");
                    }
                }
            }
        }
    }
    println!(
        "xấu nhất (4 khung × 27 bộ × tai_cho T/F): trượt {:.4} mm, chìm {:.4} mm, lặp {:.3}, gia tốc {:.1} m/s² (gai {:.2}), đối xứng {:.2e} mm / {:.2e}°",
        xau.0, xau.6, xau.1, xau.2, xau.3, xau.4, xau.5
    );
}

/// Giới hạn khớp (quyết định điều phối 2026-12-11: chạy mặc định phải 0 khung vượt > 0,5°); lưới tham số chỉ in số.
#[test]
fn gioi_han_khop() {
    let bang = bang_gioi_han();
    for (ten, k) in cac_khung_gia() {
        let ra = chay(&k, &ThamSo::moi(30.0)).unwrap();
        let vuot: Vec<_> = kiem_chuyen_dong(&k, &ra.cd, &bang).into_iter().filter(|v| v.do_vuot > 0.5).collect();
        assert!(vuot.is_empty(), "{ten}: chạy mặc định vượt {vuot:?}");
        let mut xau: (f64, String) = (0.0, String::new());
        for v in [2.5, 3.5, 5.0] {
            for s in [0.7, 1.0, 1.4] {
                for bay in [0.10, 0.15, 0.25] {
                    let ra = chay(&k, &ts(v, s, bay, 30.0, true)).unwrap();
                    for x in kiem_chuyen_dong(&k, &ra.cd, &bang) {
                        if x.do_vuot > xau.0 {
                            xau = (x.do_vuot, format!("v={v} S={s} bay={bay} {:?} khung {}", k.vrm_cua(x.xuong), x.khung));
                        }
                    }
                }
            }
        }
        println!("{ten:15}: chạy mặc định 0 vượt; lưới 27 bộ vượt lớn nhất {:.2}° ({})", xau.0, xau.1);
    }
}

#[test]
fn sai_theo_dai_chan() {
    use xuong_dong_tac::chay::sai_tu_tham_so;
    let k = &cac_khung_gia()[0].1;
    let p = |t: TenVrm| dau_nghi(k, k.vrm_xuong(t).unwrap());
    let dai = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg)).length() + (p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg)).length();
    let ts = ThamSo::moi(30.0);
    assert!((sai_tu_tham_so(k, &ts).unwrap() - 1.22 * dai).abs() < 1e-12, "mặc định 1,22 × dài chân");
    assert!((sai_tu_tham_so(k, &ts.clone().dat("ti_le_sai", 0.85)).unwrap() - 0.85 * dai).abs() < 1e-12);
    for s in [0.7, 1.0, 1.4] {
        assert_eq!(sai_tu_tham_so(k, &ts.clone().dat("sai_buoc", s)), Ok(s), "{s} m hợp lệ trên khung giả {dai:.4} m");
    }
    for s in [0.6, 1.5] {
        assert!(matches!(sai_tu_tham_so(k, &ts.clone().dat("sai_buoc", s)), Err(LoiDong::ThamSoSai(_))), "{s} m");
    }
    assert!(matches!(sai_tu_tham_so(k, &ts.clone().dat("sai_buoc", 1.0).dat("ti_le_sai", 1.2)), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(chay(k, &ts.clone().dat("ti_le_sai", 2.0)), Err(LoiDong::ThamSoSai(_))));
}

#[test]
fn loi_va_bo_sinh() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(chay(k, &ThamSo::moi(30.0).dat("toc_do", 9.0)), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(chay(k, &ThamSo::moi(f64::NAN)), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(chay(k, &ThamSo::moi(30.0).dat("ti_le_bay", f64::NAN)), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert_eq!(chay(&thieu, &ThamSo::moi(30.0)).unwrap_err(), LoiDong::ThieuXuong(vec![TenVrm::LeftFoot]));
    let ra = Chay.sinh(k, &ThamSo::moi(30.0)).unwrap();
    assert!(ra.cd.lap && ra.cd.so_khung % 2 == 0 && !ra.cham.is_empty());
}
