//! Đồ dùng chung cho các file test: kho có plugin giả ĐẾM ĐƯỢC, thư mục nháp riêng, đọc luồng từ chữ TOML.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use xuong_loi::gia::PluginGia;
use xuong_loi::{KetQua, KhoPlugin, Loi, Luong, MoTaLenh, Plugin, YeuCau};
use xuong_luong::TuyChon;

/// Bọc `Arc<PluginGia>` để vẫn đọc được `so_lan()` sau khi đã đưa vào kho.
struct Boc(Arc<PluginGia>);

impl Plugin for Boc {
    fn ten(&self) -> &str {
        self.0.ten()
    }
    fn mo_ta(&self) -> &str {
        self.0.mo_ta()
    }
    fn lenh(&self) -> Vec<MoTaLenh> {
        self.0.lenh()
    }
    fn chay(&self, lenh: &str, yc: &YeuCau) -> Result<KetQua, Loi> {
        self.0.chay(lenh, yc)
    }
}

pub fn kho() -> (KhoPlugin, Arc<PluginGia>) {
    let gia = Arc::new(PluginGia::moi());
    let mut kho = KhoPlugin::moi();
    kho.dang_ky(Box::new(Boc(gia.clone()))).unwrap();
    (kho, gia)
}

/// Thư mục nháp riêng của một test (làm mới mỗi lần chạy).
pub fn nhap(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xuong_luong_{ten}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

pub fn luong(toml_chu: &str) -> Luong {
    toml::from_str(toml_chu).unwrap()
}

pub fn tuy_chon(d: &Path, dung_nho: bool) -> TuyChon {
    TuyChon { thu_muc_ra: d.join("ra"), thu_muc_goc: d.to_path_buf(), dung_nho, ..Default::default() }
}

pub fn doc(p: &Path) -> String {
    fs::read_to_string(p).unwrap()
}

/// Luồng 3 bước nối nhau: a tạo `${loi}`, b = a + "?", c = b + a + "!".
pub const BA_BUOC: &str = r#"
ten = "ba_buoc"
xem = ["a.tep", "c.tep"]

[bien]
loi = "xin"

[[buoc]]
id = "a"
dung = "gia.tao"
tham_so = { noi_dung = "${loi}" }

[[buoc]]
id = "b"
dung = "gia.noi"
vao = { a = "${a.tep}" }
tham_so = { duoi = "?" }

[[buoc]]
id = "c"
dung = "gia.noi"
vao = { a = "${b.tep}", b = "${a.tep}" }
ra = { tep = "cuoi.txt" }
"#;

/// Cùng luồng nhưng khai báo NGƯỢC (c, b, a).
pub const BA_BUOC_NGUOC: &str = r#"
ten = "nguoc"

[[buoc]]
id = "c"
dung = "gia.noi"
vao = { a = "${b.tep}", b = "${a.tep}" }
ra = { tep = "cuoi.txt" }

[[buoc]]
id = "b"
dung = "gia.noi"
vao = { a = "${a.tep}" }
tham_so = { duoi = "?" }

[[buoc]]
id = "a"
dung = "gia.tao"
tham_so = { noi_dung = "xin" }
"#;
