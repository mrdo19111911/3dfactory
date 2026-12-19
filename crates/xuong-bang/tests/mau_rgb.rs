//! `mau_rgb` + `vung_da`: 6 màu da sẵn nằm trong vùng da người thật, hai đầu vùng không ra ô liu hay hồng nhạt; chiếu giữ
//! nguyên màu trong vùng, đưa mọi màu khác (xanh lá, tím, trắng, đen…) về màu trong vùng GẦN NHẤT; kéo một thanh đi từ da
//! tối nhất tới sáng nhất mà không ra khỏi vùng; sRGB ↔ tuyến tính và mã hex khứ hồi đúng.
use egui::ecolor::gamma_from_linear;
use xuong_bang::mau_rgb::*;
use xuong_bang::ngoai_hinh::{NgoaiHinh, DA_MAC_DINH};
use xuong_bang::vung_da::*;

/// 6 màu da sẵn (bảng giả = gói nhúng `mau/da`).
fn da_san() -> Vec<[f32; 3]> {
    xuong_bang::gia::bang_mau().da.into_iter().map(|x| x.1).collect()
}

/// Lưới màu tuyến tính đều theo sRGB, `n` mức mỗi kênh (0 và 255 luôn có).
fn luoi(n: u32) -> Vec<[f32; 3]> {
    let m = |i: u32| (i * 255 / (n - 1)) as u8;
    (0..n * n * n).map(|i| tu_u8([m(i % n), m(i / n % n), m(i / n / n)])).collect()
}

fn de(p: [f32; 3], q: [f32; 3]) -> f32 {
    p.iter().zip(q).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt()
}

#[test]
fn mau_da_san_trong_vung_va_mac_dinh_khong_doi() {
    for (ten, c) in xuong_bang::gia::bang_mau().da {
        assert!(trong_vung_da(c), "{ten}: Lab {:?}", lab(c));
        assert_eq!(chieu_da(c), c, "{ten}");
    }
    assert_eq!(NgoaiHinh::default().mau_da, DA_MAC_DINH);
    assert_eq!(DA_MAC_DINH, da_san()[1]);
}

#[test]
fn chieu_ra_mau_trong_vung_gan_nhat() {
    let la: [[f32; 3]; 8] =
        [[0.0, 1.0, 0.0], [0.5, 0.0, 0.5], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.2, 0.2, 0.2], [1.0, 1.0, 0.0]];
    // màu trong vùng dày đặc để so "gần nhất" (lưới thưa hơn thật nên khoảng cách tốt nhất của lưới ≥ khoảng cách thật)
    let trong: Vec<[f32; 3]> = luoi(64).into_iter().filter(|c| trong_vung_da(*c)).map(lab).collect();
    assert!(trong.len() > 300, "vùng da quá hẹp: {}", trong.len());
    let mut so_trong = 0;
    for c in la.into_iter().chain(luoi(10)).chain(da_san()) {
        let p = chieu_da(c);
        assert!(trong_vung_da(p) && p.iter().all(|x| (0.0..=1.0).contains(x)), "{c:?} → {p:?} (Lab {:?})", lab(p));
        let d = de(lab(c), lab(p));
        let tot = trong.iter().map(|q| de(lab(c), *q)).fold(f32::MAX, f32::min);
        assert!(d <= tot + 1e-2, "{c:?}: chiếu cách {d}, lưới có màu trong vùng cách {tot}");
        if trong_vung_da(c) {
            assert_eq!(p, c);
            so_trong += 1;
        }
    }
    assert!(so_trong >= da_san().len());
}

#[test]
fn hai_dau_vung_khong_ra_o_liu_hay_hong_nhat() {
    for x in ["#423829", "#DFC3BF"] {
        assert!(!trong_vung_da(doc_hex(x).unwrap()), "{x}");
    }
    let (mut toi, mut sang) = (0, 0);
    for c in luoi(86).into_iter().filter(|c| trong_vung_da(*c)) {
        let [l, a, b] = lab(c);
        let h = b.atan2(a).to_degrees();
        toi += (l < 30.0) as u32;
        sang += (l > 75.0) as u32;
        assert!(l > 30.0 || h < 64.1, "{}: da tối h {h}", hex(c));
        assert!(l < 75.0 || (h > 48.0 && b > 9.0), "{}: da sáng h {h}, b* {b}", hex(c));
    }
    assert!(toi > 5 && sang > 5, "lưới thử không chạm hai đầu: {toi}, {sang}");
}

#[test]
fn keo_mot_thanh_di_het_vung_da_va_luon_trong_vung() {
    let mau: Vec<[f32; 3]> = da_san().into_iter().chain(luoi(6).into_iter().map(chieu_da)).collect();
    for c in mau {
        for k in 0..3 {
            let (lo, hi) = khoang_da(c, k);
            let s = sang_u8(c)[k];
            assert!(lo <= s && s <= hi, "{} kênh {k}: {s} ngoài {lo}..={hi}", hex(c));
            assert_eq!(keo_da(c, k, s), c, "không kéo thì không đổi màu");
            let (toi, sang) = (lab(keo_da(c, k, 0))[0], lab(keo_da(c, k, 255))[0]);
            assert!(toi < 24.1 && sang > 80.9, "{} kênh {k}: kéo hết hai đầu chỉ tới L* {toi}..{sang}", hex(c));
            for v in 0..=255 {
                let x = keo_da(c, k, v);
                assert!(trong_vung_da(x), "{} kênh {k} = {v} → {} ngoài vùng, Lab {:?}", hex(c), hex(x), lab(x));
                assert_eq!(sang_u8(x)[k], v.clamp(lo, hi), "{} kênh {k} = {v} → {}", hex(c), hex(x));
            }
        }
    }
}

/// Việc của MỘT khung kéo da: khoảng của ba thanh + màu mới.
#[test]
fn mot_khung_keo_da_duoi_1_ms() {
    let (c, mut tong) = (NgoaiHinh::default().mau_da, 0.0f32);
    let dau = std::time::Instant::now();
    for v in 0..=255 {
        tong += (0..3).map(|k| khoang_da(c, k).0 as f32).sum::<f32>() + keo_da(c, 0, v)[1];
    }
    let mot = dau.elapsed().as_secs_f64() * 1e6 / 256.0;
    println!("một khung kéo da: {mot:.1} µs (tổng kiểm {tong})");
    assert!(mot < 1000.0, "{mot} µs");
}

#[test]
fn srgb_tuyen_tinh_va_hex_khu_hoi() {
    for s in 0..=255u8 {
        assert_eq!(sang_u8(tu_u8([s, 0, 255])), [s, 0, 255]);
    }
    for i in 0..=1000 {
        let v = i as f32 / 1000.0;
        let ve = tu_u8(sang_u8([v; 3]))[0];
        assert!((gamma_from_linear(ve) - gamma_from_linear(v)).abs() <= 1.0 / 255.0, "{v} → {ve}");
    }
    for c in luoi(5) {
        assert_eq!(doc_hex(&hex(c)), Some(c), "{}", hex(c));
    }
    assert_eq!(doc_hex(" ff0080 "), Some(tu_u8([255, 0, 128])));
    assert_eq!(doc_hex("#12345"), None);
    assert_eq!(doc_hex("#12345g"), None);
    assert_eq!(doc_hex("#1234ể"), None);
}
