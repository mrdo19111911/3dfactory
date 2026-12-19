//! Biên dịch `tai_nguyen/xuong.rc` (biểu tượng + thông tin phiên bản của exe) bằng `rc.exe`, chỉ cho bin (X-3).
//! `rc.exe`: biến `XUONG_RC`, không có thì bản mới nhất trong `Windows Kits\10\bin\*\x64`. Không có ⇒ cảnh báo rồi dựng tiếp.
use std::path::{Path, PathBuf};
use std::process::Command;

fn tim_rc() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("XUONG_RC").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let goc = PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap_or_else(|| r"C:\Program Files (x86)".into()))
        .join(r"Windows Kits\10\bin");
    let mut cac: Vec<PathBuf> = std::fs::read_dir(goc).ok()?.flatten().map(|e| e.path().join(r"x64\rc.exe")).filter(|p| p.is_file()).collect();
    cac.sort(); // tên thư mục dạng 10.0.NNNNN.0 ⇒ bản mới nhất ở cuối (đủ dùng: cùng độ dài số)
    cac.pop()
}

fn main() {
    println!("cargo:rerun-if-env-changed=XUONG_RC");
    println!("cargo:rerun-if-changed=tai_nguyen/xuong.rc");
    println!("cargo:rerun-if-changed=tai_nguyen/xuong.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return; // chỉ Windows có rc.exe / tệp .res
    }
    let Some(rc) = tim_rc() else {
        println!("cargo:warning=không tìm thấy rc.exe (đặt XUONG_RC): exe sẽ thiếu biểu tượng tệp và thông tin phiên bản");
        return;
    };
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let so: Vec<&str> = ver.split(|c: char| !c.is_ascii_digit()).collect();
    let so = |i: usize| so.get(i).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let res = out.join("xuong.res");
    let tn = Path::new("tai_nguyen");
    let kq = Command::new(&rc)
        .args(["/nologo", "/d"]).arg(format!("XUONG_VER_MAJOR={}", so(0)))
        .arg("/d").arg(format!("XUONG_VER_MINOR={}", so(1)))
        .arg("/d").arg(format!("XUONG_VER_PATCH={}", so(2)))
        .arg("/d").arg(format!("XUONG_VER_STR=\"{ver}\""))
        .arg("/fo").arg(&res).arg(tn.join("xuong.rc"))
        .output();
    match kq {
        Ok(o) if o.status.success() => println!("cargo:rustc-link-arg-bins={}", res.display()),
        Ok(o) => println!("cargo:warning=rc.exe lỗi, bỏ tài nguyên exe: {}", String::from_utf8_lossy(&o.stdout).replace('\n', " ")),
        Err(e) => println!("cargo:warning=không chạy được rc.exe: {e}"),
    }
}
