//! Chạy THẬT `xuong-xem.exe` (debug, cửa sổ ẩn) với `XUONG_XEM_CHUP=*.png`: tệp phải là PNG thật (chữ ký + đọc lại được),
//! hai lần chạy trùng byte; đuôi lạ → cảnh báo + `.bmp` cạnh đó, không ghi BMP vào tệp đuôi lạ.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn chay(ra: &Path) -> Option<String> {
    let mut con = Command::new(env!("CARGO_BIN_EXE_xuong-xem"))
        .env("XUONG_XEM_AN_CUA_SO", "1")
        .env("XUONG_XEM_AN_BANG", "1")
        .env("XUONG_XEM_DT", "1/60")
        .env("XUONG_XEM_GIAY", "0.25")
        .env("XUONG_XEM_GOC", "truoc")
        .env("XUONG_XEM_CO", "320x200")
        .env("XUONG_XEM_THOAT_SAU", "10k")
        .env("XUONG_XEM_CHUP", ra)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("không chạy được xuong-xem");
    let han = Instant::now() + Duration::from_secs(120);
    loop {
        if con.try_wait().unwrap().is_some() {
            let mut loi = String::new();
            std::io::Read::read_to_string(con.stderr.as_mut().unwrap(), &mut loi).unwrap();
            return Some(loi);
        }
        if Instant::now() > han {
            let _ = con.kill(); // chỉ tiến trình do test này mở
            panic!("xuong-xem chạy quá 120 s");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("xuong_xem_png_{}_{ten}", std::process::id()))
}

#[test]
fn png_that_doc_lai_duoc_va_tat_dinh_duoi_la_ra_bmp_canh() {
    let (a, b, c) = (tam("a.png"), tam("b.png"), tam("c.jpg"));
    let _ = chay(&a);
    if !a.exists() {
        return println!("BỎ QUA: không có GPU/ống dẫn hình");
    }
    chay(&b);
    let (da, db) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    assert_eq!(&da[..8], b"\x89PNG\r\n\x1a\n", "không phải chữ ký PNG");
    assert_eq!(da, db, "hai lần chạy không trùng byte");
    let anh = xuong_anh::tep::doc_tep(&a).expect("PNG phải đọc lại được");
    assert_eq!((anh.rong, anh.cao), (320, 200));
    let loi = chay(&c).unwrap();
    assert!(!c.exists(), "không được ghi BMP vào tệp đuôi lạ");
    let bmp = c.with_extension("bmp");
    assert_eq!(&std::fs::read(&bmp).unwrap()[..2], b"BM");
    assert!(loi.contains("CẢNH BÁO"), "thiếu cảnh báo: {loi}");
    for p in [a, b, bmp] {
        let _ = std::fs::remove_file(p);
    }
}
