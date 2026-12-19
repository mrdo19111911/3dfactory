//! Kiểm VAI-1.7: số đo vải (giãn, động năng, thế năng f64, cờ NaN) trên ca tính tay.

use xuong_pbd::gia;
use xuong_pbd::kieu::*;
use xuong_pbd::so_do::{do_vai, nang_luong};

const SAI: f64 = 1e-9;
const G: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Hai hạt cách nhau 1.1 (giãn 10 %), hạt 1 khối lượng 2 kg, vận tốc (3, 4, 0), cao y = 0.5.
fn hai_hat(mem: f32) -> (Vai, Vec<RangBuocKeo>) {
    let x = vec![Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.1, 0.5, 0.0)];
    let v = vec![Vec3::new(9.0, 9.0, 9.0), Vec3::new(3.0, 4.0, 0.0)];
    (Vai { x, v, w: vec![0.0, 0.5] }, vec![RangBuocKeo { a: 0, b: 1, l0: 1.0, mem }])
}

#[test]
fn hai_hat_gian_10_phan_tram() {
    let (vai, k) = hai_hat(0.0);
    let s = do_vai(&vai, &k, G);
    // Tính tay từ chính giá trị f32 đã ép sang f64.
    let l = 1.1f32 as f64;
    let gian = (l - 1.0) / 1.0;
    // gian_max/gian_tb là f64 (gói sửa VAI-1.8) → khớp đáp án f64 < 1e-12 (tiêu chí < 1e-9).
    assert!((s.gian_max - gian).abs() < 1e-12 && (s.gian_tb - gian).abs() < 1e-12, "{:?}", s);
    assert!((s.gian_max - 0.1).abs() < 1e-7);
    // Động năng: ½·2·25 = 25 (hạt 0 cố định bị bỏ dù có vận tốc).
    assert!((s.dong_nang - 25.0).abs() < SAI, "{}", s.dong_nang);
    // Thế năng trọng trường: −m·(g·x) = 2·9.81·0.5 (đúng theo f32 của g và y).
    let tn = 2.0 * (9.81f32 as f64) * (0.5f32 as f64);
    assert!((s.the_nang - tn).abs() < SAI, "{}", s.the_nang);
    assert!((nang_luong(&s) - (25.0 + tn)).abs() < SAI);
    assert!(!s.nan);
}

#[test]
fn the_nang_dan_hoi() {
    let mem = 1e-3f32;
    let (vai, k) = hai_hat(mem);
    let s = do_vai(&vai, &k, Vec3::ZERO);
    let c = 1.1f32 as f64 - 1.0;
    let mong = c * c / (2.0 * mem as f64);
    assert!((s.the_nang - mong).abs() < SAI, "{} vs {}", s.the_nang, mong);
    assert!((s.the_nang - 5.0).abs() < 1e-4);
}

#[test]
fn nen_tinh_0_va_trung_binh() {
    // Chuỗi 4 hạt đoạn 0.1: kéo đoạn 1 lên 0.12 (+20 %), nén đoạn 2 còn 0.05 → giãn [0, 0.2, 0].
    let (mut vai, k) = gia::chuoi_hat(4, 0.1);
    vai.x = vec![
        Vec3::ZERO,
        Vec3::new(0.1, 0.0, 0.0),
        Vec3::new(0.22, 0.0, 0.0),
        Vec3::new(0.27, 0.0, 0.0),
    ];
    let s = do_vai(&vai, &k, G);
    let l0 = 0.1f32 as f64;
    let l1 = 0.22f32 as f64 - 0.1f32 as f64;
    let g1 = (l1 - l0) / l0;
    assert!((s.gian_max - g1).abs() < 1e-12 && (s.gian_tb - g1 / 3.0).abs() < 1e-12, "{:?}", s);
    // Mọi y = 0, v = 0 → năng lượng 0 tuyệt đối.
    assert_eq!(s.dong_nang, 0.0);
    assert_eq!(s.the_nang, 0.0);
}

#[test]
fn dai_dung_yen_khong_gian() {
    let (dinh, tam) = gia::dai_20cm();
    let (vai, k, _) = xuong_pbd::dung::dung(&dinh, &tam, 0.25);
    let s = do_vai(&vai, &k, G);
    assert!(s.gian_max < 1e-6 && s.gian_tb < 1e-6, "{:?}", s);
    assert_eq!(s.dong_nang, 0.0);
    assert!(s.the_nang.abs() < SAI && !s.nan);
    // Không ràng buộc → giãn 0.
    let s0 = do_vai(&vai, &[], G);
    assert_eq!((s0.gian_max, s0.gian_tb), (0.0, 0.0));
}

#[test]
fn phat_hien_nan_inf() {
    for (o_x, gt) in [(true, f32::NAN), (true, f32::INFINITY), (false, f32::NAN), (false, f32::NEG_INFINITY)] {
        let (mut vai, k) = hai_hat(0.0);
        if o_x {
            vai.x[1].y = gt;
        } else {
            vai.v[0].z = gt; // cả đỉnh cố định cũng phải bị phát hiện
        }
        assert!(do_vai(&vai, &k, G).nan, "x? {o_x} giá trị {gt}");
    }
    for gt in [f32::NAN, f32::INFINITY] {
        let (mut vai, k) = hai_hat(0.0);
        vai.w[1] = gt;
        assert!(do_vai(&vai, &k, G).nan, "w = {gt}");
    }
    let (vai, k) = hai_hat(0.0);
    let s = do_vai(&vai, &k, G);
    assert!(!s.nan && s.bo_qua == DemBoQua::default());
}
