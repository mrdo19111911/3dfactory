//! Tìm thư mục plugins / viewer và dựng kho plugin.

use std::fs;
use std::path::{Path, PathBuf};

use xuong_loi::gia::PluginGia;
use xuong_loi::{KhoPlugin, Loi};

/// Đường dẫn tương đối → tuyệt đối theo `hien_tai` (không đụng đĩa, không thêm tiền tố `\\?\`).
pub fn tuyet_doi(hien_tai: &Path, p: &Path) -> PathBuf {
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

/// Chọn thư mục viewer: cờ `--viewer` → biến `XUONG_VIEWER` → đi ngược từ thư mục plugins tìm `viewer/xem_song.html`.
pub fn tim_viewer(co: Option<&Path>, moi_truong: Option<&str>, thu_muc_plugins: &Path, hien_tai: &Path) -> Result<PathBuf, Loi> {
    let chi_dinh = co.map(Path::to_path_buf).or_else(|| moi_truong.filter(|s| !s.is_empty()).map(PathBuf::from));
    if let Some(p) = chi_dinh {
        let p = tuyet_doi(hien_tai, &p);
        return if p.is_dir() { Ok(p) } else { Err(Loi::KhongThay(format!("thư mục viewer không có: {}", p.display()))) };
    }
    thu_muc_plugins
        .ancestors()
        .map(|t| t.join("viewer"))
        .find(|v| v.join("xem_song.html").is_file())
        .ok_or_else(|| Loi::KhongThay("không tìm thấy thư mục viewer (có xem_song.html); hãy truyền --viewer <thư mục> hoặc đặt XUONG_VIEWER".into()))
}

/// Dựng kho: `PluginGia` (luôn có) + mọi plugin trong `thu_muc_plugins`.
/// Thư mục không tồn tại thì chỉ trả về một cảnh báo; plugin.toml hỏng hay trùng tên thì là lỗi.
pub fn dung_kho(thu_muc_plugins: &Path) -> Result<(KhoPlugin, Vec<String>), Loi> {
    let mut kho = KhoPlugin::moi();
    kho.dang_ky(Box::new(PluginGia::moi()))?;
    let mut canh_bao = Vec::new();
    if !thu_muc_plugins.is_dir() {
        canh_bao.push(format!("thư mục plugins không có: {} — chỉ dùng plugin `gia`", thu_muc_plugins.display()));
        return Ok((kho, canh_bao));
    }
    for p in xuong_tien_trinh::nap_thu_muc(thu_muc_plugins)? {
        kho.dang_ky(Box::new(p))?;
    }
    Ok((kho, canh_bao))
}

#[cfg(test)]
mod thu {
    use super::*;

    fn nhap(ten: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xuong_cli_kho_{ten}_{}", std::process::id()));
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

    #[test]
    fn tim_viewer_di_nguoc() {
        let d = nhap("viewer");
        let plugins = d.join("xuong").join("plugins");
        fs::create_dir_all(&plugins).unwrap();
        assert!(matches!(tim_viewer(None, None, &plugins, &d), Err(Loi::KhongThay(_))));
        fs::create_dir_all(d.join("viewer")).unwrap();
        fs::write(d.join("viewer").join("xem_song.html"), "").unwrap();
        assert_eq!(tim_viewer(None, None, &plugins, &d).unwrap(), d.join("viewer"));
        assert_eq!(tim_viewer(Some(Path::new("xuong")), None, &plugins, &d).unwrap(), d.join("xuong"));
        assert!(matches!(tim_viewer(None, Some("khong_co"), &plugins, &d), Err(Loi::KhongThay(_))));
    }

    #[test]
    fn kho_luon_co_gia() {
        let d = nhap("kho");
        let (kho, canh_bao) = dung_kho(&d.join("khong_co")).unwrap();
        assert_eq!(kho.tat_ca().len(), 1);
        assert!(kho.tim("gia").is_ok());
        assert_eq!(canh_bao.len(), 1);
    }
}
