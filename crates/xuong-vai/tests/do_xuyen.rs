//! VAI-2.8: đo xuyên áo–thân trên thân trụ giả, số xuyên biết trước (giải tích + vét cạn tham chiếu).

use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Vec3};
use xuong_va_cham::kc_luoi::{kc_vet_can, KcLuoi};
use xuong_vai::do_xuyen::{do_xuyen, do_xuyen_than, thu_do_xuyen, thu_do_xuyen_than};
use xuong_vai::gia::{self, TruGiai, R_THAN};

/// Áo trụ với vòng k (32 đỉnh/vòng) đặt ở bán kính `r(k)`.
fn ao_vong(r: impl Fn(usize) -> f32) -> Vec<Vec3> {
    let mut d = gia::ao_tru().dinh;
    for (i, p) in d.iter_mut().enumerate() {
        let rk = r(i / 32);
        let l = (p.x * p.x + p.z * p.z).sqrt();
        (p.x, p.z) = (p.x * rk / l, p.z * rk / l);
    }
    d
}

fn trong_tam_y(t: &gia::ThanGia, ti: usize) -> f32 {
    t.tam[ti].iter().map(|&i| t.dinh[i as usize].y).sum::<f32>() / 3.0
}

#[test]
fn ao_ho_5mm_khong_xuyen() {
    let s = do_xuyen(&gia::ao_tru().dinh, &TruGiai::than(), &[]);
    assert_eq!((s.so_dinh_xuyen, s.xuyen_max_mm, s.so_tam_da_lo), (0, 0.0, 0));
}

#[test]
fn thu_nho_dem_dung_va_do_sau_giai_tich() {
    // Vòng 0..=4 lún 1..5 mm, vòng 7 lún 7.25 mm, còn lại hở 5 mm → 6 vòng × 32 = 192 đỉnh, sâu nhất 7.25 mm.
    let r = |k: usize| match k {
        0..=4 => R_THAN - 0.001 * (k + 1) as f32,
        7 => R_THAN - 0.00725,
        _ => R_THAN + 0.005,
    };
    let s = do_xuyen(&ao_vong(r), &TruGiai::than(), &[false, true, false]);
    println!("giải tích: {} đỉnh xuyên, sâu {:.5} mm (đúng 192, 7.25)", s.so_dinh_xuyen, s.xuyen_max_mm);
    assert_eq!(s.so_dinh_xuyen, 192);
    assert!((s.xuyen_max_mm - 7.25).abs() < 0.01);
    assert_eq!(s.so_tam_da_lo, 2);
}

#[test]
fn mat_na_an_loai_vung_an_va_khop_vet_can() {
    let t = gia::than_tru();
    let r = |k: usize| if k <= 4 || (10..=12).contains(&k) { R_THAN - 0.005 } else { R_THAN + 0.005 };
    let d = ao_vong(r);
    let tam_ao = gia::ao_tru().tam;
    let kc = KcLuoi::moi(&t.dinh, &t.tam);
    let an: Vec<bool> = (0..t.tam.len()).map(|ti| trong_tam_y(&t, ti) < 1.2).collect();
    let s = do_xuyen_than(&d, &tam_ao, &t.mac(), &kc, &an);
    // Tham chiếu vét cạn: chỉ vòng 10..=12 (y 1.25–1.3, vùng hiện) được tính.
    let mong = (320..416).map(|i| -kc_vet_can(&t.dinh, &t.tam, d[i]).0).fold(0.0f32, f32::max) * 1000.0;
    println!("mặt nạ: {} đỉnh xuyên (đúng 96), sâu {:.5} mm (vét cạn {mong:.5}, trụ giải tích 5.0)", s.so_dinh_xuyen, s.xuyen_max_mm);
    assert_eq!(s.so_dinh_xuyen, 96);
    assert!((s.xuyen_max_mm - mong).abs() < 0.01);
    let khong_an = do_xuyen_than(&d, &tam_ao, &t.mac(), &kc, &[]);
    assert_eq!(khong_an.so_dinh_xuyen, 256);
}

#[test]
fn dem_tam_giac_da_lo_duoi_ao() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let kc = TruGiai::than();
    let nam = |a: f32, b: f32| (0..t.tam.len()).filter(|&ti| (a..=b).contains(&trong_tam_y(&t, ti))).count() as u32;
    let s = do_xuyen_than(&ao.dinh, &ao.tam, &t.mac(), &kc, &[]);
    assert_eq!(s.so_tam_da_lo, nam(0.995, 1.41));
    let an: Vec<bool> = (0..t.tam.len()).map(|ti| (0.99..=1.41).contains(&trong_tam_y(&t, ti))).collect();
    assert_eq!(do_xuyen_than(&ao.dinh, &ao.tam, &t.mac(), &kc, &an).so_tam_da_lo, 0);
    let an: Vec<bool> = (0..t.tam.len()).map(|ti| (0.99..=1.2).contains(&trong_tam_y(&t, ti))).collect();
    let s2 = do_xuyen_than(&ao.dinh, &ao.tam, &t.mac(), &kc, &an);
    println!("da lộ: không ẩn {}, ẩn 0.99–1.2 → {}", s.so_tam_da_lo, s2.so_tam_da_lo);
    assert_eq!(s2.so_tam_da_lo, nam(1.2, 1.41));
}

#[test]
fn lap_lai_tung_bit() {
    let t = gia::than_tru();
    let d = ao_vong(|k| R_THAN + 0.004 - 0.0007 * k as f32);
    let kc = KcLuoi::moi(&t.dinh, &t.tam);
    let chay = || {
        let s = do_xuyen_than(&d, &gia::ao_tru().tam, &t.mac(), &kc, &[]);
        (s.so_dinh_xuyen, s.so_tam_da_lo, bam_f32(&[s.xuyen_max_mm]))
    };
    assert_eq!(chay(), chay());
}

#[test]
fn dau_vao_hong_tra_loi() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let mut d = ao.dinh.clone();
    d[0].z = f32::NAN;
    assert!(thu_do_xuyen(&d, &TruGiai::than(), &[]).is_err());
    assert!(thu_do_xuyen_than(&d, &ao.tam, &t.mac(), &TruGiai::than(), &[]).is_err());
    assert!(thu_do_xuyen_than(&ao.dinh, &ao.tam, &t.mac(), &TruGiai::than(), &[true; 3]).is_err());
}

/// Đo tốc độ: `cargo test -p xuong-vai --release --test do_xuyen -- --ignored --nocapture`.
#[test]
#[ignore = "đo tốc độ: chạy tay --release -- --ignored --nocapture"]
fn toc_do_release() {
    let (dinh, tam) = xuong_va_cham::gia::luoi_than_kin_gia();
    let t = gia::than_tru();
    let than = xuong_vai::kieu::ThanMac { dinh: &dinh, tam: &tam, khung: &t.khung, da: &t.da, moc: &t.moc };
    let (ao, tam_ao) = gia::ong(0.13, 0.13, 0.95, 1.45, 250, 200);
    let kc = KcLuoi::moi(&dinh, &tam);
    let an: Vec<bool> = (0..tam.len()).map(|i| i % 2 == 0).collect();
    let t0 = Instant::now();
    let s = do_xuyen_than(&ao, &tam_ao, &than, &kc, &an);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    println!("do_xuyen_than {} đỉnh áo × {} tam giác thân: {ms:.1} ms ({s:?})", ao.len(), tam.len());
}
