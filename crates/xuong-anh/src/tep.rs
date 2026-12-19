//! Đọc/ghi tệp ảnh, chọn định dạng theo đuôi (png/bmp/ppm, không phân biệt hoa thường).

use crate::bmp::{doc_bmp, doc_ppm, ghi_bmp, ghi_ppm};
use crate::kieu::LoiAnh;
use crate::png::{doc_png, ghi_png};
use std::path::Path;
use xuong_kieu::vat_lieu::AnhRgba8;

/// Định nghĩa nằm ở `kieu.rs`; xuất lại để đường dẫn cũ `tep::DinhDang` vẫn dùng được.
pub use crate::kieu::DinhDang;

/// Nhận định dạng từ đuôi tệp.
pub fn dinh_dang(duong: &Path) -> Result<DinhDang, LoiAnh> {
    let duoi = duong.extension().and_then(|d| d.to_str()).unwrap_or("").to_ascii_lowercase();
    match duoi.as_str() {
        "png" => Ok(DinhDang::Png),
        "bmp" => Ok(DinhDang::Bmp),
        "ppm" => Ok(DinhDang::Ppm),
        _ => Err(LoiAnh::DuoiLa(duong.display().to_string())),
    }
}

/// Đọc tệp ảnh.
pub fn doc_tep(duong: &Path) -> Result<AnhRgba8, LoiAnh> {
    let dd = dinh_dang(duong)?;
    let byte = std::fs::read(duong).map_err(|e| LoiAnh::Tep(format!("{}: {e}", duong.display())))?;
    match dd {
        DinhDang::Png => doc_png(&byte),
        DinhDang::Bmp => doc_bmp(&byte),
        DinhDang::Ppm => doc_ppm(&byte),
    }
}

/// Ghi tệp ảnh. BMP: 24 bit nếu ảnh đục hoàn toàn (giống ảnh chụp của xuong-xem), ngược lại 32 bit.
/// PPM bỏ alpha.
pub fn ghi_tep(duong: &Path, a: &AnhRgba8) -> Result<(), LoiAnh> {
    let byte = match dinh_dang(duong)? {
        DinhDang::Png => ghi_png(a)?,
        DinhDang::Bmp => {
            let duc = a.dl.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
            ghi_bmp(a, if duc { 24 } else { 32 })?
        }
        DinhDang::Ppm => ghi_ppm(a)?,
    };
    std::fs::write(duong, byte).map_err(|e| LoiAnh::Tep(format!("{}: {e}", duong.display())))
}
