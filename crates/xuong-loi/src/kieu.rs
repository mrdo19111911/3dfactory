//! Kiểu dữ liệu chung: mô tả lệnh, yêu cầu chạy, kết quả, lỗi.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Một cổng vào hoặc ra của lệnh: tên cổng và loại file (đuôi không chấm: "glb", "png", "json", "txt"…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cong {
    pub ten: String,
    pub loai: String,
    /// Cổng vào không bắt buộc thì `true`. Cổng ra luôn được tạo nếu lệnh chạy thành công.
    #[serde(default)]
    pub tuy_chon: bool,
}

/// Mô tả một lệnh của plugin, đủ để liệt kê cho người dùng và kiểm yêu cầu trước khi chạy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoTaLenh {
    pub ten: String,
    #[serde(default)]
    pub mo_ta: String,
    #[serde(default)]
    pub vao: Vec<Cong>,
    #[serde(default)]
    pub ra: Vec<Cong>,
    /// Tham số chữ: tên → giá trị mặc định ("" nghĩa là bắt buộc phải truyền).
    #[serde(default)]
    pub tham_so: BTreeMap<String, String>,
}

/// Một lần gọi lệnh. Đường dẫn đều là tuyệt đối; plugin KHÔNG được ghi ra ngoài `ra` và `thu_muc_lam_viec`.
#[derive(Debug, Clone, Default)]
pub struct YeuCau {
    /// tên cổng vào → file có sẵn
    pub vao: BTreeMap<String, PathBuf>,
    /// tên cổng ra → nơi phải ghi file
    pub ra: BTreeMap<String, PathBuf>,
    pub tham_so: BTreeMap<String, String>,
    /// thư mục nháp riêng của lần chạy này (đã tồn tại)
    pub thu_muc_lam_viec: PathBuf,
}

/// Kết quả một lần chạy lệnh.
#[derive(Debug, Clone, Default)]
pub struct KetQua {
    /// tên cổng ra → file đã ghi (trùng với `YeuCau::ra`)
    pub ra: BTreeMap<String, PathBuf>,
    /// văn bản plugin in ra (số đo, báo cáo…)
    pub van_ban: String,
    pub thoi_gian_ms: u128,
}

/// Lỗi của xưởng. Thông báo viết bằng tiếng Việt, nêu rõ plugin / lệnh / bước nào.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loi {
    /// không tìm thấy plugin, lệnh, cổng hay file
    KhongThay(String),
    /// yêu cầu sai: thiếu cổng vào, thiếu tham số bắt buộc, sai loại file…
    YeuCauSai(String),
    /// file mô tả (plugin.toml, luồng) sai cú pháp hoặc thiếu trường
    MoTaSai(String),
    /// chương trình ngoài chạy lỗi: mã thoát khác 0, quá giờ, không ra file
    ChayLoi(String),
    /// lỗi đọc/ghi đĩa
    Dia(String),
}

impl fmt::Display for Loi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (nhan, t) = match self {
            Loi::KhongThay(t) => ("không thấy", t),
            Loi::YeuCauSai(t) => ("yêu cầu sai", t),
            Loi::MoTaSai(t) => ("mô tả sai", t),
            Loi::ChayLoi(t) => ("chạy lỗi", t),
            Loi::Dia(t) => ("lỗi đĩa", t),
        };
        write!(f, "{nhan}: {t}")
    }
}

impl std::error::Error for Loi {}

impl From<std::io::Error> for Loi {
    fn from(e: std::io::Error) -> Self {
        Loi::Dia(e.to_string())
    }
}

impl MoTaLenh {
    /// Kiểm `yc` so với mô tả: đủ cổng vào bắt buộc (file có thật), đủ cổng ra, đủ tham số bắt buộc, không có tên lạ.
    /// Trả về bảng tham số đã điền mặc định.
    pub fn kiem(&self, plugin: &str, yc: &YeuCau) -> Result<BTreeMap<String, String>, Loi> {
        let noi = format!("{plugin}.{}", self.ten);
        for c in &self.vao {
            match yc.vao.get(&c.ten) {
                Some(p) if p.is_file() => {}
                Some(p) => return Err(Loi::KhongThay(format!("{noi}: file vào `{}` không có: {}", c.ten, p.display()))),
                None if c.tuy_chon => {}
                None => return Err(Loi::YeuCauSai(format!("{noi}: thiếu cổng vào `{}` ({})", c.ten, c.loai))),
            }
        }
        for c in &self.ra {
            if !yc.ra.contains_key(&c.ten) {
                return Err(Loi::YeuCauSai(format!("{noi}: thiếu nơi ghi cổng ra `{}` ({})", c.ten, c.loai)));
            }
        }
        let la = |ten: &String, ds: &Vec<Cong>| !ds.iter().any(|c| &c.ten == ten);
        if let Some(t) = yc.vao.keys().find(|t| la(t, &self.vao)) {
            return Err(Loi::YeuCauSai(format!("{noi}: không có cổng vào tên `{t}`")));
        }
        if let Some(t) = yc.ra.keys().find(|t| la(t, &self.ra)) {
            return Err(Loi::YeuCauSai(format!("{noi}: không có cổng ra tên `{t}`")));
        }
        if let Some(t) = yc.tham_so.keys().find(|t| !self.tham_so.contains_key(*t)) {
            return Err(Loi::YeuCauSai(format!("{noi}: không có tham số tên `{t}`")));
        }
        let mut day_du = self.tham_so.clone();
        day_du.extend(yc.tham_so.clone());
        if let Some((t, _)) = day_du.iter().find(|(_, v)| v.is_empty()) {
            return Err(Loi::YeuCauSai(format!("{noi}: thiếu tham số bắt buộc `{t}`")));
        }
        Ok(day_du)
    }
}
