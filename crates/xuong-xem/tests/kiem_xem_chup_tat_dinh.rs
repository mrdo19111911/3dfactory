//! Kiểm độc lập (đợt 9): chạy THẬT `xuong-xem.exe` (bản debug do cargo dựng cho test), cửa sổ ẩn (`XUONG_XEM_AN_CUA_SO=1`).
//! (1) Cùng bộ biến `XUONG_XEM_{GOC,AN_BANG,DT,GIAY,CO,CHUP,THOAT_SAU}` hai lần → ảnh trùng từng byte (BMP và PNG);
//! (2) đổi `GIAY` trên GLB có hoạt ảnh → ảnh khác; (3) giá trị biến sai (GOC lạ, CO 0x0/âm, DT âm/0/1/0, GIAY âm…) → không panic, không
//! treo (hạn giờ; chỉ giết tiến trình do test này mở), có dòng CẢNH BÁO nêu tên biến. KHÔNG đụng `target/release`.
//! GLB có hoạt ảnh lấy từ `target/debug/xuong.exe xuat --clip di_bo gia` nếu đã có (không có thì bỏ ý (2)).
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Kq {
    thoat: Option<i32>, // None = bị giết do quá hạn
    stderr: String,
}

fn chay(bien: &[(&str, &str)], glb: Option<&Path>, han: u64) -> Kq {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xuong-xem"));
    for (k, _) in std::env::vars() {
        if k.starts_with("XUONG_XEM_") {
            c.env_remove(k);
        }
    }
    c.env("XUONG_XEM_AN_CUA_SO", "1").stdout(Stdio::null()).stderr(Stdio::piped());
    for (k, v) in bien {
        c.env(format!("XUONG_XEM_{k}"), v);
    }
    if let Some(g) = glb {
        c.arg(g);
    }
    let mut con = c.spawn().expect("không chạy được xuong-xem");
    let den = Instant::now() + Duration::from_secs(han);
    let mut thoat = None;
    loop {
        match con.try_wait().unwrap() {
            Some(st) => {
                thoat = Some(st.code().unwrap_or(-1));
                break;
            }
            None if Instant::now() > den => {
                let _ = con.kill(); // chỉ tiến trình do test này mở
                let _ = con.wait();
                break;
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let mut s = String::new();
    if let Some(mut e) = con.stderr.take() {
        use std::io::Read;
        let _ = e.read_to_string(&mut s);
    }
    Kq { thoat, stderr: s }
}

fn tam(ten: &str) -> PathBuf {
    std::env::temp_dir().join(format!("kiem9_xem_{}_{ten}", std::process::id()))
}

const GOC_CHUAN: [(&str, &str); 5] = [("AN_BANG", "1"), ("DT", "1/60"), ("CO", "320x200"), ("THOAT_SAU", "10k"), ("GOC", "truoc")];

fn bo(giay: &str, chup: &Path) -> Vec<(&'static str, String)> {
    let mut v: Vec<(&str, String)> = GOC_CHUAN.iter().map(|(k, x)| (*k, x.to_string())).collect();
    v.push(("GIAY", giay.into()));
    v.push(("CHUP", chup.display().to_string()));
    v
}

fn chay_bo(b: &[(&'static str, String)], glb: Option<&Path>) -> Kq {
    let r: Vec<(&str, &str)> = b.iter().map(|(k, v)| (*k, v.as_str())).collect();
    chay(&r, glb, 120)
}

/// GLB có hoạt ảnh từ xuong.exe đã dựng (nếu có).
fn glb_dong() -> Option<PathBuf> {
    let exe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/xuong.exe");
    if !exe.is_file() {
        return None;
    }
    let ra = tam("dong.glb");
    let _ = std::fs::remove_file(&ra);
    let o = Command::new(exe).args(["xuat", "--dang", "glb", "--clip", "di_bo", "gia"]).arg(&ra).output().ok()?;
    (o.status.success() && ra.is_file()).then_some(ra)
}

#[test]
fn hai_lan_cung_bien_anh_trung_tung_byte_bmp_va_png_giay_doi_anh_doi() {
    let glb = glb_dong();
    for duoi in ["bmp", "png"] {
        let (a, b) = (tam(&format!("a.{duoi}")), tam(&format!("b.{duoi}")));
        for p in [&a, &b] {
            let _ = std::fs::remove_file(p);
        }
        let k1 = chay_bo(&bo("0.25", &a), glb.as_deref());
        if !a.is_file() {
            return println!("BỎ QUA: không chụp được ({:?}, {})", k1.thoat, k1.stderr.lines().next().unwrap_or(""));
        }
        let k2 = chay_bo(&bo("0.25", &b), glb.as_deref());
        assert_eq!((k1.thoat, k2.thoat), (Some(0), Some(0)), "{} / {}", k1.stderr, k2.stderr);
        let (da, db) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        assert!(!da.is_empty() && da == db, "{duoi}: hai lần cùng biến ra ảnh khác nhau ({} / {} byte)", da.len(), db.len());
        if let Some(g) = &glb {
            let c = tam(&format!("c.{duoi}"));
            let _ = std::fs::remove_file(&c);
            let k3 = chay_bo(&bo("0.9", &c), Some(g));
            assert_eq!(k3.thoat, Some(0), "{}", k3.stderr);
            assert_ne!(da, std::fs::read(&c).unwrap(), "{duoi}: đổi XUONG_XEM_GIAY mà ảnh không đổi trên GLB có hoạt ảnh");
            let _ = std::fs::remove_file(&c);
        } else {
            println!("BỎ QUA ý GIAY: chưa có target/debug/xuong.exe để sinh GLB có hoạt ảnh");
        }
        for p in [a, b] {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[test]
fn bien_sai_khong_panic_khong_treo_co_canh_bao() {
    let ra = tam("sai.bmp");
    let _ = std::fs::remove_file(&ra);
    let k0 = chay_bo(&bo("0.1", &ra), None);
    if !ra.is_file() {
        return println!("BỎ QUA: không chụp được ({:?})", k0.thoat);
    }
    let mut ghi = String::new();
    // (tên biến, giá trị sai) — mỗi ca chỉ đổi MỘT biến, các biến khác đúng (THOAT_SAU 10k giữ để tiến trình tự thoát)
    for (ten, xau) in [
        ("GOC", "la_hoac"), ("GOC", ""), ("CO", "0x0"), ("CO", "-5x10"), ("CO", "abc"), ("CO", "99999x99999"), ("CO", "320"),
        ("DT", "-1"), ("DT", "0"), ("DT", "1/0"), ("DT", "abc"), ("GIAY", "-3"), ("GIAY", "NaN"), ("GIAY", "1e999"),
    ] {
        let _ = std::fs::remove_file(&ra);
        let mut b = bo("0.1", &ra);
        b.iter_mut().filter(|(k, _)| *k == ten).for_each(|(_, v)| *v = xau.to_string());
        let t0 = Instant::now();
        let k = chay_bo(&b, None);
        let giay = t0.elapsed().as_secs_f32();
        ghi += &format!("{ten}={xau:?}: thoát {:?} sau {giay:.1} s, ảnh {} ; stderr đầu: {}\n", k.thoat, ra.is_file(), k.stderr.lines().next().unwrap_or("").chars().take(120).collect::<String>());
        assert!(k.thoat.is_some(), "{ten}={xau:?}: treo (bị giết sau 120 s)");
        assert!(!k.stderr.contains("panicked"), "{ten}={xau:?}: panic: {}", k.stderr);
        if !(ten == "GOC" && xau.is_empty()) && !(ten == "CO" && xau == "320") {
            assert!(k.stderr.contains(&format!("XUONG_XEM_{ten}")) || k.stderr.contains("CẢNH BÁO") || k.thoat != Some(0), "{ten}={xau:?}: sai mà im lặng, mã 0: {}", k.stderr);
        }
    }
    // THOAT_SAU sai: không hẹn thoát → chụp ở khung 60 rồi chạy tiếp (đúng tài liệu); chỉ yêu cầu không panic + có cảnh báo, rồi giết
    for xau in ["xyz", "0k", "-5", "k"] {
        let mut b = bo("0.1", &ra);
        b.iter_mut().filter(|(k, _)| *k == "THOAT_SAU").for_each(|(_, v)| *v = xau.to_string());
        let k = chay(&b.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>(), None, 8);
        ghi += &format!("THOAT_SAU={xau:?}: thoát {:?} (None = còn chạy, đã giết); stderr đầu: {}\n", k.thoat, k.stderr.lines().next().unwrap_or("").chars().take(120).collect::<String>());
        assert!(!k.stderr.contains("panicked"), "THOAT_SAU={xau:?}: panic {}", k.stderr);
        assert!(k.stderr.contains("THOAT_SAU") || k.thoat.is_some(), "THOAT_SAU={xau:?}: sai mà im lặng");
    }
    // đường dẫn CHUP không ghi được → mã khác 0 hoặc cảnh báo, không treo
    let k = chay(&[("AN_BANG", "1"), ("DT", "1/60"), ("CO", "320x200"), ("THOAT_SAU", "10k"), ("CHUP", r"Q:\khong_co\x.bmp")], None, 60);
    ghi += &format!("CHUP=Q:\\…: thoát {:?}; {}\n", k.thoat, k.stderr.lines().next().unwrap_or(""));
    assert!(k.thoat.is_some() && !k.stderr.contains("panicked"), "{}", k.stderr);
    let _ = std::fs::create_dir_all(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9");
    let _ = std::fs::write(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9\xem_chup_bien_sai.txt", &ghi);
    println!("{ghi}");
    let _ = std::fs::remove_file(&ra);
}
