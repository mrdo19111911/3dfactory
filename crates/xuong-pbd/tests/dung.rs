//! Kiểm VAI-1.1: dựng ràng buộc kéo/uốn + khối lượng từ lưới tam giác.

use xuong_pbd::dung::{canh, cap_ke, dung, khoi_luong};
use xuong_pbd::gia;
use xuong_pbd::kieu::*;

const MAT_DO: f32 = 0.25;

#[test]
fn dai_21x21_dem_dung() {
    let (dinh, tam) = gia::dai_20cm();
    let (vai, keo, uon) = dung(&dinh, &tam, MAT_DO);
    assert_eq!(vai.so_dinh(), 441);
    assert_eq!(keo.len(), 1240);
    assert_eq!(uon.len(), 1160);
    assert_eq!(canh(&tam).len(), 1240);
    assert_eq!(cap_ke(&tam).len(), 1160);
    // Cạnh sắp tăng, a < b, l0 = h hoặc h·√2.
    let h = gia::DAI_CANH as f64 / gia::DAI_SO_O as f64;
    for (i, k) in keo.iter().enumerate() {
        assert!(k.a < k.b && k.mem == 0.0);
        if i > 0 {
            assert!((keo[i - 1].a, keo[i - 1].b) < (k.a, k.b));
        }
        let l = k.l0 as f64;
        assert!((l - h).abs() < 1e-6 || (l - h * 2f64.sqrt()).abs() < 1e-6, "l0 = {l}");
    }
    // Tấm phẳng → goc0 = 0 (góc có dấu); vận tốc 0; mọi w > 0 hữu hạn.
    for u in &uon {
        assert!(u.goc0.abs() < 1e-5 && u.mem == 0.0);
    }
    assert!(vai.v.iter().all(|v| *v == Vec3::ZERO));
    assert!(vai.w.iter().all(|w| w.is_finite() && *w > 0.0));
}

#[test]
fn tong_khoi_luong_dung() {
    let (dinh, tam) = gia::dai_20cm();
    let m = khoi_luong(&dinh, &tam, MAT_DO);
    let tong: f64 = m.iter().map(|&x| x as f64).sum();
    let mong = (gia::DAI_CANH as f64).powi(2) * MAT_DO as f64;
    assert!((tong - mong).abs() < 1e-6, "tong = {tong}, mong = {mong}");
    // Góc lưới: đỉnh 0 thuộc 1 tam giác → m = h²/2/3·ρ.
    let h = gia::DAI_CANH as f64 / gia::DAI_SO_O as f64;
    assert!((m[0] as f64 - h * h / 6.0 * MAT_DO as f64).abs() < 1e-9);
    let (vai, _, _) = dung(&dinh, &tam, MAT_DO);
    for i in 0..m.len() {
        assert_eq!(vai.w[i], 1.0 / m[i]);
    }
}

#[test]
fn bo_bon_theo_quy_uoc() {
    // Hai tam giác [0,1,2] và [1,0,3] chung cạnh 0–1: t1 đi 0→1 → p = [0,1,2,3].
    let (vai, tam, u) = gia::tam_gap_90();
    assert_eq!(cap_ke(&tam), vec![u.p]);
    // Đảo chiều: t1 = [1,0,2] đi 1→0 → p = [1,0,2,3].
    assert_eq!(cap_ke(&[[1, 0, 2], [0, 1, 3]]), vec![[1, 0, 2, 3]]);
    let (_, keo, uon) = dung(&vai.x, &tam, 1.0);
    assert_eq!(keo.len(), 5);
    assert_eq!(uon.len(), 1);
    assert!(uon[0].goc0.is_finite());
}

#[test]
fn chay_hai_lan_giong_tung_bit() {
    let (dinh, tam) = gia::luoi_vuong(13, 0.37, Vec3::new(0.1, 0.2, -0.3));
    let (v1, k1, u1) = dung(&dinh, &tam, 0.17);
    let (v2, k2, u2) = dung(&dinh, &tam, 0.17);
    let bit_k = |k: &[RangBuocKeo]| k.iter().map(|r| (r.a, r.b, r.l0.to_bits())).collect::<Vec<_>>();
    let bit_u = |u: &[RangBuocUon]| u.iter().map(|r| (r.p, r.goc0.to_bits())).collect::<Vec<_>>();
    assert_eq!(bit_k(&k1), bit_k(&k2));
    assert_eq!(bit_u(&u1), bit_u(&u2));
    let bw = |v: &Vai| v.w.iter().map(|w| w.to_bits()).collect::<Vec<_>>();
    assert_eq!(bw(&v1), bw(&v2));
    // Thứ tự tam giác bị xáo không đổi danh sách cạnh.
    let mut dao = tam.clone();
    dao.reverse();
    assert_eq!(canh(&dao), canh(&tam));
}

#[test]
fn tam_giac_suy_bien_khong_nan() {
    // Tam giác thẳng hàng (diện tích 0), tam giác chỉ số lặp, đỉnh lẻ không thuộc tam giác nào.
    let dinh = vec![
        Vec3::ZERO,
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(5.0, 5.0, 5.0),
    ];
    let tam = vec![[0, 1, 2], [0, 0, 1], [1, 0, 3], [2, 2, 2]];
    let (vai, keo, uon) = dung(&dinh, &tam, 1.0);
    assert!(vai.w.iter().all(|w| w.is_finite() && *w >= 0.0));
    assert_eq!(vai.w[4], 0.0);
    assert_eq!(vai.w[2], 0.0, "đỉnh chỉ thuộc tam giác diện tích 0 → cố định");
    assert!(keo.iter().all(|k| k.l0.is_finite() && k.a != k.b));
    assert!(uon.iter().all(|u| u.goc0.is_finite()));
    // Cặp kề duy nhất (cạnh 0–1) gồm tam giác diện tích 0 [0,1,2] → bị bỏ, không sinh uốn.
    assert_eq!(uon.len(), 0);
    assert_eq!(xuong_pbd::dung::dung_dem(&dinh, &tam, 1.0).3, 3);
    // Lưới rỗng.
    let (v0, k0, u0) = dung(&[], &[], 1.0);
    assert!(v0.x.is_empty() && k0.is_empty() && u0.is_empty());
}

#[test]
fn tam_giac_trung_lap_bi_bo() {
    // [0,1,2] lặp lại (kể cả xoay/đảo chiều): không sinh uốn c = d, không cộng đôi khối lượng.
    let dinh = vec![Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 1.0)];
    let mot = vec![[0, 2, 1], [1, 2, 3]];
    let lap = vec![[0, 2, 1], [1, 2, 3], [2, 1, 0], [0, 2, 1]];
    let (v1, k1, u1) = dung(&dinh, &mot, 2.0);
    let (v2, k2, u2, bo) = xuong_pbd::dung::dung_dem(&dinh, &lap, 2.0);
    assert_eq!(bo, 2);
    assert_eq!(v1.w, v2.w);
    assert_eq!(k1, k2);
    assert_eq!(u1, u2);
    assert_eq!(u2.len(), 1);
    assert!(u2.iter().all(|u| u.p[2] != u.p[3]));
    assert_eq!(khoi_luong(&dinh, &lap, 2.0), khoi_luong(&dinh, &mot, 2.0));
}
