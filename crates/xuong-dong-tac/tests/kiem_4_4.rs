//! Kiểm độc lập DONG-4.4 (agent kiểm): `quay_nguoi` — hướng hông cuối = góc ± 1° (90°, 180°, −90°, thêm góc lạ), đầu dẫn trước hông 2–6 khung
//! (mốc 50 % góc), chân trụ trượt ≤ 2 mm, T-chìm; PHÁN gai (6,08 có ngón / 2,87 không ngón): lỗi chỉ số hay giật thật. Tự đo bằng FK lõi.
use xuong_dong::gia::khung_gia;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::gia_toc::{gia_toc_mang, thong_ke_gia_toc, vi_tri_khop};
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::quay_nguoi::quay_nguoi;

fn ts(goc: f64, buoc: f64, giay: f64) -> ThamSo {
    ThamSo::moi(30.0).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)
}
/// Hướng (yaw °, dương = sang trái, quay quanh +y từ +z) của xương: W·R0ᵀ·TRUOC chiếu ngang; mở theo khung (không nhảy ±180).
fn yaw_chuoi(k: &BoKhung, cd: &ChuyenDong, t: TenVrm) -> Vec<f64> {
    let i = k.vrm_xuong(t).unwrap();
    let r0 = xoay_nghi(k, i);
    let mut ra: Vec<f64> = vec![];
    for f in 0..cd.so_khung {
        let v = M3::from_mat4(the_gioi_d(k, cd, f)[i]) * r0.transpose() * TRUOC;
        let mut y = v.x.atan2(v.z).to_degrees();
        if let Some(&p) = ra.last() { y += ((p - y) / 360.0).round() * 360.0; }
        ra.push(y);
    }
    ra
}
fn khung_qua(y: &[f64], nguong: f64) -> usize {
    y.iter().position(|v| v.abs() >= nguong.abs() * 0.5 - 1e-9 && v.signum() == nguong.signum()).unwrap_or(0)
}

#[test]
fn huong_hong_cuoi_dau_dan_truot_chim() {
    let k = khung_gia(0, true, &[]);
    let (mut sai, mut dan_lo, mut dan_hi, mut truot, mut chim) = (0f64, i64::MAX, i64::MIN, 0f64, 0f64);
    for goc in [90.0, 180.0, -90.0, 45.0, -135.0] {
        for (buoc, giay) in [(3.0, 1.5), (1.0, 0.6), (6.0, 4.0), (2.0, 2.5)] {
            let ra = quay_nguoi(&k, &ts(goc, buoc, giay)).unwrap();
            let (h, d) = (yaw_chuoi(&k, &ra.cd, TenVrm::Hips), yaw_chuoi(&k, &ra.cd, TenVrm::Head));
            let cuoi = h[h.len() - 1];
            sai = sai.max((cuoi - goc).abs());
            let dan = khung_qua(&h, goc) as i64 - khung_qua(&d, goc) as i64;
            if buoc >= 2.0 || goc.abs() >= 90.0 { dan_lo = dan_lo.min(dan); dan_hi = dan_hi.max(dan); }
            truot = truot.max(do_truot(&k, &ra));
            chim = chim.min(do_chim(&k, &ra.cd));
            if (buoc, giay) == (3.0, 1.5) { println!("góc {goc:>6}: F={}, hông cuối {cuoi:.3}°, đầu dẫn {dan} khung, trượt {:.3} mm", ra.cd.so_khung, do_truot(&k, &ra)); }
        }
    }
    println!("hông cuối lệch góc lớn nhất {sai:.4}° (≤ 1°); đầu dẫn [{dan_lo}, {dan_hi}] khung (2–6); trượt chân trụ {truot:.4} mm (≤ 2); chìm {chim:.4} mm");
    assert!(sai <= 1.0 && truot <= 2.0 && chim >= -0.5);
    assert!(dan_lo >= 2 && dan_hi <= 6, "đầu dẫn [{dan_lo}, {dan_hi}] ngoài 2–6 khung");
}

/// gai = max/p95 (7.2): với khung có ngón, 30 khớp ngón gần như đứng yên kéo p95 xuống? Đo gai trên chỉ các khớp có chuyển động.
#[test]
fn gai_loi_chi_so_hay_giat_that() {
    for (ten, k) in [("có ngón (53 xương)", khung_gia(0, true, &[])), ("không ngón (23)", khung_gia(0, false, &[]))] {
        let ra = quay_nguoi(&k, &ThamSo::moi(30.0)).unwrap();
        let p = vi_tri_khop(&k, &ra.cd);
        let nb = k.so_xuong();
        let g = gia_toc_mang(&p, nb, 30.0, ra.cd.lap, V3::ZERO);
        let tk = thong_ke_gia_toc(&g);
        // tập khớp có chuyển động thật (gia tốc > 1e-6 ở ≥ 1 khung)
        let n_f = g.a.len() / nb;
        let dong: Vec<usize> = (0..nb).filter(|&b| (0..n_f).any(|f| g.a[f * nb + b] > 1e-6)).collect();
        let mut v: Vec<f64> = (0..n_f).flat_map(|f| dong.iter().map(move |&b| (f, b))).map(|(f, b)| g.a[f * nb + b]).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        let p95d = v[((0.95 * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
        let gai_dong = tk.max / p95d.max(1e-3);
        let (khop, khung) = (tk.khop, tk.khung);
        // Nhìn thời gian: đỉnh có là một khung nhảy (giật thật) — so max với gia tốc ở 2 khung kề.
        let ke = |f: isize| if (0..n_f as isize).contains(&f) { g.a[f as usize * nb + khop] } else { 0.0 };
        let (tr, sau) = (ke(khung as isize - g.khung_dau as isize - 1), ke(khung as isize - g.khung_dau as isize + 1));
        println!("{ten}: {} khớp, {} khớp chuyển động; gia tốc max {:.2} m/s² (khớp {} khung {khung}; kề {tr:.1}/{sau:.1}), p95 tất cả {:.3}, gai {:.2}; p95 chỉ khớp động {p95d:.3} → gai {gai_dong:.2}", nb, dong.len(), tk.max, k.xuong[khop].ten, tk.p95, tk.gai);
        assert!(tk.max > 0.1);
    }
}

#[test]
fn tham_so_va_ca_xau() {
    let k = khung_gia(2, true, &[]);
    assert!(quay_nguoi(&k, &ThamSo::moi(30.0)).is_ok());
    for (n, v) in [("goc", 181.0), ("goc", -181.0), ("so_buoc", 0.0), ("so_buoc", 7.0), ("giay", 0.5), ("giay", 5.0), ("goc", f64::NAN)] {
        assert!(quay_nguoi(&k, &ThamSo::moi(30.0).dat(n, v)).is_err(), "{n} = {v}");
    }
    assert!(matches!(quay_nguoi(&khung_gia(0, false, &[TenVrm::LeftFoot]), &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
    assert!(quay_nguoi(&khung_gia(1, false, &[TenVrm::LeftToes, TenVrm::RightToes, TenVrm::UpperChest]), &ThamSo::moi(30.0)).is_ok());
    // quay 0° → hông cuối 0.
    let r = quay_nguoi(&k, &ThamSo::moi(30.0).dat("goc", 0.0)).unwrap();
    assert!(yaw_chuoi(&k, &r.cd, TenVrm::Hips).last().unwrap().abs() < 1.0);
}

/// Vòng 2 (đợt 5): `giay` quá ngắn so với góc → đoạn quay tự kéo dài (gia tốc đỉnh hông ≤ 2400°/s²). Kiểm: tiêu chuẩn 4.4 còn giữ ở
/// MỌI tổ hợp (kể cả giay 0,6 × 180°), gia tốc góc hông/đầu đo độc lập, và hành vi "clip dài hơn giay" (có ghi meta không?).
#[test]
fn giay_ngan_keo_dai_va_tieu_chuan_con_giu() {
    let k = khung_gia(0, true, &[]);
    let fps = 30.0;
    let gia_toc = |y: &[f64]| y.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs() * fps * fps).fold(0.0, f64::max);
    let (mut sai, mut truot, mut chim, mut a_h, mut a_d) = (0f64, 0f64, 0f64, 0f64, 0f64);
    let (mut dan_lo, mut dan_hi) = (i64::MAX, i64::MIN);
    let mut dai_hon = vec![];
    for goc in [180.0, -180.0, 135.0, 90.0, -90.0, 45.0, 10.0] {
        for giay in [0.6, 0.8, 1.0, 1.5, 4.0] {
            for buoc in [1.0, 3.0, 6.0] {
                let ra = quay_nguoi(&k, &ts(goc, buoc, giay)).unwrap();
                let (h, d) = (yaw_chuoi(&k, &ra.cd, TenVrm::Hips), yaw_chuoi(&k, &ra.cd, TenVrm::Head));
                sai = sai.max((h[h.len() - 1] - goc).abs());
                truot = truot.max(do_truot(&k, &ra));
                chim = chim.min(do_chim(&k, &ra.cd));
                let (ah, ad) = (gia_toc(&h), gia_toc(&d));
                a_h = a_h.max(ah);
                a_d = a_d.max(ad);
                if buoc >= 2.0 || goc.abs() >= 90.0 {
                    let dan = khung_qua(&h, goc) as i64 - khung_qua(&d, goc) as i64;
                    dan_lo = dan_lo.min(dan);
                    dan_hi = dan_hi.max(dan);
                }
                let thuc = ra.cd.so_khung as f64 / fps;
                if thuc > giay + 1.0 / fps { dai_hon.push((goc, giay, buoc, (thuc * 100.0).round() / 100.0)); }
                assert!(ah <= 2400.0 * 1.02, "gia tốc hông {ah:.0}°/s² > 2400 (góc {goc}, giay {giay}, bước {buoc})");
            }
        }
    }
    println!("hông cuối lệch lớn nhất {sai:.4}°; trượt {truot:.4} mm; chìm {chim:.4}; đầu dẫn [{dan_lo},{dan_hi}] khung; gia tốc hông max {a_h:.0}, đầu max {a_d:.0} °/s²");
    println!("clip DÀI HƠN giay ({} / 105 tổ hợp): {:?}", dai_hon.len(), &dai_hon[..dai_hon.len().min(12)]);
    assert!(sai <= 1.0 && truot <= 2.0 && chim >= -0.5 && dan_lo >= 2 && dan_hi <= 6, "tiêu chuẩn 4.4: {sai} {truot} {chim} [{dan_lo},{dan_hi}]");
    let ra = quay_nguoi(&k, &ts(180.0, 3.0, 0.6)).unwrap();
    let khoa: Vec<&String> = ra.cd.meta.keys().collect();
    let co_giay = ra.cd.meta.keys().any(|s| s.contains("giay") || s.contains("keo_dai") || s.contains("thoi_luong"));
    println!("giay xin 0,6 s, 180°: clip thực {:.3} s ({} khung); meta khoá = {khoa:?}; có ghi thời lượng/kéo dài vào meta? {co_giay}; mốc = {:?}", ra.cd.so_khung as f64 / fps, ra.cd.so_khung, ra.moc);
}

/// Đầu dẫn ở fps khác (60, 120) và quay 0°/1 khung rìa: không panic, hướng cuối đúng.
#[test]
fn fps_khac_va_bien() {
    let k = khung_gia(1, true, &[]);
    for fps in [24.0, 60.0, 120.0] {
        for (goc, giay) in [(180.0, 0.6), (90.0, 1.5), (-90.0, 4.0)] {
            let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", 3.0).dat("giay", giay)).unwrap();
            let h = yaw_chuoi(&k, &ra.cd, TenVrm::Hips);
            let e = (h[h.len() - 1] - goc).abs();
            println!("fps {fps} góc {goc} giay {giay}: {} khung ({:.2} s), hông cuối lệch {e:.4}°, trượt {:.3} mm", ra.cd.so_khung, ra.cd.so_khung as f64 / fps, do_truot(&k, &ra));
            assert!(e <= 1.0 && do_truot(&k, &ra) <= 2.0 && do_chim(&k, &ra.cd) >= -0.5);
        }
    }
}
