//! Checklist GIẢ thiếu ID → `doi-chieu` phải ra mã 1 (ép nhánh thất bại, không chỉ nhánh đạt); và JSON cổng không đạt
//! phải mang `stdout_cuoi` (panic của `cargo test` nằm ở stdout). Thư mục tạm riêng theo pid, không đụng dữ liệu thật.

use std::path::PathBuf;
use std::process::Command;

fn thu_muc_gia(ten: &str, checklist: &str, cong: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xuong_kiem_{ten}_{}", std::process::id()));
    std::fs::create_dir_all(d.join("ke_hoach")).unwrap();
    std::fs::create_dir_all(d.join("kiem/cong")).unwrap();
    std::fs::write(d.join("ke_hoach/CHECKLIST.md"), checklist).unwrap();
    std::fs::write(d.join("kiem/cong/g.toml"), cong).unwrap();
    d
}

fn chay(args: &[&str], goc: &PathBuf) -> (Option<i32>, String) {
    let r = Command::new(env!("CARGO_BIN_EXE_xuong-kiem")).args(args).arg("--goc").arg(goc).output().unwrap();
    (r.status.code(), String::from_utf8_lossy(&r.stdout).into_owned())
}

#[test]
fn checklist_gia_thieu_id_ra_ma_1() {
    let cl = "| ID | x |\n|---|---|\n| GIA-1 | a |\n| GIA-2 | b |\n";
    let d = thu_muc_gia("thieu_id", cl, "[[cong]]\nid = \"GIA-1\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n");
    for co in [&["doi-chieu", "--chi-cong"][..], &["doi-chieu"][..]] {
        let (ma, ra) = chay(co, &d);
        assert_eq!(ma, Some(1), "{co:?}: {ra}");
        assert!(ra.contains("THIẾU (1)") && ra.contains("GIA-2"), "{ra}");
    }
}

#[test]
fn json_cong_khong_dat_co_stdout_cuoi() {
    let cong = "[[cong]]\nid = \"GIA-1\"\nlenh = [\"cmd\", \"/C\", \"echo panic_o_stdout & exit 3\"]\ndoc = \"ma_thoat\"\n";
    let d = thu_muc_gia("stdout_cuoi", "| ID | x |\n|---|---|\n| GIA-1 | a |\n", cong);
    let (ma, ra) = chay(&["cong", "--json"], &d);
    assert_eq!(ma, Some(1), "{ra}");
    let v: serde_json::Value = serde_json::from_str(&ra).unwrap();
    assert!(v[0]["stdout_cuoi"].as_str().unwrap().contains("panic_o_stdout"), "{ra}");
    assert!(v[0]["stdout_cuoi"].as_str().unwrap().len() <= 4096);
}
