//! Tìm thư mục plugins (dời nguyên từ `xuong-cli`).

use std::fs;
use std::path::{Path, PathBuf};

/// Đường dẫn tương đối → tuyệt đối theo `hien_tai` (không đụng đĩa).
fn tuyet_doi(hien_tai: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        hien_tai.join(p)
    }
}

/// `thu_muc` có ít nhất một `<tên>/plugin.toml` không.
fn co_plugin_toml(thu_muc: &Path) -> bool {
    let Ok(ds) = fs::read_dir(thu_muc) else { return false };
    ds.flatten().any(|m| m.path().join("plugin.toml").is_file())
}

/// Chọn thư mục plugins: cờ `--plugins` → biến `XUONG_PLUGINS` → đi ngược từ thư mục chứa file exe tới khi gặp
/// thư mục `plugins` có ít nhất một `*/plugin.toml` → `./plugins`. Không đòi thư mục phải tồn tại.
pub fn tim_plugins(co: Option<&Path>, moi_truong: Option<&str>, thu_muc_exe: Option<&Path>, hien_tai: &Path) -> PathBuf {
    if let Some(p) = co {
        return tuyet_doi(hien_tai, p);
    }
    if let Some(p) = moi_truong.filter(|s| !s.is_empty()) {
        return tuyet_doi(hien_tai, Path::new(p));
    }
    let tu_exe = thu_muc_exe.and_then(|d| d.ancestors().map(|t| t.join("plugins")).find(|p| co_plugin_toml(p)));
    tu_exe.unwrap_or_else(|| hien_tai.join("plugins"))
}

#[cfg(test)]
mod thu {
    use super::*;

    fn nhap(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_tt_tim_{ten}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn thu_tu_uu_tien_plugins() {
        let d = nhap("plugins");
        let exe = d.join("target").join("debug");
        fs::create_dir_all(&exe).unwrap();
        // chưa có plugin.toml nào → rơi về ./plugins
        fs::create_dir_all(d.join("plugins")).unwrap();
        let hien_tai = d.join("cho_khac");
        assert_eq!(tim_plugins(None, None, Some(&exe), &hien_tai), hien_tai.join("plugins"));
        // có plugin.toml → tìm thấy khi đi ngược từ exe
        fs::create_dir_all(d.join("plugins").join("a")).unwrap();
        fs::write(d.join("plugins").join("a").join("plugin.toml"), "").unwrap();
        assert_eq!(tim_plugins(None, None, Some(&exe), &hien_tai), d.join("plugins"));
        // biến môi trường thắng exe; cờ thắng biến môi trường; rỗng coi như không đặt
        assert_eq!(tim_plugins(None, Some("mt"), Some(&exe), &hien_tai), hien_tai.join("mt"));
        assert_eq!(tim_plugins(Some(Path::new("co")), Some("mt"), Some(&exe), &hien_tai), hien_tai.join("co"));
        assert_eq!(tim_plugins(None, Some(""), Some(&exe), &hien_tai), d.join("plugins"));
    }
}
