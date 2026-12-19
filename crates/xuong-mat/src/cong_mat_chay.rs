//! Cổng MAT-10.1: chạy test thật theo CRATE (một lệnh `cargo test -p <crate> --test a --test b --no-fail-fast -- --nocapture`)
//! rồi tách kết quả từng file test theo dòng `Running tests\x.rs` + `test result:`; đọc số đo từ dòng `DO <khoa>=<số> [don_vi]`
//! (khoá ASCII) mà test in ra. Chạy gộp theo crate để build một lần (nhanh hơn nhiều so với từng test riêng).

use std::process::Command;

use crate::cong_mat::SoDo;

/// Quy ước dòng số đo: `DO <khoa>=<số> [don_vi]`, vd `DO b1_moi_cam_mm=0.000 mm`. Dòng khác → None.
pub fn doc_dong_do(dong: &str) -> Option<SoDo> {
    let r = dong.trim().strip_prefix("DO ")?;
    let (khoa, vl) = r.split_once('=')?;
    let khoa = khoa.trim();
    if khoa.is_empty() || !khoa.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
        return None;
    }
    let vl = vl.trim();
    let (so, don_vi) = vl.split_once(char::is_whitespace).map_or((vl, ""), |(a, b)| (a, b.trim()));
    Some(SoDo { khoa: khoa.to_string(), so: so.parse().ok()?, don_vi: don_vi.to_string() })
}

/// Kết quả một file test (một binary).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KqFile {
    pub ten: String,
    pub qua: u32,
    pub hong: u32,
    pub bo_qua: u32,
    /// Đã thấy dòng `test result:` (không thấy = binary sập giữa chừng).
    pub co_ket_qua: bool,
    pub ten_hong: Vec<String>,
    pub so_do: Vec<SoDo>,
}

fn ten_file(dong: &str) -> String {
    let duong = dong.trim().trim_start_matches("Running").split_whitespace().next().unwrap_or("");
    let p: Vec<&str> = duong.split(['\\', '/']).collect();
    let mut stem = p.last().copied().unwrap_or("").trim_end_matches(".rs");
    if stem == "main" && p.len() >= 2 {
        stem = p[p.len() - 2];
    }
    stem.to_string()
}

fn cong_ket_qua(k: &mut KqFile, r: &str) {
    k.co_ket_qua = true;
    for phan in r.split(';') {
        let phan = phan.trim().trim_start_matches("ok.").trim_start_matches("FAILED.").trim();
        let n = |t: &str| phan.strip_suffix(t).and_then(|x| x.trim().parse::<u32>().ok()).unwrap_or(0);
        k.qua += n(" passed");
        k.hong += n(" failed");
        k.bo_qua += n(" ignored");
    }
}

/// Tách đầu ra gộp (stdout + stderr) của một lệnh cargo test thành kết quả từng file test.
pub fn tach_dau_ra(dau_ra: &str) -> Vec<KqFile> {
    let mut v: Vec<KqFile> = Vec::new();
    let mut trong_loi = false;
    for dong in dau_ra.lines() {
        let t = dong.trim();
        if t.starts_with("Running ") {
            v.push(KqFile { ten: ten_file(t), ..Default::default() });
            continue;
        }
        let Some(k) = v.last_mut() else { continue };
        if let Some(r) = t.strip_prefix("test result:") {
            cong_ket_qua(k, r);
            trong_loi = false;
        } else if t == "failures:" {
            trong_loi = true;
        } else if trong_loi && dong.starts_with("    ") {
            k.ten_hong.push(t.to_string());
        } else {
            trong_loi = false;
            // Với --nocapture dòng số đo có thể dính sau `test ten ... `.
            if let Some(d) = doc_dong_do(dong.rsplit("... ").next().unwrap_or(dong)) {
                k.so_do.push(d);
            }
        }
    }
    v
}

/// Vỏ chạy một dòng lệnh (có `2>&1`). Windows: `cmd /C "<dong>"` với `raw_arg` để cmd không bị thêm dấu `\"`.
#[cfg(windows)]
fn lenh_gop(dong: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("cmd");
    c.arg("/C").raw_arg(format!("\"{dong}\""));
    c
}

#[cfg(not(windows))]
fn lenh_gop(dong: &str) -> Command {
    let mut c = Command::new("sh");
    c.args(["-c", dong]);
    c
}

/// Chạy `cargo test` gộp cho một crate; trả về (đầu ra gộp stdout+stderr, thoát được 0?). Lỗi khởi chạy → Err.
pub fn chay_crate(goi: &str, tests: &[&str], release: bool) -> Result<(String, bool), String> {
    chay_cargo(goi, tests, release, "")
}

/// Như `chay_crate` nhưng chạy riêng các test `#[ignore]` theo bộ lọc tên (1 luồng để gán số đo `DO` đúng test).
pub fn chay_crate_ignored(goi: &str, tests: &[&str], loc: &[&str], release: bool) -> Result<(String, bool), String> {
    chay_cargo(goi, tests, release, &format!(" --ignored --test-threads=1 {}", loc.join(" ")))
}

fn chay_cargo(goi: &str, tests: &[&str], release: bool, sau: &str) -> Result<(String, bool), String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut dong = format!("\"{cargo}\" test -p {goi} --offline --no-fail-fast");
    if release {
        dong += " --release";
    }
    for t in tests {
        dong += &format!(" --test {t}");
    }
    dong += &format!(" -- --nocapture{sau} 2>&1");
    let o = lenh_gop(&dong).output().map_err(|e| format!("không chạy được cargo: {e}"))?;
    Ok((String::from_utf8_lossy(&o.stdout).into_owned(), o.status.success()))
}

/// Kết quả một test riêng lẻ (dùng cho khối TỒN): `xanh` None = chưa thấy ok/FAILED.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KqTest {
    pub file: String,
    pub ten: String,
    pub xanh: Option<bool>,
    pub so_do: Vec<SoDo>,
}

/// Tách từng test từ đầu ra chạy 1 luồng (`--test-threads=1 --nocapture`): dòng `test <ten> ... <rest>`,
/// các dòng `DO` sau đó thuộc test đó, đến khi gặp `ok`/`FAILED`/`ignored`.
pub fn tach_test(dau_ra: &str) -> Vec<KqTest> {
    let mut v: Vec<KqTest> = Vec::new();
    let (mut file, mut mo) = (String::new(), false);
    for dong in dau_ra.lines() {
        let t = dong.trim();
        if t.starts_with("Running ") {
            file = ten_file(t);
            mo = false;
            continue;
        }
        let mut phan = t;
        if let Some(r) = t.strip_prefix("test ").filter(|r| r.contains(" ... ")) {
            let (ten, sau) = r.split_once(" ... ").unwrap_or((r, ""));
            v.push(KqTest { file: file.clone(), ten: ten.trim().to_string(), ..Default::default() });
            (mo, phan) = (true, sau.trim());
        }
        let Some(k) = v.last_mut().filter(|_| mo) else { continue };
        if let Some(d) = doc_dong_do(phan) {
            k.so_do.push(d);
        } else if matches!(phan, "ok" | "FAILED") || phan.starts_with("ok,") {
            k.xanh = Some(phan != "FAILED");
            mo = false;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_dong_do_cac_dang() {
        let d = doc_dong_do("DO b1_moi_cam_mm=0.000 mm").unwrap();
        assert_eq!((d.khoa.as_str(), d.so, d.don_vi.as_str()), ("b1_moi_cam_mm", 0.0, "mm"));
        let d = doc_dong_do("  DO n_nut_lai=52").unwrap();
        assert_eq!((d.so, d.don_vi.as_str()), (52.0, ""));
        assert_eq!(doc_dong_do("DO x=1.5e-3 cap").unwrap().so, 1.5e-3);
        assert!(doc_dong_do("DO =3").is_none() && doc_dong_do("DO ten có dấu=3").is_none());
        assert!(doc_dong_do("DO x=abc").is_none() && doc_dong_do("thường").is_none() && doc_dong_do("DOx=1").is_none());
    }

    #[test]
    fn tach_dau_ra_gia() {
        let s = "   Compiling x\n     Running tests\\a.rs (target\\release\\deps\\a-1.exe)\nrunning 2 tests\ntest t1 ... DO k1=1.5 mm\nDO k2=2 ms\nok\ntest t2 ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored\n     Running tests\\b.rs (x)\ntest u ... FAILED\nfailures:\n    u\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
        let v = tach_dau_ra(s);
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].ten.as_str(), v[0].qua, v[0].hong, v[0].so_do.len()), ("a", 2, 0, 2));
        assert_eq!(v[0].so_do[0].khoa, "k1");
        assert_eq!((v[1].ten.as_str(), v[1].hong, v[1].ten_hong.clone()), ("b", 1, vec!["u".to_string()]));
    }

    #[test]
    fn tach_test_rieng_le() {
        let s = "     Running tests\\m.rs (x)\nrunning 2 tests\ntest a ... DO k1=1.5 mm\nDO k2=2\nok\ntest b ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed\n     Running tests\\n.rs (y)\nrunning 0 tests\n";
        let v = tach_test(s);
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].file.as_str(), v[0].ten.as_str(), v[0].xanh, v[0].so_do.len()), ("m", "a", Some(true), 2));
        assert_eq!((v[1].ten.as_str(), v[1].xanh, v[1].so_do.len()), ("b", Some(false), 0));
        assert!(tach_test("running 0 tests\n").is_empty());
    }
}
