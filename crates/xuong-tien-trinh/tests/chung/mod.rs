//! Đồ dùng chung cho các test: thư mục nháp riêng, plugin giả chạy bằng `python -c`.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use xuong_loi::YeuCau;
use xuong_tien_trinh::{nap_plugin, PluginTienTrinh};

/// Chương trình giả: ghi các đối số từ thứ 2 trở đi (nối bằng `|`) vào file ở đối số thứ 1.
pub const GHI_DOI_SO: &str = r#"'import sys; open(sys.argv[1], "w", encoding="utf-8").write("|".join(sys.argv[2:]))'"#;

/// Thư mục nháp riêng của một test (có dấu cách trong tên để thử đường dẫn có dấu cách). Dọn sạch mỗi lần gọi.
pub fn nhap(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xuong tt {ten} {}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("lam viec")).unwrap();
    d
}

/// Ghi `<d>/plugin.toml` rồi nạp.
pub fn plugin(d: &Path, toml: &str) -> PluginTienTrinh {
    let tep = d.join("plugin.toml");
    fs::write(&tep, toml).unwrap();
    nap_plugin(&tep).unwrap_or_else(|e| panic!("nạp plugin hỏng: {e}"))
}

/// Yêu cầu rỗng với thư mục làm việc `<d>/lam viec`.
pub fn yeu_cau(d: &Path) -> YeuCau {
    YeuCau { thu_muc_lam_viec: d.join("lam viec"), ..Default::default() }
}

pub fn chu(p: &Path) -> String {
    p.display().to_string()
}

pub fn xuoi(p: &Path) -> String {
    chu(p).replace('\\', "/")
}
