//! Lệnh `xuong kiem <lệnh> ...` (GD-9.1): chuyển nguyên cho `xuong_kiem::lenh::chay` (cùng mã thoát: 0 đạt, 1 trượt,
//! 2 sai tham số). Chỉ thêm một việc: tự tìm thư mục gốc `xuong/` (chỗ có `kiem/cong`) nếu người dùng không chỉ rõ
//! bằng `--goc` hay biến `XUONG_GOC`, để gõ được từ thư mục con của `xuong/` hoặc từ chỗ đặt file chạy.

use std::path::{Path, PathBuf};

/// Đi ngược từ `tu` tìm thư mục có `kiem/cong`.
pub fn tim_goc(tu: &Path) -> Option<PathBuf> {
    tu.ancestors().find(|d| d.join("kiem").join("cong").is_dir()).map(Path::to_path_buf)
}

/// Danh sách đối số đưa cho xuong-kiem: thêm `--goc <thư mục tìm được>` khi chưa có `--goc` và chưa đặt `XUONG_GOC`.
pub fn them_goc(args: &[String], moi_truong: Option<&str>, hien_tai: &Path, thu_muc_exe: Option<&Path>) -> Vec<String> {
    let mut ra = args.to_vec();
    let co_goc = args.iter().any(|a| a == "--goc");
    if co_goc || moi_truong.is_some_and(|s| !s.is_empty()) {
        return ra;
    }
    if let Some(g) = tim_goc(hien_tai).or_else(|| thu_muc_exe.and_then(tim_goc)) {
        ra.push("--goc".into());
        ra.push(g.display().to_string());
    }
    ra
}

/// Chạy; trả mã thoát của xuong-kiem.
pub fn chay(args: &[String]) -> i32 {
    let hien_tai = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let exe = std::env::current_exe().ok();
    let mt = std::env::var("XUONG_GOC").ok();
    let ds = them_goc(args, mt.as_deref(), &hien_tai, exe.as_deref().and_then(|p| p.parent()));
    xuong_kiem::lenh::chay(ds)
}

#[cfg(test)]
mod thu {
    use super::*;

    fn nhap(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_cli_kiem_{ten}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("xuong").join("kiem").join("cong")).unwrap();
        std::fs::create_dir_all(d.join("xuong").join("crates").join("a")).unwrap();
        d
    }

    #[test]
    fn them_goc_tu_thu_muc_con() {
        let d = nhap("goc");
        let con = d.join("xuong").join("crates").join("a");
        let ds = them_goc(&["cong".into()], None, &con, None);
        assert_eq!(ds, ["cong".to_string(), "--goc".into(), d.join("xuong").display().to_string()]);
        // có --goc hoặc biến môi trường thì để nguyên
        let co = ["cong".to_string(), "--goc".into(), "x".into()];
        assert_eq!(them_goc(&co, None, &con, None), co);
        assert_eq!(them_goc(&["cong".into()], Some("y"), &con, None), ["cong".to_string()]);
        // biến rỗng coi như không đặt; không thấy gốc thì không thêm
        assert_eq!(them_goc(&["cong".into()], Some(""), &con, None).len(), 3);
        assert_eq!(them_goc(&["cong".into()], None, &d.parent().unwrap().join("khong_co_dau"), None).len(), 1);
        // tìm từ thư mục exe khi thư mục hiện tại ở xa
        let xa = d.parent().unwrap().join("khong_co_dau");
        assert_eq!(them_goc(&["do".into()], None, &xa, Some(&con)).len(), 3);
    }

    #[test]
    fn lenh_la_ra_ma_2() {
        assert_eq!(chay(&["khong-co-lenh-nay".into()]), 2);
        assert_eq!(chay(&["--help".into()]), 0);
    }
}
