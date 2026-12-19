//! Test `rai` trên lưới giả: mảng phẳng (đường thẳng), cầu (vòng kín), đa tuyến có nhánh lặn qua khe.

use super::*;
use crate::bang_duong::dung_duong;
use crate::kieu::DacTaDuong;
use xuong_mat_hinh::gia::{cau, mang_phang};

fn duong(be: &BeMat, moc: &[(&str, u32)], kin: bool) -> DuongBeMat {
    let moc: Vec<(String, u32)> = moc.iter().map(|(t, i)| (t.to_string(), *i)).collect();
    let dt = DacTaDuong { ten: "x".into(), moc: moc.iter().map(|m| m.0.clone()).collect(), kin };
    dung_duong(be, &dt, &moc).unwrap()
}

#[test]
fn rai_deu_tren_doan_thang() {
    let (dinh, tam) = mang_phang(21, 0.005);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let d = duong(&be, &[("a", 2 * 21 + 1), ("b", 2 * 21 + 19)], false); // 90 mm dọc x
    for (cach, so, dau) in [(CachRai::Trong, 5, 0.015), (CachRai::CaHaiDau, 4, 0.0)] {
        let x = rai_duong(&be, &d, so, cach).unwrap();
        let px: Vec<f32> = x.iter().map(|b| b.dau.vi_tri(&dinh).x - 0.005).collect();
        let buoc = if cach == CachRai::Trong { 0.015 } else { 0.03 };
        for (k, v) in px.iter().enumerate() {
            assert!((v - dau - buoc * k as f32).abs() < 2e-5, "{cach:?} {px:?}");
        }
        for b in &x {
            assert_eq!(b.dau.chi_so.len(), 3);
            assert!(b.dau.vi_tri(&dinh).z.abs() < 1e-7 && (b.duoi.vi_tri(&dinh) - b.dau.vi_tri(&dinh)).length() > 1e-3);
        }
    }
    assert!(rai_duong(&be, &d, 0, CachRai::Trong).is_err());
    assert!(rai_duong(&be, &d, 3, CachRai::Vong).is_err());
}

#[test]
fn rai_vong_tren_cau_va_di_theo_dang() {
    let (dinh, tam) = cau(Vec3::ZERO, 0.05, 24, 48);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let v = |i: u32, j: u32| 1 + (i - 1) * 48 + j;
    let d = duong(&be, &[("a", v(12, 0)), ("b", v(12, 12)), ("c", v(12, 24)), ("e", v(12, 36))], true);
    let x = rai_duong(&be, &d, 8, CachRai::Vong).unwrap();
    let p: Vec<Vec3> = x.iter().map(|b| b.dau.vi_tri(&dinh)).collect();
    let kc: Vec<f32> = (0..8).map(|k| p[k].distance(p[(k + 1) % 8])).collect();
    let tb = kc.iter().sum::<f32>() / 8.0;
    assert!(kc.iter().all(|&c| (c / tb - 1.0).abs() < 0.02), "{kc:?}");
    // Phóng to lưới 2 lần: đầu xương vẫn nằm trên mặt tam giác (tổ hợp lồi 3 đỉnh) và đi theo.
    let to: Vec<Vec3> = dinh.iter().map(|q| *q * 2.0).collect();
    assert!(x.iter().all(|b| b.dau.vi_tri(&to).abs_diff_eq(b.dau.vi_tri(&dinh) * 2.0, 1e-6)));
}

#[test]
fn cung_that_va_vong_khe() {
    // Đi 0 → 3 mm theo x, lặn 2 mm theo −z rồi lên lại (lệch 0,2 mm theo y), đi tiếp tới 6 mm: vòng (3, 7).
    let mut p: Vec<Vec3> = (0..=3).map(|i| Vec3::new(i as f32 * 1e-3, 0.0, 0.0)).collect();
    p.extend([Vec3::new(3e-3, 0.0, -1e-3), Vec3::new(3e-3, 1e-4, -2e-3), Vec3::new(3e-3, 2e-4, -1e-3), Vec3::new(3e-3, 2e-4, 0.0)]);
    p.extend((4..=6).map(|i| Vec3::new(i as f32 * 1e-3, 2e-4, 0.0)));
    assert_eq!(vong_khe(&p, false), vec![(3, 7)]);
    let cum = cung_tich_luy(&p, false);
    let that: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
    assert!((cum[cum.len() - 1] - that).abs() < 1e-9 && cum.len() == p.len());
    let (k, t) = tim_doan(&cum, 1.5e-3);
    assert!(k == 1 && (t - 0.5).abs() < 1e-4, "{k} {t}");
    assert!((s_cua(&cum, 1, 0.5) - 1.5e-3).abs() < 1e-9);
    assert!(vong_khe(&p[..4], false).is_empty());
    // Vòng kín: thêm đoạn khép; đầu và cuối kề nhau không phải vòng.
    let tron: Vec<Vec3> = (0..40).map(|k| Vec3::new((k as f32 * 0.157).cos(), (k as f32 * 0.157).sin(), 0.0) * 6.4e-3).collect();
    assert!(vong_khe(&tron, true).is_empty());
    assert_eq!(cung_tich_luy(&tron, true).len(), 41);
}

#[test]
fn dau_vao_hong_tra_loi() {
    let (dinh, tam) = mang_phang(21, 0.005);
    let be = BeMat::moi(&dinh, &tam).unwrap();
    let d = duong(&be, &[("a", 2 * 21 + 1), ("b", 2 * 21 + 19)], false);
    assert!(rai_duong(&be, &d, SO_XUONG_TOI_DA, CachRai::Trong).is_ok());
    assert!(rai_duong(&be, &d, SO_XUONG_TOI_DA + 1, CachRai::Trong).is_err());
    assert!(rai_duong(&be, &d, usize::MAX / 2, CachRai::Trong).is_err());
    let mut rong = d.clone();
    rong.diem[3].chi_so.clear();
    rong.diem[3].trong_so.clear();
    assert!(rai_duong(&be, &rong, 4, CachRai::Trong).is_err());
    let mut nan = d.clone();
    nan.diem[3].trong_so[0] = f32::NAN;
    assert!(rai_duong(&be, &nan, 4, CachRai::Trong).is_err());
    let mut trung = d.clone();
    let k0 = trung.diem[0].clone();
    trung.diem.iter_mut().for_each(|k| *k = k0.clone());
    assert!(rai_duong(&be, &trung, 4, CachRai::Trong).is_err());
}
