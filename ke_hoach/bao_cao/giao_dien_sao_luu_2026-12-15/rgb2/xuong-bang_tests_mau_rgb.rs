//! `mau_rgb`: 6 màu da sẵn nằm trong vùng da người thật; chiếu giữ nguyên màu trong vùng, đưa mọi màu khác (xanh lá, tím,
//! trắng, đen…) về màu trong vùng GẦN NHẤT; khoảng kéo từng kênh chứa giá trị hiện tại và dừng đúng mép; sRGB ↔ tuyến
//! tính và mã hex khứ hồi đúng.
use egui::ecolor::gamma_from_linear;
use xuong_bang::mau_rgb::*;
use xuong_bang::ngoai_hinh::{NgoaiHinh, DA_SAN};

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
    for (ten, c) in DA_SAN {
        assert!(trong_vung_da(c), "{ten}: Lab {:?}", lab(c));
        assert_eq!(chieu_da(c), c, "{ten}");
    }
    assert_eq!(NgoaiHinh::default().mau_da, DA_SAN[1].1);
}

#[test]
fn chieu_ra_mau_trong_vung_gan_nhat() {
    let la: [[f32; 3]; 8] =
        [[0.0, 1.0, 0.0], [0.5, 0.0, 0.5], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.2, 0.2, 0.2], [1.0, 1.0, 0.0]];
    // màu trong vùng dày đặc để so "gần nhất" (lưới thưa hơn thật nên khoảng cách tốt nhất của lưới ≥ khoảng cách thật)
    let trong: Vec<[f32; 3]> = luoi(64).into_iter().filter(|c| trong_vung_da(*c)).map(lab).collect();
    assert!(trong.len() > 1000, "vùng da quá hẹp: {}", trong.len());
    let mut so_trong = 0;
    for c in la.into_iter().chain(luoi(10)) {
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
    assert!(so_trong > 0, "lưới thử không có màu nào trong vùng");
}

#[test]
fn khoang_keo_chua_gia_tri_hien_tai_va_dung_o_mep() {
    let mau: Vec<[f32; 3]> = DA_SAN.iter().map(|x| x.1).chain(luoi(8).into_iter().map(chieu_da)).collect();
    for c in mau {
        let s = sang_u8(c);
        for k in 0..3 {
            let (lo, hi) = khoang_da(c, k);
            assert!(lo <= s[k] && s[k] <= hi, "{c:?} kênh {k}: {s:?} ngoài {lo}..={hi}");
            for v in [lo.checked_sub(1), hi.checked_add(1)].into_iter().flatten() {
                let mut x = c;
                x[k] = tu_u8([v; 3])[0];
                assert!(!trong_vung_da(x), "{c:?} kênh {k}: {v} ngay ngoài {lo}..={hi} mà vẫn trong vùng");
            }
        }
    }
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
