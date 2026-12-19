//! DONG-3.1: đi bộ có đáp gót — so golden THẾ GIỚI (`vang/dong/di_bo_*_chot_sau.npz`: 3 bộ tham số × tai_cho T/F
//! + 2 khung khác) ≤ 2e-5 m / 1e-4 rad; meta; T-truot, T-chim, T-lap, T-doi-xung, T-gioi-han; thời gian / clip.

use std::time::Instant;

use xuong_dong::gia::khung_tu_nghi;
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_tac::kieu::*;
use xuong_vang::kieu::Vang;

const CA: [&str; 8] = [
    "di_bo_p1_tai_cho_chot_sau", "di_bo_p1_tien_chot_sau", "di_bo_p2_tai_cho_chot_sau", "di_bo_p2_tien_chot_sau",
    "di_bo_p3_tai_cho_chot_sau", "di_bo_p3_tien_chot_sau", "di_bo_h0_thieu_chot_sau", "di_bo_h1_ngon_chot_sau",
];

fn khung_vang(v: &Vang) -> BoKhung {
    let ten = v.chuoi("vao.khung.ten").unwrap();
    let cha: Vec<Option<usize>> = v.i64("vao.khung.cha").unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
    let a = v.f64("vao.khung.nghi").unwrap();
    let nghi: Vec<M4> = (0..ten.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
    let dai = v.f64("vao.khung.dai").unwrap();
    let vt = v.chuoi("vao.khung.vrm_ten").unwrap();
    let vx = v.i64("vao.khung.vrm_xuong").unwrap();
    let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).filter_map(|(t, &i)| Some((TenVrm::tu_ten(t)?, i as usize))).collect();
    khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv).unwrap()
}

/// Đọc số/bool từ chuỗi JSON phẳng `{"k": v, ...}` (đủ cho tham_so_json của golden).
fn json(s: &str, k: &str) -> Option<String> {
    let i = s.find(&format!("\"{k}\":"))? + k.len() + 3;
    Some(s[i..].split([',', '}']).next()?.trim().to_string())
}

fn tham_so(v: &Vang) -> ThamSoDiBo {
    let s = &v.chuoi("vao.tham_so_json").unwrap()[0];
    let d = ThamSoDiBo::default();
    let so = |k: &str, md: f64| json(s, k).map_or(md, |x| x.parse().unwrap());
    ThamSoDiBo {
        toc_do: so("toc_do", d.toc_do),
        sai_buoc: so("sai_buoc", d.sai_buoc),
        fps: so("fps", d.fps),
        tai_cho: json(s, "tai_cho").map_or(d.tai_cho, |x| x == "true"),
        goi_tru: false,
    }
}

/// Lệch (vị trí m, hướng rad) giữa `cd` của Rust và golden ra.cd.the_gioi.* (đầu, đuôi, 3 trục).
fn lech_the_gioi(k: &BoKhung, cd: &ChuyenDong, v: &Vang) -> (f64, f64) {
    let (dau, duoi, xo) = (v.f64("ra.cd.the_gioi.dau").unwrap(), v.f64("ra.cd.the_gioi.duoi").unwrap(), v.f64("ra.cd.the_gioi.xoay").unwrap());
    let b = k.so_xuong();
    let (mut mp, mut mh): (f64, f64) = (0.0, 0.0);
    for f in 0..cd.so_khung {
        let w = the_gioi_d(k, cd, f);
        for i in 0..b {
            let o = f * b + i;
            let p = w[i].w_axis.truncate();
            let r = M3::from_mat4(w[i]);
            mp = mp.max((p - V3::from_slice(&dau[3 * o..])).length());
            mp = mp.max((p + r.y_axis * k.xuong[i].dai as f64 - V3::from_slice(&duoi[3 * o..])).length());
            for j in 0..3 {
                let g = V3::new(xo[9 * o + j], xo[9 * o + 3 + j], xo[9 * o + 6 + j]);
                mh = mh.max(r.col(j).cross(g).length().atan2(r.col(j).dot(g)));
            }
        }
    }
    (mp, mh)
}

#[test]
fn vang_tam_ca_the_gioi_va_meta() {
    for ca in CA {
        let v = xuong_vang::nap::nap("dong", ca).unwrap().unwrap_or_else(|| panic!("thiếu {ca}"));
        let k = khung_vang(&v);
        let ra = di_bo(&k, &tham_so(&v)).unwrap();
        assert_eq!(ra.cd.so_khung as f64, v.f64("ra.so_khung").unwrap()[0], "{ca}");
        assert!(ra.cd.lap);
        let (mp, mh) = lech_the_gioi(&k, &ra.cd, &v);
        let lech_meta = |m: &str| (ra.cd.meta[m].parse::<f64>().unwrap() - v.f64(&format!("ra.meta.{m}")).unwrap()[0]).abs();
        let lm = ["toc_do", "sai_buoc", "ti_le_cham", "ti_le_phang", "ti_le_dap_got", "quang_duong_chu_ky"]
            .into_iter()
            .map(lech_meta)
            .fold(0.0, f64::max);
        let lh = lech_meta("ha_hong");
        let tc = v.f64("ra.meta.tai_cho").map(|x| x[0] != 0.0).or_else(|_| v.i64("ra.meta.tai_cho").map(|x| x[0] != 0)).unwrap();
        assert_eq!(ra.cd.meta["tai_cho"], tc.to_string());
        println!("{ca:28} F={:3}: vị trí lệch {mp:.2e} m, hướng {mh:.2e} rad, meta lệch {lm:.2e}, ha_hong lệch {lh:.2e}", ra.cd.so_khung);
        assert!(mp <= 2e-5 && mh <= 1e-4, "{ca}: G-golden vị trí {mp:e} / hướng {mh:e}");
        assert!(lm < 1e-9, "{ca}: meta lệch {lm:e}");
        // ha_hong tính qua khung f32 (BoKhung) nên chỉ tới ~1e-8: ngưỡng riêng 1e-7 (quyết định điều phối theo uỷ
        // quyền người dùng, 2026-12-11).
        assert!(lh < 1e-7, "{ca}: ha_hong lệch {lh:e}");
    }
}

/// Đối xứng: khớp trái ở khung f so với phản chiếu (x → −x) khớp phải ở khung f + F/2 (tại chỗ). (mm, độ).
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
fn tieu_chuan_tren_khung_gia() {
    let bang = bang_gioi_han();
    for (ten, k) in xuong_dong_tac::gia::cac_khung_gia() {
        for (toc, sai, fps) in [(1.2, 0.65, 30.0), (0.9, 0.55, 30.0), (1.6, 0.75, 24.0)] {
            for tai_cho in [true, false] {
                let ts = ThamSoDiBo { toc_do: toc, sai_buoc: sai, fps, tai_cho, goi_tru: false };
                let t0 = Instant::now();
                let ra = di_bo(&k, &ts).unwrap();
                let ms = t0.elapsed().as_secs_f64() * 1e3;
                let (truot, chim, lap) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
                let ds_vuot: Vec<_> = kiem_chuyen_dong(&k, &ra.cd, &bang).into_iter().filter(|v| v.do_vuot > 0.5).collect();
                let vuot = ds_vuot.iter().map(|v| v.khung).collect::<std::collections::BTreeSet<_>>().len();
                let vuot_max = ds_vuot.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
                let xuong_vuot: std::collections::BTreeSet<_> = ds_vuot.iter().filter_map(|v| k.vrm_cua(v.xuong)).collect();
                let (dx_mm, dx_do) = if tai_cho { doi_xung(&k, &ra.cd) } else { (0.0, 0.0) };
                println!(
                    "{ten:15} v={toc} S={sai} fps={fps} tai_cho={tai_cho:5}: trượt {truot:.4} mm, chìm {chim:.4} mm, lặp {lap:.3}, \
                     đối xứng {dx_mm:.2e} mm / {dx_do:.2e}°, {vuot} khung vượt giới hạn (max {vuot_max:.2}° ở {xuong_vuot:?}), {ms:.1} ms, \
                     {} khoảng chạm",
                    ra.cham.len()
                );
                assert!(truot <= 1.0, "T-truot {truot}");
                assert!(chim >= -0.5, "T-chim {chim}");
                assert!(lap <= 1.5, "T-lap {lap}");
                assert!(dx_mm <= 1.0 && dx_do <= 0.5, "T-doi-xung {dx_mm} mm {dx_do}°");
                // T-gioi-han chấm ở `gioi_han_di_bo` (S ≤ 0,65); ở đây chỉ khoá để không xấu thêm (sải 0,75 còn "tồn").
                assert!(vuot_max <= 16.0 && xuong_vuot.iter().all(|t| matches!(t, TenVrm::LeftFoot | TenVrm::RightFoot)), "giới hạn xấu thêm");
                assert_eq!(ra.cham.len(), if k.vrm_xuong(TenVrm::LeftToes).is_some() { 6 } else { 4 });
            }
        }
    }
}

#[test]
fn loi_dau_vao() {
    let k = &xuong_dong_tac::gia::cac_khung_gia()[0].1;
    for ts in [
        ThamSoDiBo { toc_do: 0.0, ..Default::default() },
        ThamSoDiBo { sai_buoc: -1.0, ..Default::default() },
        ThamSoDiBo { fps: f64::NAN, ..Default::default() },
        ThamSoDiBo { toc_do: 1e-12, ..Default::default() },
    ] {
        assert!(matches!(di_bo(k, &ts), Err(LoiDong::ThamSoSai(_))), "{ts:?}");
    }
    assert!(matches!(di_bo(k, &ThamSoDiBo { sai_buoc: 3.0, ..Default::default() }), Err(LoiDong::NgoaiTam(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert_eq!(di_bo(&thieu, &ThamSoDiBo::default()).unwrap_err(), LoiDong::ThieuXuong(vec![TenVrm::LeftFoot]));
}

/// T-gioi-han (quyết định điều phối 2026-12-11, cổ chân gập mu nâng 20° → 30°): CHẤM bộ mặc định (v 1,2; S 0,65) và
/// sải ngắn (v 0,9; S 0,55): 0 khung vượt > 0,5°. Sải dài (v 1,6; S 0,75; fps 24) chỉ in số "tồn" — không sửa chuyển
/// động vì phải giữ G-golden Python.
#[test]
fn gioi_han_di_bo() {
    let bang = bang_gioi_han();
    for (ten, k) in xuong_dong_tac::gia::cac_khung_gia() {
        for (v, s, fps, cham) in [(1.2, 0.65, 30.0, true), (0.9, 0.55, 30.0, true), (1.6, 0.75, 24.0, false)] {
            let ra = di_bo(&k, &ThamSoDiBo { toc_do: v, sai_buoc: s, fps, ..Default::default() }).unwrap();
            let vuot: Vec<_> = kiem_chuyen_dong(&k, &ra.cd, &bang).into_iter().filter(|v| v.do_vuot > 0.5).collect();
            let max = vuot.iter().map(|v| v.do_vuot).fold(0.0, f64::max);
            let xuong: std::collections::BTreeSet<_> = vuot.iter().filter_map(|v| k.vrm_cua(v.xuong)).collect();
            println!("{ten:15} S={s}: {} ô vượt, max {max:.2}° ở {xuong:?}{}", vuot.len(), if cham { "" } else { " (TỒN, không chấm)" });
            if cham {
                assert!(vuot.is_empty(), "{ten} S={s}: {vuot:?}");
            }
        }
    }
}

/// Tuỳ chọn `giu_co_chan` (luật chung, tắt = y Python): bộ đã đạt giữ nguyên từng bit; sải dài thử nhấc gót sớm.
#[test]
fn giu_co_chan() {
    use xuong_dong_tac::di_bo::di_bo_giu_co_chan;
    let bang = bang_gioi_han();
    for (ten, k) in xuong_dong_tac::gia::cac_khung_gia() {
        let md = ThamSoDiBo::default();
        assert_eq!(di_bo_giu_co_chan(&k, &md).unwrap().cd.xoay, di_bo(&k, &md).unwrap().cd.xoay, "mặc định đã đạt → trùng bit");
        for tai_cho in [true, false] {
            let ts = ThamSoDiBo { toc_do: 1.6, sai_buoc: 0.75, fps: 24.0, tai_cho, goi_tru: false };
            let ra = di_bo_giu_co_chan(&k, &ts).unwrap();
            let vuot = kiem_chuyen_dong(&k, &ra.cd, &bang).iter().map(|v| (v.do_vuot, k.vrm_cua(v.xuong))).fold((0.0, None), |a, b| if b.0 > a.0 { b } else { a });
            let (tr, ch, lp) = (do_truot(&k, &ra), do_chim(&k, &ra.cd), do_lap(&k, &ra.cd));
            let (gt, gai) = xuong_dong_do::kieu::do_gia_toc(&k, &ra.cd);
            let (gt0, _) = xuong_dong_do::kieu::do_gia_toc(&k, &di_bo(&k, &ts).unwrap().cd);
            let (dx, dh) = if tai_cho { doi_xung(&k, &ra.cd) } else { (0.0, 0.0) };
            println!("{ten:15} S 0,75 tai_cho={tai_cho:5} bật giu_co_chan: phang {} → vượt max {:.2}° ở {:?}; trượt {tr:.4} mm, chìm {ch:.3}, \
                lặp {lp:.3}, gia tốc {gt:.1} (tắt {gt0:.1}; gai {gai:.2}), đối xứng {dx:.2e} mm / {dh:.2e}°", ra.cd.meta["ti_le_phang"], vuot.0, vuot.1);
            assert!(vuot.0 <= 0.5, "giữ cổ chân: còn vượt {vuot:?}");
            // T-gia-toc của bản port: ≤ 1,05 × bản tắt (= Python; bản tắt đã 97–105 m/s² ở sải 0,75).
            assert!(tr <= 1.0 && ch >= -0.5 && lp <= 1.5 && gt <= 1.05 * gt0 && dx <= 1.0 && dh <= 0.5);
        }
    }
}
