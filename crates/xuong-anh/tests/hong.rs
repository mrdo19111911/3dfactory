//! Tệp hỏng/cắt cụt → Err, không panic.

use xuong_anh::bmp::{doc_bmp, doc_ppm, ghi_bmp, ghi_ppm};
use xuong_anh::gia::{nhieu, splitmix64};
use xuong_anh::png::{doc_png, ghi_png};
use xuong_anh::tep::doc_tep;

type Doc = fn(&[u8]) -> Result<xuong_kieu::vat_lieu::AnhRgba8, xuong_anh::kieu::LoiAnh>;

#[test]
fn cat_cut_moi_cho_deu_loi() {
    let a = nhieu(17, 9, 4);
    let bo: [(&str, Vec<u8>, Doc); 4] = [
        ("png", ghi_png(&a).unwrap(), doc_png),
        ("bmp24", ghi_bmp(&a, 24).unwrap(), doc_bmp),
        ("bmp32", ghi_bmp(&a, 32).unwrap(), doc_bmp),
        ("ppm", ghi_ppm(&a).unwrap(), doc_ppm),
    ];
    for (ten, b, doc) in bo {
        let mut so_loi = 0;
        for n in 0..b.len() {
            let r = std::panic::catch_unwind(|| doc(&b[..n])).expect("không được panic");
            assert!(r.is_err(), "{ten} cắt còn {n} byte phải lỗi");
            so_loi += 1;
        }
        println!("{ten}: {} lần cắt cụt → {so_loi} Err, 0 panic", b.len());
        assert!(doc(&b).is_ok());
    }
}

#[test]
fn byte_rac_khong_panic() {
    let a = nhieu(8, 8, 1);
    let mau: [(Vec<u8>, Doc); 3] =
        [(ghi_png(&a).unwrap(), doc_png), (ghi_bmp(&a, 32).unwrap(), doc_bmp), (ghi_ppm(&a).unwrap(), doc_ppm)];
    let mut s = 1u64;
    let mut dem = 0;
    for (b, doc) in mau {
        for _ in 0..400 {
            let mut c = b.clone();
            for _ in 0..1 + splitmix64(&mut s) % 4 {
                let i = (splitmix64(&mut s) % c.len() as u64) as usize;
                c[i] = splitmix64(&mut s) as u8;
            }
            let _ = std::panic::catch_unwind(|| doc(&c)).expect("không được panic");
            dem += 1;
        }
        assert!(doc(b"").is_err());
        assert!(doc(&[0u8; 64]).is_err());
    }
    println!("byte rác: {dem} tệp hỏng ngẫu nhiên, 0 panic");
}

#[test]
fn dau_khong_ho_tro_va_tep_thieu() {
    // BMP 8 bit, BMP cỡ khổng lồ khai gian, PPM maxval 65535
    let mut b = ghi_bmp(&nhieu(4, 4, 1), 24).unwrap();
    b[28] = 8;
    let e = doc_bmp(&b).unwrap_err();
    println!("BMP 8 bit: {e}");
    let mut k = ghi_bmp(&nhieu(4, 4, 1), 24).unwrap();
    k[18..22].copy_from_slice(&i32::MAX.to_le_bytes());
    k[22..26].copy_from_slice(&i32::MAX.to_le_bytes());
    assert!(doc_bmp(&k).is_err());
    assert!(doc_ppm(b"P6\n2 2\n65535\n12345678").is_err());
    assert!(doc_ppm(b"P6\n99999999999 99999999999\n255\n").is_err());
    assert!(doc_tep(std::path::Path::new("khong_co_tep_nay_xuong_anh.png")).is_err());
}

/// CRC32 (đa thức 0xEDB88320) như đặc tả PNG, tính trên kiểu khối + dữ liệu.
fn crc32(b: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn khoi_png(ra: &mut Vec<u8>, kieu: &[u8; 4], dl: &[u8]) {
    ra.extend_from_slice(&(dl.len() as u32).to_be_bytes());
    let dau = ra.len();
    ra.extend_from_slice(kieu);
    ra.extend_from_slice(dl);
    let crc = crc32(&ra[dau..]);
    ra.extend_from_slice(&crc.to_be_bytes());
}

/// PNG tí hon khai `rong`×`cao` RGBA8: IHDR + IDAT rỗng + IEND, CRC đúng.
fn png_khai_co(rong: u32, cao: u32) -> Vec<u8> {
    let mut ra = xuong_anh::png::CHU_KY_PNG.to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&rong.to_be_bytes());
    ihdr.extend_from_slice(&cao.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bit, RGBA, deflate, lọc chuẩn, không interlace
    khoi_png(&mut ra, b"IHDR", &ihdr);
    khoi_png(&mut ra, b"IDAT", &[]);
    khoi_png(&mut ra, b"IEND", &[]);
    ra
}

#[test]
fn png_khai_co_khong_lo_bi_tu_choi_nhanh() {
    let t = std::time::Instant::now();
    // 100000×100000 RGBA = 40 GB bộ đệm nếu cấp phát mù → phải Err trước khi cấp phát
    for (rong, cao) in [(100_000, 100_000), (1 << 31, 1), (20_000, 20_000)] {
        let b = png_khai_co(rong, cao);
        let e = doc_png(&b).expect_err("PNG khai cỡ khổng lồ phải Err");
        println!("PNG {} byte khai {rong}×{cao}: {e}", b.len());
    }
    // dưới trần điểm nhưng vượt tỉ lệ nén deflate 1032:1 (4000² RGBA ≈ 64 MB từ ~57 byte)
    let e = doc_png(&png_khai_co(4000, 4000)).expect_err("vượt tỉ lệ nén phải Err");
    println!("PNG 4000×4000: {e}");
    // cỡ nhỏ hợp lệ thì vẫn chạy tới bước giải mã (IDAT rỗng → Err của bộ giải mã, không phải chặn cỡ)
    assert!(doc_png(&png_khai_co(2, 2)).is_err());
    let ms = t.elapsed().as_millis();
    println!("thời gian: {ms} ms");
    assert!(ms < 1000, "phải từ chối nhanh, mất {ms} ms");
}

#[test]
fn ppm_so_qua_dai_la_loi() {
    // 11 chữ số: trước đây bị cắt còn 10 rồi đọc "1" thành cao
    assert!(doc_ppm(b"P6\n12345678901 5\n255\n").is_err());
    assert!(doc_ppm(b"P6\n1 1\n00000000255\nabc").is_err());
    // đúng 10 chữ số (có số 0 đầu) vẫn đọc được
    let a = doc_ppm(b"P6\n0000000001 0000000001\n255\nabc").expect("10 chữ số hợp lệ");
    assert_eq!((a.rong, a.cao, a.dl.as_slice()), (1, 1, &b"abc\xff"[..]));
}
