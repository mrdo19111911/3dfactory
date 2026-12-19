//! Test MAT-2.1: so cung lớn trên cầu giả, dừng sớm, mặt nạ, thời gian 15 k đỉnh.

use super::*;
use crate::gia::cau;

/// Sai số tương đối (max, TB) so với cung lớn, nguồn = `so_nguon` đỉnh rải đều, đích = mọi đỉnh khác.
fn sai_so_cau(vong: usize, doan: usize, so_nguon: usize) -> (f64, f64, usize) {
    let (d, t) = cau(Vec3::ZERO, 1.0, vong, doan);
    let ke = Ke::tu_tam(&t, d.len());
    let (mut max, mut tong, mut dem) = (0f64, 0f64, 0usize);
    for k in 0..so_nguon {
        let s = (k * (d.len() - 1)) / (so_nguon - 1).max(1);
        let kc = khoang_cach(&d, &ke, &[s as u32], f32::INFINITY);
        for (j, &g) in kc.iter().enumerate() {
            let cung = (d[s].dot(d[j]) as f64).clamp(-1.0, 1.0).acos();
            if j == s || cung < 1e-4 {
                continue;
            }
            let e = (g as f64 - cung).abs() / cung;
            max = max.max(e);
            tong += e;
            dem += 1;
        }
    }
    (max, tong / dem.max(1) as f64, dem)
}

#[test]
fn cau_gan_cung_lon() {
    // Sai số lớn nhất nằm sát điểm đối cực (mặt sóng hội tụ, xấp xỉ bậc 1 hụt ~1 cạnh); giảm theo cỡ lưới.
    for (vong, doan) in [(40, 80), (80, 160)] {
        let (max, tb, dem) = sai_so_cau(vong, doan, 25);
        println!("cầu {vong}×{doan}: {dem} cặp, sai số max {:.3} %, TB {:.3} %", max * 100.0, tb * 100.0);
        assert!(max < 0.03, "max {max}");
    }
}

#[test]
fn dung_som_va_mat_na() {
    let (d, t) = cau(Vec3::ZERO, 1.0, 30, 60);
    let ke = Ke::tu_tam(&t, d.len());
    let du = khoang_cach(&d, &ke, &[0, 100], f32::INFINITY);
    let cut = khoang_cach(&d, &ke, &[0, 100], 0.5);
    for (a, b) in du.iter().zip(&cut) {
        if *a <= 0.5 {
            assert_eq!(a, b);
        } else {
            assert!(b.is_infinite());
        }
    }
    assert_eq!((du[0], du[100]), (0.0, 0.0));
    let m = mat_na_gauss(&du, 0.2, 0.01);
    assert_eq!(m.chi_so[0], 0);
    assert!((m.trong_so[0] - 1.0).abs() < 1e-6);
    assert!(m.chi_so.windows(2).all(|w| w[0] < w[1]));
    // Đỉnh ngoài mặt nạ: không có trong danh sách (= 0 đúng); đỉnh trong: w ≥ cat.
    assert!(m.trong_so.iter().all(|&w| (0.01..=1.0).contains(&w)));
    let m2 = mat_na_trac_dia(&d, &ke, &[0, 100], 0.2, 0.01);
    assert_eq!(m, m2);
    // Đầu vào rỗng / nguồn sai chỉ số: không hoảng.
    assert!(khoang_cach(&d, &ke, &[], 1.0).iter().all(|x| x.is_infinite()));
    assert!(khoang_cach(&[], &Ke::default(), &[3], 1.0).is_empty());
    assert_eq!(mat_na_gauss(&[0.0, 0.1], 0.0, 0.5).chi_so, vec![0]);
}

#[test]
fn mang_phang_khop_euclid_va_da_nguon_bang_min() {
    // Mảng phẳng: khoảng cách phải khớp Euclid (mở phẳng chính xác trên mặt phẳng).
    let (d, t) = crate::gia::mang_phang(60, 0.01);
    let ke = Ke::tu_tam(&t, d.len());
    for s in [0usize, 1234, 3599, 1830] {
        let kc = khoang_cach(&d, &ke, &[s as u32], f32::INFINITY);
        let lech = kc.iter().zip(&d).map(|(&g, p)| (g - p.distance(d[s])).abs()).fold(0f32, f32::max);
        assert!(lech < 1e-4, "nguồn {s}: lệch {lech}");
    }
    // Đa nguồn = min các lần đơn nguồn (cắt lần lan chỉ bỏ vùng chắc chắn không gần nhất).
    let (d, t) = cau(Vec3::ZERO, 1.0, 40, 80);
    let ke = Ke::tu_tam(&t, d.len());
    let nguon = [5u32, 900, 2000, 3100];
    let da = khoang_cach(&d, &ke, &nguon, f32::INFINITY);
    let don: Vec<Vec<f32>> = nguon.iter().map(|&s| khoang_cach(&d, &ke, &[s], f32::INFINITY)).collect();
    for (j, &g) in da.iter().enumerate() {
        let m = don.iter().map(|v| v[j]).fold(f32::INFINITY, f32::min);
        assert!((g - m).abs() <= 1e-6, "đỉnh {j}: đa nguồn {g}, min đơn nguồn {m}");
    }
}

/// Thời gian trung bình (ms) một lần trắc địa toàn lưới, `lan` nguồn khác nhau.
fn do_ms(d: &[Vec3], t: &[[u32; 3]], lan: usize) -> f64 {
    let ke = Ke::tu_tam(t, d.len());
    let bd = std::time::Instant::now();
    let mut tong = 0f32;
    for k in 0..lan {
        tong += khoang_cach(d, &ke, &[(k * 701 % d.len()) as u32], f32::INFINITY).iter().sum::<f32>();
    }
    assert!(tong.is_finite());
    bd.elapsed().as_secs_f64() * 1000.0 / lan as f64
}

#[test]
#[ignore = "đo thời gian trắc địa 15 k đỉnh, có chốt < 20 ms phụ thuộc máy; chạy tay bằng --release -- --ignored"]
fn do_trac_dia_15k() {
    let (d, t) = cau(Vec3::ZERO, 0.1, 120, 125);
    let ms = do_ms(&d, &t, 20);
    println!("trắc địa toàn lưới {} đỉnh (cầu UV): {ms:.2} ms/lần", d.len());
    let mut xau = ms;
    for xen_ke in [false, true] {
        let (d, t) = super::thu_do::cau_khoi(50, xen_ke);
        let ms = do_ms(&d, &t, 20);
        println!("trắc địa toàn lưới {} đỉnh (cube-sphere, chéo xen kẽ {xen_ke}): {ms:.2} ms/lần", d.len());
        xau = xau.max(ms);
    }
    let (d, t) = super::thu_do::cau_khoi(50, false);
    let ke = Ke::tu_tam(&t, d.len());
    let mut ms30 = 0f64;
    for so in [30usize, 100, 200] {
        // 5 bộ nguồn × 4 lần: báo trung vị và chậm nhất (máy dùng chung nên lần chậm nhất có nhiễu).
        let mut t: Vec<f64> = (0..20u64)
            .map(|h| {
                let nguon = super::thu_do::ngau_nhien(3 + (h % 5) * 31, so, d.len());
                let bd = std::time::Instant::now();
                let kc = khoang_cach(&d, &ke, &nguon, f32::INFINITY);
                assert!(kc.iter().all(|x| x.is_finite()));
                bd.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        t.sort_by(f64::total_cmp);
        let ms = t[t.len() / 2];
        println!("trắc địa {so} nguồn, cube-sphere 15002 đỉnh: trung vị {ms:.2} ms, chậm nhất {:.2} ms", t[t.len() - 1]);
        if so == 30 {
            ms30 = ms;
        }
    }
    assert!(xau.max(ms30) < 20.0, "{xau} / {ms30} ms");
}

