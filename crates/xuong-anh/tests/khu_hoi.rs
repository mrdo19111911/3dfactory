//! Ghi → đọc PNG/BMP/PPM trùng từng byte điểm ảnh; tương thích BMP của xuong-xem; đọc qua tệp.

use std::time::Instant;
use xuong_anh::bmp::{doc_bmp, doc_ppm, ghi_bmp, ghi_ppm};
use xuong_anh::gia::{ban_co, dai_mau, nhieu};
use xuong_anh::png::{doc_png, ghi_png, ra_rgba8, thanh_png, CHU_KY_PNG};
use xuong_anh::tep::{doc_tep, ghi_tep};
use xuong_kieu::vat_lieu::AnhRgba8;

fn mau() -> Vec<AnhRgba8> {
    vec![nhieu(1, 1, 5), nhieu(13, 7, 6), dai_mau(64, 33), ban_co(30, 31, 4)]
}

#[test]
fn png_khu_hoi_trung_byte() {
    for a in mau() {
        let b = ghi_png(&a).unwrap();
        assert_eq!(b[..8], CHU_KY_PNG);
        let c = doc_png(&b).unwrap();
        println!("PNG {}×{}: {} byte, trùng = {}", a.rong, a.cao, b.len(), c == a);
        assert_eq!(c, a);
    }
    let mut tt = dai_mau(8, 8);
    tt.srgb = false;
    assert_eq!(doc_png(&ghi_png(&tt).unwrap()).unwrap(), tt, "cờ srgb=false giữ qua PNG");
    let a = nhieu(5, 5, 1);
    assert_eq!(ra_rgba8(&thanh_png(&a).unwrap()).unwrap(), a);
}

#[test]
fn bmp_khu_hoi_trung_byte() {
    for a in mau() {
        let c32 = doc_bmp(&ghi_bmp(&a, 32).unwrap()).unwrap();
        assert_eq!(c32, a, "BMP 32 giữ alpha");
        let mut duc = a.clone();
        duc.dl.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        assert_eq!(doc_bmp(&ghi_bmp(&duc, 24).unwrap()).unwrap(), duc);
        let p = doc_ppm(&ghi_ppm(&a).unwrap()).unwrap();
        assert_eq!(p, duc, "PPM bỏ alpha");
        println!("BMP32/BMP24/PPM {}×{}: trùng", a.rong, a.cao);
    }
}

/// Bản chép nguyên văn hàm `bmp` của `xuong-xem/src/ve/chup.rs` (chỉ để đối chiếu).
fn bmp_xem(rong: u32, cao: u32, rgb: &[u8]) -> Vec<u8> {
    let dong = (rong as usize * 3).div_ceil(4) * 4;
    let co = 54 + dong * cao as usize;
    let mut ra = Vec::with_capacity(co);
    ra.extend_from_slice(b"BM");
    ra.extend_from_slice(&(co as u32).to_le_bytes());
    ra.extend_from_slice(&[0; 4]);
    ra.extend_from_slice(&54u32.to_le_bytes());
    ra.extend_from_slice(&40u32.to_le_bytes());
    ra.extend_from_slice(&(rong as i32).to_le_bytes());
    ra.extend_from_slice(&(cao as i32).to_le_bytes());
    ra.extend_from_slice(&1u16.to_le_bytes());
    ra.extend_from_slice(&24u16.to_le_bytes());
    ra.extend_from_slice(&[0; 4]);
    ra.extend_from_slice(&((dong * cao as usize) as u32).to_le_bytes());
    ra.extend_from_slice(&[0x13, 0x0B, 0, 0, 0x13, 0x0B, 0, 0]);
    ra.extend_from_slice(&[0; 8]);
    for y in (0..cao as usize).rev() {
        let d = &rgb[y * rong as usize * 3..(y + 1) * rong as usize * 3];
        ra.extend(d.as_chunks::<3>().0.iter().flat_map(|p| [p[2], p[1], p[0]]));
        ra.resize(ra.len() + dong - rong as usize * 3, 0);
    }
    ra
}

#[test]
fn doc_duoc_bmp_cua_xuong_xem() {
    let mut a = nhieu(7, 5, 11);
    a.dl.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
    let rgb: Vec<u8> = a.dl.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    let xem = bmp_xem(7, 5, &rgb);
    assert_eq!(doc_bmp(&xem).unwrap(), a);
    assert_eq!(ghi_bmp(&a, 24).unwrap(), xem, "BMP 24 ghi giống hệt xuong-xem");
}

#[test]
fn qua_tep_tam() {
    let goc = std::env::temp_dir().join(format!("xuong_anh_thu_{}", std::process::id()));
    let a = nhieu(9, 6, 2);
    for duoi in ["png", "BMP", "ppm"] {
        let p = goc.with_extension(duoi);
        ghi_tep(&p, &a).unwrap();
        let c = doc_tep(&p).unwrap();
        std::fs::remove_file(&p).unwrap();
        let mong = if duoi == "png" || duoi == "BMP" { a.clone() } else {
            let mut d = a.clone();
            d.dl.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
            d
        };
        assert_eq!(c, mong, "đuôi {duoi}");
    }
    assert!(ghi_tep(&goc.with_extension("jpg"), &a).is_err());
}

/// Debug đo được ~6 s (< 10 s) nên không cần `#[ignore]`.
#[test]
fn anh_2048_khu_hoi() {
    let a = nhieu(2048, 2048, 77);
    let t = Instant::now();
    let b = ghi_png(&a).unwrap();
    let t_ghi = t.elapsed();
    let c = doc_png(&b).unwrap();
    let t_png = t.elapsed();
    assert_eq!(c, a);
    let t2 = Instant::now();
    assert_eq!(doc_bmp(&ghi_bmp(&a, 32).unwrap()).unwrap(), a);
    println!(
        "2048²: PNG {} byte, ghi {:.3} s, ghi+đọc {:.3} s; BMP32 ghi+đọc {:.3} s",
        b.len(), t_ghi.as_secs_f64(), t_png.as_secs_f64(), t2.elapsed().as_secs_f64()
    );
}
