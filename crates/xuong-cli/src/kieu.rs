//! Kiểu của dòng lệnh đã phân tích: tuỳ chọn chung và từng lệnh con.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Tuỳ chọn chung, đặt trước hay sau lệnh con đều được.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chung {
    pub plugins: Option<PathBuf>,
    pub viewer: Option<PathBuf>,
    pub json: bool,
}

/// `xuong chay <plugin.lenh> ...` — đường dẫn còn nguyên như người dùng gõ (chưa đổi sang tuyệt đối).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DsChay {
    pub dung: String,
    pub vao: BTreeMap<String, PathBuf>,
    pub ra: BTreeMap<String, PathBuf>,
    pub ts: BTreeMap<String, String>,
    /// tham số → file chứa giá trị
    pub ts_tep: BTreeMap<String, PathBuf>,
    /// tên cổng ra đưa lên trang xem
    pub xem: Option<String>,
}

/// `xuong luong <tep.toml> ...`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsLuong {
    pub tep: PathBuf,
    pub ra: Option<PathBuf>,
    pub bien: BTreeMap<String, String>,
    pub dung_nho: bool,
    pub kiem: bool,
    pub xem: bool,
    /// mở cửa sổ xem riêng (`xuong-xem`) cho mục xem cuối
    pub cua_so: bool,
}

/// `xuong xem <tep.glb> ...`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsXem {
    pub tep: PathBuf,
    pub ghi_chu: String,
    pub kenh: String,
    pub ten: String,
}

/// `xuong xuat [--dang glb|vrm|web] <vao> <ra> ...` (GD-9.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsXuat {
    /// Vắng thì suy từ đuôi của `ra` (.vrm → vrm, .glb → glb).
    pub dang: Option<String>,
    /// `gia` | tệp `.npz` (nguồn) | tệp dự án `.xuong.json`.
    pub vao: String,
    pub ra: PathBuf,
    pub nguon: Option<PathBuf>,
    pub clip: Option<String>,
    /// Số xương mỗi đỉnh (chữ; kiểm khi chạy).
    pub k: Option<String>,
    /// Cho phép người giả (tầng giả) khi không có nguồn thật.
    pub gia: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lenh {
    Plugin,
    Lenh { plugin: String, lenh: Option<String> },
    Chay(DsChay),
    Luong(DsLuong),
    Xem(DsXem),
    Xuat(DsXuat),
    TroGiup,
    PhienBan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoiSo {
    pub chung: Chung,
    pub lenh: Lenh,
}
