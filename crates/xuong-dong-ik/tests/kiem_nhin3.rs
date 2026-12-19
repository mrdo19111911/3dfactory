//! Kiểm độc lập DONG-2.5 vòng 3 (đợt 6): tác dụng phụ của giãn thời gian trong nhin.rs — đích chậm không trễ,
//! clip vượt ngưỡng trễ bao nhiêu / cuối clip lệch bao nhiêu, thời gian chạy 300 khung, ca pitch -65° (thị sai?).
use std::time::Instant;
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_ik::kieu::*;
use xuong_dong_ik::nhin::{gia_toc_goc_xoay, nhin_theo, PHAN_NHIN_MAC_DINH};

fn mat(k: &BoKhung, cd: &ChuyenDong, f: usize) -> (V3, V3) {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    let w = the_gioi_d(k, cd, f)[i];
    (w.w_axis.truncate(), (M3::from_mat4(w) * xoay_nghi(k, i).transpose() * TRUOC).normalize())
}
fn goc_do(a: V3, b: V3) -> f64 {
    a.cross(b).length().atan2(a.dot(b)).to_degrees()
}
fn dich_tu(tam: V3, yaw: f64, pitch: f64, r: f64) -> V3 {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    tam + r * V3::new(p.cos() * y.sin(), p.sin(), p.cos() * y.cos())
}
fn tam_dau(k: &BoKhung) -> V3 {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    the_gioi_d(k, &ChuyenDong::nghi(k, 1, 30.0, "n"), 0)[i].w_axis.truncate()
}
fn lech_khung(k: &BoKhung, cd: &ChuyenDong, f: usize, d: V3) -> f64 {
    let (tam, m) = mat(k, cd, f);
    goc_do(m, (d - tam).normalize())
}
fn gia_toc_dau(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    let i = k.vrm_xuong(TenVrm::Head).unwrap();
    let q: Vec<Q> = (0..cd.so_khung).map(|f| Q::from_mat3(&M3::from_mat4(the_gioi_d(k, cd, f)[i])).normalize()).collect();
    gia_toc_goc_xoay(&q, cd.fps as f64)
}
fn chay(k: &BoKhung, d: &[V3], fps: f64) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, d.len(), fps as f32, "n");
    nhin_theo(k, &mut cd, d, &PHAN_NHIN_MAC_DINH).unwrap();
    cd
}

/// Đích chuyển động vừa phải (gia tốc đích dưới ngưỡng) → không giãn thời gian: mặt bám đích trong 1° mọi khung.
#[test]
fn dich_cham_khong_tre() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    for (hz, bd) in [(0.2, 60.0), (0.3, 50.0), (0.5, 40.0), (0.5, 60.0)] {
        let d: Vec<V3> = (0..150).map(|f| dich_tu(t0, bd * (std::f64::consts::TAU * hz * f as f64 / 30.0).sin(), 15.0 * (std::f64::consts::TAU * hz * 0.7 * f as f64 / 30.0).cos(), 2.0)).collect();
        // gia tốc đích (°/s²) xấp xỉ bd·(2πhz)²
        let a_dich = bd * (std::f64::consts::TAU * hz).powi(2);
        let cd = chay(&k, &d, 30.0);
        let max_l = (0..150).map(|f| lech_khung(&k, &cd, f, d[f])).fold(0.0, f64::max);
        println!("sóng {hz} Hz biên {bd}°: gia tốc đích ~{a_dich:.0}°/s², lệch mặt lớn nhất {max_l:.3}°, gia tốc đầu {:.0}", gia_toc_dau(&k, &cd));
        assert!(max_l <= 1.0, "đích dưới ngưỡng bị trễ: {max_l}° (hz {hz} biên {bd})");
    }
}

/// Clip vượt ngưỡng: nhảy 90° / 180° ở khung 10 (clip 60 khung): đo trễ (số khung tới khi lệch ≤ 1°), lệch cuối clip.
#[test]
fn clip_vuot_nguong_tre_bao_nhieu() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    for (yaw, pitch, n) in [(50.0, 0.0, 60usize), (80.0, 0.0, 60), (80.0, 0.0, 30), (80.0, 40.0, 60), (-80.0, 0.0, 120)] {
        let d: Vec<V3> = (0..n).map(|f| if f < 10 { dich_tu(t0, 0.0, 0.0, 2.0) } else { dich_tu(t0, yaw, pitch, 2.0) }).collect();
        let cd = chay(&k, &d, 30.0);
        let l: Vec<f64> = (0..n).map(|f| lech_khung(&k, &cd, f, d[f])).collect();
        let het = (10..n).find(|&f| l[f..].iter().all(|&x| x <= 1.0));
        println!("nhảy yaw {yaw} pitch {pitch} n={n}: lệch cuối clip {:.3}°, vào đích (≤1°) sau {:?} khung kể từ lúc nhảy, gia tốc đầu {:.0}°/s², vượt {}",
            l[n - 1], het.map(|h| h - 10), gia_toc_dau(&k, &cd), kiem_chuyen_dong(&k, &cd, &bang_gioi_han()).into_iter().filter(|v| v.do_vuot > 1e-4).count());
    }
    // Trễ pha của đích có chuyển động trơn nhưng nhanh (vượt ngưỡng): sóng 1,5 Hz biên 75°.
    let d: Vec<V3> = (0..120).map(|f| dich_tu(t0, 75.0 * (std::f64::consts::TAU * 1.5 * f as f64 / 30.0).sin(), 0.0, 2.0)).collect();
    let cd = chay(&k, &d, 30.0);
    let max_l = (0..120).map(|f| lech_khung(&k, &cd, f, d[f])).fold(0.0, f64::max);
    println!("sóng 1,5 Hz biên 75°: lệch mặt lớn nhất {max_l:.1}°, lệch cuối {:.1}°, gia tốc đầu {:.0}", lech_khung(&k, &cd, 119, d[119]), gia_toc_dau(&k, &cd));
}

/// Thời gian chạy clip 300 khung (nhảy + sóng) — ghi số (release ~ ms, debug lớn hơn).
#[test]
fn thoi_gian_300_khung() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    let d_nhay: Vec<V3> = (0..300).map(|f| dich_tu(t0, if (f / 40) % 2 == 0 { 70.0 } else { -70.0 }, 20.0, 2.0)).collect();
    let d_chay: Vec<V3> = (0..300).map(|f| dich_tu(t0, 40.0 * (f as f64 * 0.1).sin(), 10.0, 2.0)).collect();
    for (ten, d) in [("nhảy luân phiên mỗi 40 khung", d_nhay), ("sóng vừa phải", d_chay)] {
        let t = Instant::now();
        let cd = chay(&k, &d, 30.0);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        println!("300 khung {ten}: {ms:.1} ms, gia tốc đầu {:.0}°/s²", gia_toc_dau(&k, &cd));
    }
}

/// Ca pitch −65° lệch 1,136°: tác giả nói do thị sai. Đo: cùng hướng đích ở khoảng cách 0,5 / 2 / 10 / 100 m / vô cực,
/// và so với hướng cúi tối đa mà bộ giải đạt được (đích −90°).
#[test]
fn pitch_tru_65_thi_sai() {
    let k = khung_gia(0, true, &[]);
    let t0 = tam_dau(&k);
    for pitch in [-65.0, -60.0, 65.0, 60.0] {
        let mut s = vec![];
        for r in [0.5, 2.0, 10.0, 100.0, 10000.0] {
            let d = dich_tu(t0, 0.0, pitch, r);
            let cd = chay(&k, &[d], 30.0);
            s.push(format!("r={r}: {:.3}°", lech_khung(&k, &cd, 0, d)));
        }
        println!("pitch {pitch}: lệch theo khoảng cách: {s:?}");
    }
    // Mặt cúi tối đa (đích −90 → bão hoà giới hạn), đo độ ngẩng thật của hướng mặt.
    for sign in [-1.0, 1.0] {
        let d = dich_tu(t0, 0.0, sign * 89.0, 10000.0);
        let cd = chay(&k, &[d], 30.0);
        let (_, m) = mat(&k, &cd, 0);
        println!("đích {}89° (vô cực): mặt ngẩng {:.3}°", if sign < 0.0 { "-" } else { "+" }, m.y.asin().to_degrees());
    }
    // Đích vô cực −65: nếu là thị sai thì lệch phải ≈ 0.
    let d = dich_tu(t0, 0.0, -65.0, 10000.0);
    let cd = chay(&k, &[d], 30.0);
    let l = lech_khung(&k, &cd, 0, d);
    assert!(l <= 1.0, "pitch −65° ở vô cực vẫn lệch {l}°: không phải thị sai");
}
