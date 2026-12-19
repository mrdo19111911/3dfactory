//! Kiểm độc lập DONG-4.2 (agent kiểm): chạy — pha bay đo bằng điểm tì (ngưỡng 0,1 mm và 1 mm) ở 600/240/30 fps so tham số ± 2 %,
//! tốc độ (meta và thực), gối đáp 15–30°, T-trượt/T-chìm/T-lặp/T-đối-xứng/gia tốc ≤ 250, T-giới-hạn; lưới tham số; ca xấu.
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_tac::chay::chay;
use xuong_dong_tac::kieu::*;

fn ts(v: f64, s: f64, bay: f64, fps: f64, tai_cho: bool) -> ThamSo {
    ThamSo::moi(fps).dat("toc_do", v).dat("sai_buoc", s).dat("ti_le_bay", bay).dat("tai_cho", if tai_cho { 1.0 } else { 0.0 })
}
fn khung() -> BoKhung {
    khung_gia(0, true, &[])
}
/// Tỉ lệ khung mà cả hai chân ĐỀU rời đất (mọi điểm tì cao hơn `nguong` m) và danh sách khung đáp (rời → chạm) của chân trái.
fn pha_bay(k: &BoKhung, cd: &ChuyenDong, nguong: f64) -> (f64, Vec<usize>) {
    let tg = the_gioi_moi_khung(k, cd);
    let qd = |b: Ben| -> Vec<Vec<V3>> { diem_ti(k, b).iter().map(|d| quy_dao(&tg, d)).collect() };
    let (l, r) = (qd(Ben::Trai), qd(Ben::Phai));
    let xa = |q: &Vec<Vec<V3>>, f: usize| q.iter().all(|p| p[f].y - SAN > nguong);
    let n = cd.so_khung;
    let bay = (0..n).filter(|&f| xa(&l, f) && xa(&r, f)).count();
    let dap = (0..n).filter(|&f| xa(&l, (f + n - 1) % n) && !xa(&l, f)).collect();
    (bay as f64 / n as f64, dap)
}
fn goc_goi(k: &BoKhung, cd: &ChuyenDong, f: usize, ben: Ben) -> f64 {
    let w = xuong_dong::xoay_tg::the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(ben, t)).unwrap()].w_axis.truncate();
    let (u, v) = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg), p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg));
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}
fn doi_xung(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let n = cd.so_khung;
    let w: Vec<Vec<M4>> = (0..n).map(|f| xuong_dong::xoay_tg::the_gioi_d(k, cd, f)).collect();
    let g = |v: V3| V3::new(-v.x, v.y, v.z);
    let (mut mp, mut mh): (f64, f64) = (0.0, 0.0);
    for t in TenVrm::TAT_CA.into_iter().filter(|t| t.ben() == Some(Ben::Trai)) {
        let (Some(i), Some(j)) = (k.vrm_xuong(t), k.vrm_xuong(t.doi_ben())) else { continue };
        for f in 0..n {
            let (a, b) = (&w[f][i], &w[(f + n / 2) % n][j]);
            mp = mp.max((a.w_axis.truncate() - g(b.w_axis.truncate())).length() * 1e3);
            let (da, db) = (a.y_axis.truncate().normalize(), g(b.y_axis.truncate().normalize()));
            mh = mh.max(da.cross(db).length().atan2(da.dot(db)).to_degrees());
        }
    }
    (mp, mh)
}

#[test]
fn pha_bay_do_o_nhieu_fps() {
    let k = khung();
    println!("tham số (v, S, bay) | fps: pha bay đo (ngưỡng 0,1 mm / 1 mm), lệch so tham số");
    let (mut m600, mut m240, mut m30): (f64, f64, f64) = (0.0, 0.0, 0.0);
    for (v, s) in [(3.5, 1.0), (2.8, 0.8), (4.5, 1.2)] {
        for bay in [0.10, 0.15, 0.20, 0.25] {
            let mut dong = format!("({v}, {s}, {bay})");
            for (fps, acc) in [(600.0, &mut m600), (240.0, &mut m240), (30.0, &mut m30)] {
                let Ok(ra) = chay(&k, &ts(v, s, bay, fps, true)) else { dong += &format!(" | {fps}: Err"); continue };
                let (b1, _) = pha_bay(&k, &ra.cd, 1e-4);
                let (b2, _) = pha_bay(&k, &ra.cd, 1e-3);
                *acc = acc.max((b1 - bay).abs()).max((b2 - bay).abs());
                dong += &format!(" | {fps}: F={} {b1:.4}/{b2:.4} ({:+.4})", ra.cd.so_khung, b1 - bay);
            }
            println!("{dong}");
        }
    }
    println!("lệch pha bay lớn nhất: 600 fps {m600:.4}, 240 fps {m240:.4}, 30 fps {m30:.4} (tiêu chuẩn ± 0,02)");
    assert!(m600 <= 0.02 && m240 <= 0.02, "pha bay ở fps cao");
    println!("30 fps: lượng tử hoá 1 khung = 1/F ≈ 0,05 nên ± 2 % chỉ đo được ở fps cao");
}

#[test]
fn luoi_tham_so_30fps_moi_tieu_chuan() {
    let k = khung();
    let bang = bang_gioi_han();
    let (mut ok, mut err, mut xau) = (0, 0, 0);
    let (mut toc_min, mut toc_max, mut gt_max, mut goi_min, mut goi_max) = (f64::MAX, 0f64, 0f64, f64::MAX, 0f64);
    let (mut vuot_max, mut khung_vuot, mut gai_max) = (0f64, 0usize, 0f64);
    for v in [2.5, 3.5, 5.0] {
        for s in [0.7, 1.0, 1.4] {
            for bay in [0.10, 0.15, 0.25] {
                for tc in [true, false] {
                    let Ok(ra) = chay(&k, &ts(v, s, bay, 30.0, tc)) else { err += 1; continue };
                    ok += 1;
                    let toc = ra.cd.meta["toc_do"].parse::<f64>().unwrap();
                    let toc_thuc = 2.0 * s * 30.0 / ra.cd.so_khung as f64;
                    let (t, c, lp) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
                    let (dm, dd) = if tc { doi_xung(&k, &ra.cd) } else { (0.0, 0.0) };
                    let g = do_gia_toc_chi_tiet(&k, &ra.cd);
                    let (_, dap) = pha_bay(&k, &ra.cd, 1e-3);
                    let gd: Vec<f64> = dap.iter().map(|&f| goc_goi(&k, &ra.cd, f, Ben::Trai)).collect();
                    let vuot = kiem_chuyen_dong(&k, &ra.cd, &bang);
                    vuot_max = vuot_max.max(vuot.iter().map(|x| x.do_vuot).fold(0.0, f64::max));
                    khung_vuot += vuot.iter().map(|x| x.khung).collect::<std::collections::BTreeSet<_>>().len();
                    toc_min = toc_min.min(toc).min(toc_thuc);
                    toc_max = toc_max.max(toc).max(toc_thuc);
                    gt_max = gt_max.max(g.max);
                    gai_max = gai_max.max(g.gai);
                    for x in &gd { goi_min = goi_min.min(*x); goi_max = goi_max.max(*x); }
                    let dat = (2.5..=5.0).contains(&toc_thuc) && t <= 1.0 && c >= -0.5 && lp <= 1.5 && g.max <= 250.0 && dm <= 1.0 && dd <= 0.5 && gd.iter().all(|x| (15.0..=30.0).contains(x));
                    if !dat {
                        xau += 1;
                        println!("  KHÔNG ĐẠT v={v} S={s} bay={bay} tai_cho={tc}: F={} v_thực {toc_thuc:.2}, trượt {t:.3}, chìm {c:.3}, lặp {lp:.3}, gia tốc {:.1}, đối xứng {dm:.3}/{dd:.3}, gối đáp {gd:.1?}", ra.cd.so_khung, g.max);
                    }
                }
            }
        }
    }
    println!("lưới 3×3×3×2: {ok} sinh được, {err} Err; tốc độ {toc_min:.2}–{toc_max:.2} m/s; gia tốc max {gt_max:.1} m/s²; gối đáp {goi_min:.1}–{goi_max:.1}°; gai lớn nhất {gai_max:.2}; T-giới-hạn: {khung_vuot} (clip, khung) vượt, vượt lớn nhất {vuot_max:.2}°; {xau} ca không đạt");
}

#[test]
fn mac_dinh_va_ca_xau() {
    let k = khung();
    let ra = chay(&k, &ThamSo::moi(30.0)).unwrap();
    let (t, c, lp, g) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd), do_gia_toc_chi_tiet(&k, &ra.cd));
    println!("mặc định: F={} toc_do {} T-trượt {t:.4} T-chìm {c:.4} T-lặp {lp:.3} gia tốc {:.1} gai {:.2}", ra.cd.so_khung, ra.cd.meta["toc_do"], g.max, g.gai);
    assert!(t <= 1.0 && c >= -0.5 && lp <= 1.5 && g.max <= 250.0 && ra.cd.lap && ra.cd.so_khung % 2 == 0);
    use std::panic::catch_unwind;
    let mut panic = 0;
    for x in [ts(9.0, 1.0, 0.15, 30.0, true), ts(1.0, 1.0, 0.15, 30.0, true), ts(3.5, 0.2, 0.15, 30.0, true), ts(3.5, 1.0, 0.0, 30.0, true), ts(3.5, 1.0, 0.9, 30.0, true),
        ts(f64::NAN, 1.0, 0.15, 30.0, true), ts(3.5, f64::INFINITY, 0.15, 30.0, true), ts(3.5, 1.0, f64::NAN, 30.0, true), ts(3.5, 1.0, 0.15, 0.0, true), ts(3.5, 1.0, 0.15, f64::NAN, true), ts(3.5, 1.0, 0.15, 1e9, true)] {
        match catch_unwind(|| chay(&khung(), &x)) {
            Ok(r) => println!("tham số xấu → {}", if r.is_ok() { "Ok" } else { "Err" }),
            Err(_) => { panic += 1; println!("PANIC với tham số xấu") }
        }
    }
    // Khoảng sai_buoc: kế hoạch 0,8–2,0, mô tả tham số của code 0,7–1,4.
    for sb in [0.7, 0.8, 1.4, 1.5, 2.0] {
        let r = chay(&khung(), &ts(4.0, sb, 0.15, 30.0, true));
        println!("sai_buoc {sb} (v = 4): {}", match &r { Ok(x) => format!("Ok, F={}", x.cd.so_khung), Err(e) => format!("Err {e:?}") });
    }
    let thieu = khung_gia(0, false, &[TenVrm::LeftFoot]);
    assert!(chay(&thieu, &ThamSo::moi(30.0)).is_err());
    assert!(chay(&khung_gia(1, false, &[TenVrm::LeftToes, TenVrm::RightToes]), &ThamSo::moi(30.0)).is_ok(), "thiếu Toes");
    assert_eq!(panic, 0);
}

/// Tham số mới `ti_le_sai` (0,85–1,7 × dài chân, mặc định 1,22); `sai_buoc` mét vẫn nhận.
#[test]
fn ti_le_sai_moi() {
    let k = khung();
    let ra = chay(&k, &ThamSo::moi(30.0)).unwrap();
    let sb = ra.cd.meta["sai_buoc"].parse::<f64>().unwrap();
    let chan = 0.82045; // dài chân khung giả (đùi + ống)
    println!("mặc định: meta sai_buoc {sb:.4} m = {:.4} × dài chân", sb / chan);
    for ti in [0.85, 1.22, 1.7] {
        let r = chay(&k, &ThamSo::moi(30.0).dat("ti_le_sai", ti));
        println!("ti_le_sai {ti}: {}", match &r { Ok(x) => format!("Ok, sai_buoc {:.3} m, F={}", x.cd.meta["sai_buoc"].parse::<f64>().unwrap(), x.cd.so_khung), Err(e) => format!("Err {e:?}") });
    }
    for ti in [0.8, 1.8, f64::NAN] {
        assert!(chay(&k, &ThamSo::moi(30.0).dat("ti_le_sai", ti)).is_err(), "ti_le_sai {ti} phải Err");
    }
    assert!((sb / chan - 1.22).abs() < 0.01 && chay(&k, &ThamSo::moi(30.0).dat("sai_buoc", 1.0)).is_ok());
}

/// Đợt 5 (gót nhấc 0,35·c → 0,10·c): chạy MẶC ĐỊNH phải 0 khung vượt giới hạn khớp (ngưỡng 0,5° và 1e-4°) VÀ mọi tiêu chuẩn 4.2 còn giữ
/// (pha bay đo ở 600/240 fps ± 2 %, tốc độ 2,5–5, gối đáp 15–30°, T-trượt/chìm/lặp/đối xứng, gia tốc ≤ 250, gai ≤ 4).
#[test]
fn mac_dinh_0_vuot_va_tieu_chuan_con_giu() {
    let k = khung();
    let bang = bang_gioi_han();
    let ra = chay(&k, &ThamSo::moi(30.0)).unwrap();
    let vuot = kiem_chuyen_dong(&k, &ra.cd, &bang);
    let (v05, v4) = (vuot.iter().filter(|x| x.do_vuot > 0.5).count(), vuot.iter().filter(|x| x.do_vuot > 1e-4).count());
    let g = do_gia_toc_chi_tiet(&k, &ra.cd);
    let (_, dap) = pha_bay(&k, &ra.cd, 1e-3);
    let gd: Vec<f64> = dap.iter().map(|&f| goc_goi(&k, &ra.cd, f, Ben::Trai)).collect();
    let (dm, dd) = doi_xung(&k, &ra.cd);
    let (t, c, lp) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
    let toc = 2.0 * ra.cd.meta["sai_buoc"].parse::<f64>().unwrap() * 30.0 / ra.cd.so_khung as f64;
    println!("mặc định: {v05} vượt > 0,5°, {v4} vượt > 1e-4°; trượt {t:.4} chìm {c:.4} lặp {lp:.3} gia tốc {:.1} gai {:.3} đối xứng {dm:.4} mm / {dd:.4}°; gối đáp {gd:.1?}; tốc độ {toc:.3}", g.max, g.gai);
    let md = vuot.iter().map(|x| x.do_vuot).fold(0.0, f64::max);
    println!("  vượt lớn nhất {md:.4}° ({v4} mục > 1e-4° nhưng ≤ 0,5° — dưới ngưỡng T-giới-hạn 0,5°)");
    assert!(v05 == 0, "mặc định phải 0 khung vượt > 0,5° (được {v05})");
    assert!(t <= 1.0 && c >= -0.5 && lp <= 1.5 && g.max <= 250.0 && g.gai <= 4.0 && dm <= 1.0 && dd <= 0.5);
    assert!(!gd.is_empty() && gd.iter().all(|x| (15.0..=30.0).contains(x)) && (2.5..=5.0).contains(&toc));
    // Pha bay ở fps cao với MẶC ĐỊNH (ti_le_bay mặc định) ± 2 %.
    for fps in [600.0, 240.0] {
        let r = chay(&k, &ThamSo::moi(fps)).unwrap();
        let bay: f64 = r.cd.meta.get("ti_le_bay").and_then(|s| s.parse().ok()).unwrap_or(0.15);
        let (b, _) = pha_bay(&k, &r.cd, 1e-4);
        println!("mặc định @{fps} fps: F={} pha bay đo {b:.4} (tham số {bay}), lệch {:+.4}", r.cd.so_khung, b - bay);
        assert!((b - bay).abs() <= 0.02);
    }
}

/// Lưới tham số (v 2,5/3,5/5 × sải 0,85/1,22/1,7 × dài chân × bay × tại chỗ/tiến): đếm clip còn vượt giới hạn, và riêng góc xa (sải 1,4 m, v 5).
#[test]
fn luoi_ton_gioi_han_goc_xa() {
    let k = khung();
    let bang = bang_gioi_han();
    let chan = 0.82045;
    let (mut n, mut co_vuot, mut tong_k, mut max_do) = (0, 0, 0usize, 0f64);
    let mut vi_du = vec![];
    for v in [2.5, 3.5, 5.0] {
        for ti in [0.85, 1.0, 1.22, 1.45, 1.7] {
            for bay in [0.10, 0.15, 0.25] {
                for tc in [true, false] {
                    let t = ThamSo::moi(30.0).dat("toc_do", v).dat("ti_le_sai", ti).dat("ti_le_bay", bay).dat("tai_cho", if tc { 1.0 } else { 0.0 });
                    let Ok(ra) = chay(&k, &t) else { continue };
                    n += 1;
                    let vu = kiem_chuyen_dong(&k, &ra.cd, &bang);
                    let kh: std::collections::BTreeSet<_> = vu.iter().filter(|x| x.do_vuot > 0.5).map(|x| x.khung).collect();
                    let md = vu.iter().map(|x| x.do_vuot).fold(0.0, f64::max);
                    if !kh.is_empty() { co_vuot += 1; tong_k += kh.len(); max_do = max_do.max(md); if vi_du.len() < 6 { vi_du.push((v, (ti * chan * 100.0).round() / 100.0, bay, tc, kh.len(), (md * 100.0).round() / 100.0)); } }
                }
            }
        }
    }
    println!("lưới {n} clip: {co_vuot} clip còn vượt > 0,5° ({tong_k} khung tổng), vượt lớn nhất {max_do:.2}°; ví dụ (v, sải m, bay, tại chỗ, khung vượt, độ): {vi_du:?}");
    // Góc xa: sải 1,4 m, v 5.
    let xa = chay(&k, &ThamSo::moi(30.0).dat("toc_do", 5.0).dat("sai_buoc", 1.4)).unwrap();
    let vx = kiem_chuyen_dong(&k, &xa.cd, &bang);
    let khung_xa: std::collections::BTreeSet<_> = vx.iter().filter(|x| x.do_vuot > 0.5).map(|x| x.khung).collect();
    let ten: std::collections::BTreeSet<_> = vx.iter().filter(|x| x.do_vuot > 0.5).map(|x| format!("{:?}", x.xuong)).collect();
    println!("GÓC XA sải 1,4 m, v 5 (F = {}): {} khung vượt > 0,5°, {} (xương, khung) mục vượt, vượt lớn nhất {:.2}°, xương: {ten:?}", xa.cd.so_khung, khung_xa.len(), vx.iter().filter(|x| x.do_vuot > 0.5).count(), vx.iter().map(|x| x.do_vuot).fold(0.0, f64::max));
}
