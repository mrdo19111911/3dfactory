//! Đọc file luồng TOML thành `Luong`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use xuong_loi::{Loi, Luong};

/// File không có → `KhongThay`; đọc không được → `Dia`; TOML sai cú pháp hoặc thiếu trường → `MoTaSai`.
pub(crate) fn doc_luong(tep: &Path) -> Result<Luong, Loi> {
    let chu = fs::read_to_string(tep).map_err(|e| {
        let t = format!("file luồng {}: {e}", tep.display());
        if e.kind() == ErrorKind::NotFound { Loi::KhongThay(t) } else { Loi::Dia(t) }
    })?;
    toml::from_str(&chu).map_err(|e| Loi::MoTaSai(format!("file luồng {}: {e}", tep.display())))
}
