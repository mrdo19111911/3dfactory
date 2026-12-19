//! Kiểm độc lập (đợt 11): `XUONG_XEM_CHUP=x.png` của `xuong-xem.exe` (debug, cửa sổ ẩn) → PNG thật.
//! Tôi tự kiểm chữ ký + CRC từng khối + IHDR + có IDAT/IEND (không dựa vào bộ đọc của tác giả), rồi đọc lại bằng `xuong_anh`
//! và so điểm ảnh với bản `.bmp` của CÙNG một lần chạy.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn chay(ra: &Path) -> Option<String> {
    for _ in 0..3 {
        let mut con = Command::new(env!("CARGO_BIN_EXE_xuong-xem"))
            .env("XUONG_XEM_AN_CUA_SO", "1")
            .env("XUONG_XEM_AN_BANG", "1")
            .env("XUONG_XEM_DT", "1/60")
            .env("XUONG_XEM_GIAY", "0.25")
            .env("XUONG_XEM_GOC", "truoc")
            .env("XUONG_XEM_CO", "320x200")
            .env("XUONG_XEM_THOAT_SAU", "10k")
            .env("XUONG_XEM_CHUP", ra)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("không chạy được xuong-xem");
        let han = Instant::now() + Duration::from_secs(45);
        while con.try_wait().unwrap().is_none() {
            if Instant::now() > han {
                let _ = con.kill(); // chỉ tiến trình do test này mở
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let o = con.wait_with_output().unwrap();
        if o.status.code().is_some() && ra.exists() || !o.stderr.is_empty() {
            return Some(String::from_utf8_lossy(&o.stderr).into_owned());
        }
    }
    None
}

fn tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("kiem11_xem_{}_{ten}", std::process::id()))
}

fn crc32(d: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in d {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// Duyệt khối PNG: kiểm CRC, trả (rộng, cao, độ sâu bit, kiểu màu, có IDAT, kết thúc bằng IEND).
fn soi_png(b: &[u8]) -> (u32, u32, u8, u8, bool, bool) {
    assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "sai chữ ký");
    let (mut i, mut ihdr, mut idat, mut iend) = (8, None, false, false);
    while i + 12 <= b.len() {
        let n = u32::from_be_bytes(b[i..i + 4].try_into().unwrap()) as usize;
        let kieu = &b[i + 4..i + 8];
        let dl = &b[i + 8..i + 8 + n];
        let crc = u32::from_be_bytes(b[i + 8 + n..i + 12 + n].try_into().unwrap());
        assert_eq!(crc, crc32(&b[i + 4..i + 8 + n]), "CRC sai ở khối {:?}", String::from_utf8_lossy(kieu));
        match kieu {
            b"IHDR" => ihdr = Some((u32::from_be_bytes(dl[0..4].try_into().unwrap()), u32::from_be_bytes(dl[4..8].try_into().unwrap()), dl[8], dl[9])),
            b"IDAT" => idat = true,
            b"IEND" => iend = true,
            _ => {}
        }
        i += 12 + n;
    }
    assert_eq!(i, b.len(), "dư byte sau khối cuối");
    let (w, h, bd, ct) = ihdr.expect("thiếu IHDR");
    (w, h, bd, ct, idat, iend)
}

#[test]
fn png_that_crc_dung_doc_lai_trung_bmp_va_hai_lan_trung_byte() {
    let (a, b, bmp) = (tam("a.png"), tam("b.png"), tam("c.bmp"));
    let _ = chay(&a);
    if !a.exists() {
        return println!("[dot11_xem] BỎ QUA: không có GPU/ống dẫn hình");
    }
    let _ = chay(&b);
    chay(&bmp).unwrap();
    let (da, db) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    let (w, h, bd, ct, idat, iend) = soi_png(&da);
    println!("[dot11_xem] PNG {w}x{h} bit {bd} màu {ct}, {} byte, IDAT {idat}, IEND {iend}", da.len());
    assert_eq!((w, h), (320, 200));
    assert!(idat && iend && bd == 8 && (ct == 2 || ct == 6), "IHDR lạ: bit {bd} kiểu {ct}");
    assert_eq!(da, db, "hai lần chụp không trùng byte");
    let pa = xuong_anh::tep::doc_tep(&a).expect("đọc lại PNG");
    let pb = xuong_anh::tep::doc_tep(&bmp).expect("đọc lại BMP");
    assert_eq!((pa.rong, pa.cao, pb.rong, pb.cao), (320, 200, 320, 200));
    let lech = pa.dl.iter().zip(&pb.dl).filter(|(x, y)| x != y).count();
    println!("[dot11_xem] byte RGBA khác giữa PNG và BMP cùng lần chạy: {lech}/{}", pa.dl.len());
    assert_eq!(lech, 0, "PNG và BMP của cùng cảnh phải trùng điểm ảnh");
    for p in [a, b, bmp] {
        let _ = std::fs::remove_file(p);
    }
}

#[test]
fn ppm_nhu_cu_va_duoi_la_ra_bmp_canh_kem_canh_bao() {
    let (p, l, tl) = (tam("d.ppm"), tam("e.jpg"), tam("f"));
    let _ = chay(&p);
    if !p.exists() {
        return println!("[dot11_xem] BỎ QUA: không có GPU/ống dẫn hình");
    }
    assert_eq!(&std::fs::read(&p).unwrap()[..2], b"P6");
    let loi = chay(&l).unwrap();
    assert!(!l.exists(), "không được ghi vào tệp đuôi lạ");
    let bmp = l.with_extension("bmp");
    assert_eq!(&std::fs::read(&bmp).unwrap()[..2], b"BM");
    assert!(loi.contains("CẢNH BÁO"), "thiếu cảnh báo: {loi}");
    let loi2 = chay(&tl).unwrap(); // không đuôi
    assert!(loi2.contains("CẢNH BÁO") && tl.with_extension("bmp").exists(), "{loi2}");
    for q in [p, bmp, tl.with_extension("bmp")] {
        let _ = std::fs::remove_file(q);
    }
}
