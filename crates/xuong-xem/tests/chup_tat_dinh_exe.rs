//! KIEM-3.1: chạy THẬT `xuong-xem.exe` (bản debug do cargo dựng cho test) với bộ biến chụp tất định, cửa sổ ẩn, hai lần
//! → ảnh BMP phải trùng từng byte, đúng cỡ `XUONG_XEM_CO`; góc nhìn khác nhau thì ảnh khác nhau (biến `GOC` có tác dụng).
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn chay(goc: &str, ra: &Path) -> bool {
    let _ = std::fs::remove_file(ra);
    let mut con = Command::new(env!("CARGO_BIN_EXE_xuong-xem"))
        .env("XUONG_XEM_AN_CUA_SO", "1")
        .env("XUONG_XEM_AN_BANG", "1")
        .env("XUONG_XEM_DT", "1/60")
        .env("XUONG_XEM_GIAY", "0.25")
        .env("XUONG_XEM_GOC", goc)
        .env("XUONG_XEM_CO", "320x200")
        .env("XUONG_XEM_THOAT_SAU", "10k")
        .env("XUONG_XEM_CHUP", ra)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("không chạy được xuong-xem");
    let han = Instant::now() + Duration::from_secs(120);
    loop {
        match con.try_wait().unwrap() {
            Some(st) => return st.success() && ra.exists(),
            None if Instant::now() > han => {
                let _ = con.kill(); // chỉ tiến trình do test này mở
                panic!("xuong-xem chạy quá 120 s");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

fn tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("xuong_xem_tat_dinh_{}_{ten}.bmp", std::process::id()))
}

#[test]
fn hai_lan_chay_cung_bien_ra_anh_trung_tung_byte() {
    let (a, b, c) = (tam("a"), tam("b"), tam("c"));
    if !chay("truoc", &a) {
        return println!("BỎ QUA: không có GPU/ống dẫn hình (xuong-xem không chụp được)");
    }
    assert!(chay("truoc", &b), "lần 2 không ra ảnh");
    let (da, db) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    assert_eq!(&da[..2], b"BM");
    assert_eq!(u32::from_le_bytes(da[18..22].try_into().unwrap()), 320, "rộng ≠ XUONG_XEM_CO");
    assert_eq!(i32::from_le_bytes(da[22..26].try_into().unwrap()).unsigned_abs(), 200, "cao ≠ XUONG_XEM_CO");
    assert!(da == db, "hai lần chạy cùng biến ra ảnh khác nhau (không tất định)");
    assert!(chay("ben", &c));
    assert_ne!(da, std::fs::read(&c).unwrap(), "XUONG_XEM_GOC không đổi ảnh");
    for p in [a, b, c] {
        let _ = std::fs::remove_file(p);
    }
}

#[test]
fn goc_can_mat_chup_duoc_khac_goc_truoc_va_tat_dinh() {
    let (t, a, b) = (tam("ct"), tam("ca"), tam("cb"));
    if !chay("truoc", &t) {
        return println!("BỎ QUA: không có GPU/ống dẫn hình (xuong-xem không chụp được)");
    }
    assert!(chay("can_mat", &a) && chay("can_mat", &b), "XUONG_XEM_GOC=can_mat không ra ảnh");
    let da = std::fs::read(&a).unwrap();
    assert_eq!(da, std::fs::read(&b).unwrap(), "hai lần can_mat không trùng byte");
    assert_ne!(da, std::fs::read(&t).unwrap(), "can_mat giống hệt góc trước");
    if let Some(ra) = std::env::var_os("XUONG_XEM_GIU_ANH_CAN_MAT") {
        let _ = std::fs::copy(&a, ra); // chỉ để người kiểm xem ảnh
    }
    for p in [t, a, b] {
        let _ = std::fs::remove_file(p);
    }
}
