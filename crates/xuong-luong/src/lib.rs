//! Đọc và chạy LUỒNG (kiểu `xuong_loi::Luong`).
//!
//! File này chỉ có kiểu công khai và chữ ký; phần thân nằm ở các module:
//! - `doc`: đọc file luồng TOML;
//! - `the`: thế biến `${ten}` vào tham số;
//! - `kiem`: kiểm luồng và lập kế hoạch chạy (`thu_tu`: sắp xếp topo ổn định);
//! - `ten_tep`: luật cho tên file ra;
//! - `nho`: băm FNV-1a và bộ nhớ đệm của từng bước;
//! - `chay`: chạy các bước theo kế hoạch.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use xuong_loi::{KhoPlugin, Loi, Luong};

mod chay;
mod doc;
mod kiem;
mod nho;
mod ten_tep;
mod the;
mod thu_tu;

/// Tuỳ chọn cho một lần chạy luồng.
#[derive(Debug, Clone, Default)]
pub struct TuyChon {
    /// nơi đặt file ra của mọi bước (tạo nếu chưa có); nháp từng bước ở `<thu_muc_ra>/_nhap/<id>/`
    pub thu_muc_ra: PathBuf,
    /// gốc để hiểu đường dẫn tương đối của file vào có sẵn (thường là thư mục chứa file luồng)
    pub thu_muc_goc: PathBuf,
    /// ghi đè `Luong::bien`
    pub bien: BTreeMap<String, String>,
    /// `true`: bước nào đầu vào + tham số không đổi và file ra còn đó thì không chạy lại
    pub dung_nho: bool,
}

#[derive(Debug, Clone, Default)]
pub struct KetQuaBuoc {
    pub id: String,
    pub dung: String,
    pub ra: BTreeMap<String, PathBuf>,
    pub van_ban: String,
    pub thoi_gian_ms: u128,
    /// `true` nếu lấy từ bộ nhớ đệm, không chạy lại
    pub tu_nho: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BaoCao {
    /// theo thứ tự đã chạy
    pub buoc: Vec<KetQuaBuoc>,
    /// file ứng với `Luong::xem`, đúng thứ tự
    pub xem: Vec<PathBuf>,
}

/// Đọc file luồng TOML.
pub fn doc_luong(tep: &Path) -> Result<Luong, Loi> {
    doc::doc_luong(tep)
}

/// Kiểm luồng mà không chạy: id trùng, tham chiếu `${id.cong}` sai, vòng lặp, plugin/lệnh/cổng không có.
/// Trả về thứ tự chạy (danh sách id).
pub fn kiem_luong(kho: &KhoPlugin, luong: &Luong) -> Result<Vec<String>, Loi> {
    let kh = kiem::lap_ke_hoach(kho, luong)?;
    Ok(kh.thu_tu.iter().map(|&i| luong.buoc[i].id.clone()).collect())
}

/// Chạy luồng theo thứ tự phụ thuộc. Dừng ở bước lỗi đầu tiên; thông báo lỗi nêu id bước.
pub fn chay_luong(kho: &KhoPlugin, luong: &Luong, tc: &TuyChon) -> Result<BaoCao, Loi> {
    chay::chay_luong(kho, luong, tc)
}
