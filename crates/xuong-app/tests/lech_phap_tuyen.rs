//! Chế độ xem Lệch pháp tuyến: phần tính (`lech_phap_tuyen.rs`) và phần đưa lên cảnh (`lech_phap_tuyen_canh.rs`).
//! Không cần GPU. Bài đo thời gian trên Antonia là `--ignored`.
mod gd_7_chung;

use gd_7_chung::Khung;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::lech_phap_tuyen::{bac, goc_do, BangKe, Tinh, SO_BAC};
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::kieu::{VatLieu, Vec3};

fn e_cua(vi_tri: &[Vec3], tam: &[[u32; 3]]) -> Vec<f32> {
    let mut t = Tinh::default();
    t.chay(vi_tri, tam, &BangKe::dung(vi_tri, tam));
    t.e
}

/// Lưới n×n ô, mỗi ô 2 tam giác, độ cao z = f(x, y), đỉnh dùng chung.
fn luoi(n: u32, f: impl Fn(f32, f32) -> f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let vt = (0..=n).flat_map(|j| (0..=n).map(move |i| (i as f32 / n as f32, j as f32 / n as f32))).map(|(x, y)| Vec3::new(x, y, f(x, y))).collect();
    let id = |i, j| j * (n + 1) + i;
    let tam = (0..n).flat_map(|j| (0..n).flat_map(move |i| [[id(i, j), id(i + 1, j), id(i, j + 1)], [id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]])).collect();
    (vt, tam)
}

#[test]
fn mat_phang_cho_e_bang_0() {
    let (vt, tam) = luoi(8, |_, _| 0.0);
    let e = e_cua(&vt, &tam);
    assert_eq!(e.len(), tam.len());
    assert!(e.iter().all(|&e| e.abs() < 1e-6), "{e:?}");
}

/// Hai tam giác chung cạnh trục x, gập góc t: e = 2 − 2cos t ở CẢ hai tam giác.
fn gap(t: f32) -> Vec<f32> {
    let vt = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(0.0, -t.cos(), -t.sin())];
    e_cua(&vt, &[[0, 1, 2], [1, 0, 3]])
}

#[test]
fn hai_tam_giac_gap_goc_theta() {
    for deg in [5.0f32, 30.0, 60.0, 90.0, 135.0] {
        let t = deg.to_radians();
        let mong = 2.0 - 2.0 * t.cos();
        for e in gap(t) {
            assert!((e - mong).abs() < 1e-5, "{deg}°: e = {e}, mong {mong}");
        }
        assert!((goc_do(mong) - deg).abs() < 0.05);
    }
}

#[test]
fn tam_giac_lat_chieu_cho_e_gan_4() {
    let e = gap(std::f32::consts::PI);
    assert!(e.iter().all(|&e| (e - 4.0).abs() < 1e-5), "{e:?}");
}

#[test]
fn suy_bien_va_khong_co_lang_gieng_la_nan() {
    // tam giác 0 thẳng hàng; tam giác 2 đứng riêng
    let vt = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0, Vec3::Y, Vec3::new(5.0, 0.0, 0.0), Vec3::new(6.0, 0.0, 0.0), Vec3::new(5.0, 1.0, 0.0)];
    let e = e_cua(&vt, &[[0, 1, 2], [0, 1, 3], [4, 5, 6]]);
    assert!(e[0].is_nan() && e[2].is_nan(), "{e:?}");
    assert!(e[1].is_nan(), "láng giềng duy nhất suy biến → không xác định: {e:?}");
}

#[test]
fn luoi_tach_dinh_o_duong_may_bang_luoi_lien() {
    let (vt, tam) = luoi(6, |x, y| 0.2 * (3.0 * x).sin() + 0.1 * y * y);
    let lien = e_cua(&vt, &tam);
    assert!(lien.iter().any(|&e| e > 1e-4), "lưới thử phải cong");
    // mỗi tam giác một bộ đỉnh riêng (tách hết như đường may ở mọi cạnh)
    let vt2: Vec<Vec3> = tam.iter().flat_map(|m| m.map(|i| vt[i as usize])).collect();
    let tam2: Vec<[u32; 3]> = (0..tam.len() as u32).map(|t| [3 * t, 3 * t + 1, 3 * t + 2]).collect();
    let tach = e_cua(&vt2, &tam2);
    for (a, b) in lien.iter().zip(&tach) {
        assert!((a - b).abs() < 1e-6 || (a.is_nan() && b.is_nan()), "{a} ≠ {b}");
    }
}

#[test]
fn thang_mau_log_co_chan_va_bac_cuoi() {
    assert_eq!(bac(0.0), 0);
    assert_eq!(bac(1e-3), 0);
    assert_eq!(bac(1.0), SO_BAC - 1);
    assert_eq!(bac(4.0), SO_BAC - 1);
    assert_eq!(bac(f32::NAN), SO_BAC);
    assert!(bac(0.03) > bac(0.003) && bac(0.003) > bac(0.0003));
}

#[test]
fn bat_tat_tren_canh_tra_lai_y_nhu_cu() {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let thuong: Vec<_> = u.canh.canh().vat.to_vec();
    assert!(!thuong.is_empty());
    u.xu_ly(&[Lenh::Xem(LenhXem::LechPhapTuyen(true))]);
    k.chay(&mut u);
    assert!(u.xem.goc_nhin.lech_phap_tuyen.is_some(), "dải góc nhìn thấy chế độ đang bật");
    let bat = u.canh.canh().vat.to_vec();
    assert!(!bat.is_empty() && bat != thuong);
    assert!(bat.iter().all(|v| matches!(v.vat_lieu, VatLieu::Don(_))), "chỉ vật liệu Don");
    u.xu_ly(&[Lenh::Xem(LenhXem::LechPhapTuyen(false))]);
    k.chay(&mut u);
    assert!(u.xem.goc_nhin.lech_phap_tuyen.is_none());
    assert_eq!(u.canh.canh().vat.to_vec(), thuong, "tắt → y như cũ");
    assert!(u.canh.lpt.vat.is_empty());
}

/// Đo thời gian trên lưới Antonia thật (thân + áo + tóc mặc mặc định). Bỏ qua nếu thiếu tệp.
#[test]
#[ignore]
fn do_thoi_gian_tren_antonia() {
    use std::time::{Duration, Instant};
    use xuong_app::ghep::goc_du_an;
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc_du_an());
    if !tep.exists() {
        eprintln!("thiếu {}: bỏ qua", tep.display());
        return;
    }
    let n = xuong_app::ghep::nguon_tu_tep(&tep).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    let luoi: Vec<_> = u.kho.values().flat_map(|k| k.luoi.iter()).filter(|l| !l.tam.is_empty()).collect();
    let tam: usize = luoi.iter().map(|l| l.tam.len()).sum();
    let (mut ke, mut t) = (Vec::new(), Tinh::default());
    let t0 = Instant::now();
    for l in &luoi {
        ke.push(BangKe::dung(&l.vi_tri, &l.tam));
    }
    let dung = t0.elapsed().as_secs_f64() * 1e3;
    let mut ms = Vec::new();
    let mut cao = 0.0f32;
    for _ in 0..20 {
        let t0 = Instant::now();
        for (l, k) in luoi.iter().zip(&ke) {
            t.chay(&l.vi_tri, &l.tam, k);
            let b: usize = t.e.iter().map(|&e| bac(e)).fold(0, |a, b| a ^ b);
            cao += b as f32;
        }
        ms.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    for (i, (l, k)) in luoi.iter().zip(&ke).enumerate() {
        t.chay(&l.vi_tri, &l.tam, k);
        let mut e: Vec<f32> = t.e.iter().copied().filter(|e| e.is_finite()).collect();
        e.sort_by(|a, b| a.total_cmp(b));
        let n = e.len().max(1);
        eprintln!("LPT lưới {i}: {} tam giác, trung bình e {:.3}, p50 {:.3}, p95 {:.3}, e>1: {:.1} %", l.tam.len(), e.iter().sum::<f32>() / n as f32, e[n / 2], e[n * 95 / 100], 100.0 * e.iter().filter(|&&e| e > 1.0).count() as f32 / n as f32);
    }
    ms.sort_by(|a, b| a.total_cmp(b));
    eprintln!("LPT: {} lưới, {tam} tam giác; dựng bảng kề {dung:.1} ms; tính+bậc trung vị {:.2} ms, max {:.2} ms ({cao})", luoi.len(), ms[10], ms[19]);
    assert!(ms[10] < 5.0, "tính lại cả người phải ≤ 5 ms, được {:.2}", ms[10]);
}
