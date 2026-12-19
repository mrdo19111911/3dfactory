//! Tiêu chí so ảnh: giống hệt, lệch 1 điểm, lệch 1 %, khác cỡ, ngưỡng.

use xuong_anh::gia::{dai_mau, nhieu, splitmix64};
use xuong_anh::kieu::{LoiAnh, NguongAnh};
use xuong_anh::so::so_anh;

#[test]
fn giong_het_0_phan_tram_psnr_vo_cuc() {
    let a = nhieu(64, 48, 3);
    let s = so_anh(&a, &a.clone(), 8).unwrap();
    println!("giống hệt: tỉ lệ = {} %, PSNR = {} dB, lệch lớn nhất = {}", s.ti_le_lech * 100.0, s.psnr_db, s.lech_lon_nhat);
    assert_eq!(s.ti_le_lech, 0.0);
    assert_eq!(s.so_diem_lech, 0);
    assert!(s.psnr_db.is_infinite() && s.psnr_db > 0.0);
    assert!(NguongAnh::default().dat(&s));
}

#[test]
fn lech_dung_mot_diem() {
    let (w, h) = (37u32, 23u32);
    let a = dai_mau(w, h);
    let mut b = a.clone();
    let i = (11 * w as usize + 5) * 4 + 1;
    b.dl[i] = b.dl[i].wrapping_add(100);
    let s = so_anh(&a, &b, 8).unwrap();
    let mong = 1.0 / (w * h) as f64;
    println!("lệch 1 điểm: tỉ lệ = {:.9} (mong 1/(W·H) = {:.9}), PSNR = {:.3} dB", s.ti_le_lech, mong, s.psnr_db);
    assert_eq!(s.so_diem_lech, 1);
    assert_eq!(s.ti_le_lech, mong);
    assert_eq!(s.lech_lon_nhat, 100);
    // lệch đúng bằng ngưỡng thì không tính
    let mut c = a.clone();
    c.dl[i] = a.dl[i].wrapping_add(8);
    assert_eq!(so_anh(&a, &c, 8).unwrap().so_diem_lech, 0);
}

#[test]
fn doi_mot_phan_tram_so_diem() {
    let (w, h) = (200u32, 150u32);
    let a = nhieu(w, h, 42);
    let mut b = a.clone();
    let n = (w * h) as usize;
    let can = n / 100;
    let mut da = vec![false; n];
    let mut s = 9u64;
    let mut dem = 0;
    while dem < can {
        let p = (splitmix64(&mut s) % n as u64) as usize;
        if !da[p] {
            da[p] = true;
            dem += 1;
            let k = p * 4 + (dem % 4);
            b.dl[k] ^= 0x80; // lệch 128 > 8
        }
    }
    let so = so_anh(&a, &b, 8).unwrap();
    println!("đổi 1 % điểm: tỉ lệ = {:.4} %, PSNR = {:.3} dB", so.ti_le_lech * 100.0, so.psnr_db);
    assert!((so.ti_le_lech * 100.0 - 1.0).abs() <= 0.01);
    assert!(!NguongAnh::default().dat(&so));
}

#[test]
fn khac_co_la_loi() {
    let e = so_anh(&nhieu(4, 4, 1), &nhieu(4, 5, 1), 8).unwrap_err();
    println!("khác cỡ: {e}");
    assert_eq!(e, LoiAnh::KhacCo { a: (4, 4), b: (4, 5) });
    let mut hong = nhieu(4, 4, 1);
    hong.dl.pop();
    assert!(matches!(so_anh(&hong, &hong, 8), Err(LoiAnh::SaiBatBien { .. })));
}

#[test]
fn psnr_dung_cong_thuc() {
    // lệch đều 1 trên mọi kênh RGB → MSE = 1 → PSNR = 20·log10(255) ≈ 48,13 dB
    let a = dai_mau(16, 16);
    let mut b = a.clone();
    for p in b.dl.as_chunks_mut::<4>().0 {
        for v in &mut p[..3] {
            *v = if *v < 255 { *v + 1 } else { *v - 1 };
        }
    }
    let s = so_anh(&a, &b, 8).unwrap();
    println!("lệch đều 1: PSNR = {:.4} dB", s.psnr_db);
    assert!((s.psnr_db - 20.0 * 255f64.log10()).abs() < 1e-9);
    assert_eq!(s.so_diem_lech, 0);
}
