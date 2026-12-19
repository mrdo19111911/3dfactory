//! DA-1.9: LBS + pháp tuyến đa luồng trùng bản một luồng TỪNG BIT (1/2/3/8 luồng), và đo tốc độ
//! (`do_song_song`, `#[ignore]`, chấm p90): `cargo test -p xuong-da --release --test song_song -- --ignored
//! --exact do_song_song --nocapture`.

mod chung_lbs;

use std::time::Instant;
use xuong_da::kieu::*;
use xuong_da::phap::{luoi_cuc_bo, phap_mat_khoi, phap_tu_mat_khoi};
use xuong_da::song_song::{chia_chay, lbs_chia, phap_chia, phap_song_song, so_luong_hieu_luc, DINH_MOI_LUONG};

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect()
}

/// Một luồng (chuẩn) rồi chia 1/2/3/8 khối (ép chia, bỏ ngưỡng): đỉnh và pháp tuyến phải trùng bit.
fn kiem_trung_bit(ten: &str, da: &Da, ma: &[Mat4], dinh: &[Vec3], tam: &[[u32; 3]]) {
    let n = dinh.len();
    let ke = ke_tam(n, tam);
    let (mut d1, mut p1) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    lbs_csr(da, ma, dinh, &mut d1);
    phap_tuyen_gather(&d1, tam, &ke, &mut p1);
    let mut mat = Vec::new();
    for k in [1, 2, 3, 8] {
        let (mut d, mut p) = (vec![Vec3::splat(f32::NAN); n], vec![Vec3::splat(f32::NAN); n]);
        lbs_chia(da, ma, dinh, &mut d, k);
        phap_chia(&d, tam, &ke, &mut mat, &mut p, k);
        assert!(bit(&d) == bit(&d1), "{ten}: đỉnh {k} luồng khác bit bản 1 luồng");
        assert!(bit(&p) == bit(&p1), "{ten}: pháp tuyến {k} luồng khác bit bản 1 luồng");
        let mut d2 = vec![Vec3::ZERO; n];
        lbs_song_song(da, ma, dinh, &mut d2, k);
        assert!(bit(&d2) == bit(&d1), "{ten}: lbs_song_song {k} khác bit");
    }
}

#[test]
fn trung_bit_luoi_gia() {
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(120, 30);
    kiem_trung_bit("lưới giả 14 400 đỉnh", &da, &ma, &dinh, &tam);
    // khối lẻ, ít đỉnh hơn số luồng
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(2, 3);
    kiem_trung_bit("lưới 4 đỉnh", &da, &ma, &dinh, &tam);
}

/// Tam giác nối đỉnh ngẫu nhiên (không cục bộ → `phap_khoi_lat` rơi về tính thẳng) và lưới trộn (3/4 đầu cục
/// bộ → tính theo lát, 1/4 cuối nối ngẫu nhiên trong 1/4 đỉnh cuối → tính thẳng): vẫn trùng một luồng từng bit.
#[test]
fn trung_bit_tam_giac_ngau_nhien() {
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(150, 20);
    let n = dinh.len() as u32;
    let mut g = chung_lbs::Ngau(7);
    let ngau: Vec<[u32; 3]> = (0..tam.len()).map(|_| [0; 3].map(|_| g.n(n as usize) as u32)).collect();
    kiem_trung_bit("tam giác ngẫu nhiên", &da, &ma, &dinh, &ngau);
    let (m, q) = (tam.len() * 3 / 4, n - n / 4);
    let tron: Vec<[u32; 3]> = tam.iter().zip(&ngau).enumerate().map(|(i, (a, b))| if i < m { *a } else { b.map(|v| q + v % (n - q)) }).collect();
    kiem_trung_bit("lưới trộn", &da, &ma, &dinh, &tron);
    // Đường công khai đa luồng (≥ 2 × DINH_MOI_LUONG đỉnh): lưới cục bộ → theo lát, ngẫu nhiên → hai lượt.
    let (dinh, tam, _, _) = chung_lbs::luoi_gia(300, 4);
    let ngau: Vec<[u32; 3]> = (0..tam.len()).map(|_| [0; 3].map(|_| g.n(dinh.len()) as u32)).collect();
    for (ten, t, cuc_bo) in [("cục bộ", &tam, true), ("ngẫu nhiên", &ngau, false)] {
        let ke = ke_tam(dinh.len(), t);
        assert_eq!(luoi_cuc_bo(&ke), cuc_bo, "{ten}: nhận sai độ cục bộ");
        let mut p1 = vec![Vec3::ZERO; dinh.len()];
        phap_tuyen_gather(&dinh, t, &ke, &mut p1);
        for k in [1, 2, 8] {
            let (mut p, mut mat) = (vec![Vec3::NAN; dinh.len()], Vec::new());
            phap_song_song(&dinh, t, &ke, &mut mat, &mut p, k);
            assert!(bit(&p) == bit(&p1), "{ten}: phap_song_song {k} luồng khác bit");
        }
    }
}

#[test]
fn trung_bit_antonia() {
    let Some(a) = chung_lbs::nap_antonia() else { return };
    for (tt, ma) in a.tu_the.iter().zip(&a.ma_tran_da) {
        kiem_trung_bit(tt, &a.da, ma, &a.dinh, &a.tam);
    }
}

#[test]
fn nguong_roi_ve_mot_luong() {
    assert_eq!(so_luong_hieu_luc(36_030, 8), 1);
    assert_eq!(so_luong_hieu_luc(0, 8), 1);
    assert_eq!(so_luong_hieu_luc(500_000, 8), 8);
    assert_eq!(so_luong_hieu_luc(3 * DINH_MOI_LUONG, 8), 3);
    assert_eq!(so_luong_hieu_luc(500_000, 0), 1);
}

/// Panic trong một khối được ném lại cho người gọi (sau khi mọi khối xong); bể luồng vẫn dùng được tiếp,
/// mỗi phần tử được đúng một khối ghi, kể cả gọi lồng (bể bận → luồng tạm).
#[test]
fn panic_nem_lai_va_be_van_chay() {
    let r = std::panic::catch_unwind(|| {
        let mut v = vec![0u32; 1000];
        chia_chay(&mut v, 8, |dau, _| assert!(dau == 0, "thử panic khối {dau}"));
    });
    assert!(r.is_err(), "panic trong khối phải tới người gọi");
    for _ in 0..50 {
        let mut v = vec![usize::MAX; 1000];
        chia_chay(&mut v, 7, |dau, k| {
            let mut trong = vec![0usize; k.len()];
            chia_chay(&mut trong, 3, |d2, k2| k2.iter_mut().enumerate().for_each(|(o, x)| *x = dau + d2 + o));
            k.copy_from_slice(&trong);
        });
        assert!(v.iter().enumerate().all(|(i, &x)| i == x), "mỗi phần tử đúng một lần");
    }
}

/// Chi phí cố định một lần `chia_chay` 8 khối gần rỗng: bể luồng thường trú so với tạo luồng mỗi lần
/// (`std::thread::scope`, cách cũ). Chỉ in (`#[ignore]`).
#[test]
#[ignore = "chỉ in chi phí chia_chay, chạy tay bằng --ignored --nocapture"]
fn do_chi_phi_chia() {
    let mut v = vec![0u32; 8];
    let mut do_us = |f: &mut dyn FnMut(&mut [u32])| {
        (0..50).for_each(|_| f(&mut v));
        let t: Vec<f64> = (0..500).map(|_| { let a = Instant::now(); f(&mut v); a.elapsed().as_secs_f64() * 1e6 }).collect();
        (phan_vi(&t, 0.5), phan_vi(&t, 0.9))
    };
    let be = do_us(&mut |v| chia_chay(v, 8, |d, k| k[0] = d as u32));
    let tao = do_us(&mut |v| std::thread::scope(|s| v.chunks_mut(1).enumerate().for_each(|(d, k)| { s.spawn(move || k[0] = d as u32); })));
    println!("DO chia_chay_8_khoi_be_us_p50={:.1} p90={:.1}", be.0, be.1);
    println!("DO chia_chay_8_khoi_tao_luong_us_p50={:.1} p90={:.1}", tao.0, tao.1);
}

/// So pháp tuyến 500k/8 luồng: bản hai lượt cũ (mặt cả lưới → đỉnh, 8 khối) và bản theo lát mới, đo XEN KẼ
/// từng khung (cùng điều kiện tải máy). Chỉ in (`#[ignore]`).
#[test]
#[ignore = "chỉ in so pháp tuyến cũ/mới 500k đỉnh, chạy tay bằng --ignored --nocapture"]
fn do_phap_cu_moi() {
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(708, 54);
    let mut d = vec![Vec3::ZERO; dinh.len()];
    lbs_song_song(&da, &ma, &dinh, &mut d, 8);
    let ke = ke_tam(d.len(), &tam);
    let (mut p, mut mat, mut t) = (vec![Vec3::ZERO; d.len()], Vec::new(), [Vec::new(), Vec::new()]);
    for lan in 0..205 {
        let a = Instant::now();
        mat.resize(tam.len(), Vec3::ZERO);
        chia_chay(&mut mat, 8, |dau, k| phap_mat_khoi(&d, &tam, dau, k));
        chia_chay(&mut p, 8, |dau, k| phap_tu_mat_khoi(&mat, &ke, dau, k));
        let b = Instant::now();
        phap_song_song(&d, &tam, &ke, &mut mat, &mut p, 8);
        let c = Instant::now();
        if lan >= 5 {
            t[0].push((b - a).as_secs_f64() * 1e3);
            t[1].push((c - b).as_secs_f64() * 1e3);
        }
    }
    for (ten, v) in ["hai lượt cũ", "theo lát mới"].iter().zip(&t) {
        println!("DO phap_500k_8_luong {ten}: p50 {:.3} ms, p90 {:.3} ms", phan_vi(v, 0.5), phan_vi(v, 0.9));
    }
    // Một luồng, Antonia 36k: hai lượt (mặt cả lưới → đỉnh) và theo lát, xen kẽ.
    let a = chung_lbs::nap_antonia().expect("thiếu lbs_antonia");
    let ke = ke_tam(a.dinh.len(), &a.tam);
    println!("DO antonia_luoi_cuc_bo={}", luoi_cuc_bo(&ke));
    let mut p = vec![Vec3::ZERO; a.dinh.len()];
    let mut t = [Vec::new(), Vec::new()];
    for lan in 0..2010 {
        let x = Instant::now();
        mat.resize(a.tam.len(), Vec3::ZERO);
        phap_mat_khoi(&a.dinh, &a.tam, 0, &mut mat);
        phap_tu_mat_khoi(&mat, &ke, 0, &mut p);
        let y = Instant::now();
        phap_song_song(&a.dinh, &a.tam, &ke, &mut mat, &mut p, 1);
        let z = Instant::now();
        if lan >= 10 {
            t[0].push((y - x).as_secs_f64() * 1e3);
            t[1].push((z - y).as_secs_f64() * 1e3);
        }
    }
    for (ten, v) in ["hai lượt", "đường công khai"].iter().zip(&t) {
        println!("DO phap_antonia_1_luong {ten}: p50 {:.4} ms", phan_vi(v, 0.5));
    }
}

/// Phân vị `q` (0..1, lấy phần tử gần nhất) của dãy số đo.
fn phan_vi(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s[((s.len() - 1) as f64 * q).round() as usize]
}

/// Đo `so` khung (sau 5 khung làm nóng) với `so_luong` luồng qua đường công khai (có ngưỡng): mỗi khung =
/// LBS rồi pháp tuyến, bấm giờ riêng từng phần. Trả (ms LBS, ms pháp tuyến, ms cả khung) từng khung.
fn do_khung(da: &Da, ma: &[Mat4], dinh: &[Vec3], tam: &[[u32; 3]], so_luong: usize, so: usize) -> [Vec<f64>; 3] {
    let n = dinh.len();
    let ke = ke_tam(n, tam);
    let (mut d, mut p, mut mat) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n], Vec::new());
    let mut ra: [Vec<f64>; 3] = Default::default();
    for lan in 0..so + 5 {
        let t0 = Instant::now();
        lbs_song_song(da, ma, dinh, &mut d, so_luong);
        let t1 = Instant::now();
        phap_song_song(&d, tam, &ke, &mut mat, &mut p, so_luong);
        let t2 = Instant::now();
        if lan >= 5 {
            let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1e3;
            ra[0].push(ms(t0, t1));
            ra[1].push(ms(t1, t2));
            ra[2].push(ms(t0, t2));
        }
    }
    ra
}

/// DA-1.9 (02_da.md): 500k đỉnh/8 luồng ≤ 4 ms (LBS + pháp tuyến, chấm bằng p90 của 100 khung); 36k đỉnh
/// không chậm hơn 1 luồng. Thiếu dữ liệu Antonia → TRƯỢT (test chạy có chủ đích, không được đạt giả).
#[test]
#[ignore = "đo tốc độ 500k đỉnh/8 luồng (p90), chạy tay: --release -- --ignored --exact"]
fn do_song_song() {
    let (dinh, tam, da, ma) = chung_lbs::luoi_gia(708, 54);
    println!("lưới giả {} đỉnh, {} tam giác, 1–4 xương/đỉnh", dinh.len(), tam.len());
    let mut p90_8 = f64::NAN;
    for k in [1, 2, 4, 8] {
        let [l, p, t] = do_khung(&da, &ma, &dinh, &tam, k, 100);
        let (l50, p50, t50, t90) = (phan_vi(&l, 0.5), phan_vi(&p, 0.5), phan_vi(&t, 0.5), phan_vi(&t, 0.9));
        println!("  500k {k} luồng (p50): LBS {l50:.3} ms + pháp {p50:.3} ms; khung p50 {t50:.3} ms, p90 {t90:.3} ms");
        if k == 8 {
            println!("DO da_song_song_p50_ms={t50:.3}");
            println!("DO da_song_song_p90_ms={t90:.3}");
            p90_8 = t90;
        }
    }
    let a = chung_lbs::nap_antonia().expect("thiếu dữ liệu vàng lbs_antonia (xuong_vang da/lbs_antonia) — không đo được vế 36k");
    let ma = &a.ma_tran_da[0];
    let mot = phan_vi(&do_khung(&a.da, ma, &a.dinh, &a.tam, 1, 2000)[2], 0.5);
    let tam_luong = phan_vi(&do_khung(&a.da, ma, &a.dinh, &a.tam, 8, 2000)[2], 0.5);
    let k36 = so_luong_hieu_luc(a.dinh.len(), 8);
    println!("  Antonia {} đỉnh (p50): 1 luồng {mot:.4} ms, xin 8 luồng (dùng {k36}) {tam_luong:.4} ms/khung", a.dinh.len());
    // "36k không chậm hơn 1 luồng": kế hoạch không cho dung sai đo → chấm bằng cấu trúc: xin 8 luồng ở 36k
    // phải rơi về đúng đường một luồng (cùng mã chạy, không thể chậm hơn); số đo trên chỉ để xem.
    assert_eq!(k36, 1, "36k đỉnh xin 8 luồng phải rơi về 1 luồng (đường một luồng)");
    assert!(p90_8 <= 4.0, "500k 8 luồng p90 {p90_8:.3} ms > 4 ms");
}
