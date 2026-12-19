//! Tìm và đọc file `plugin.toml` trên đĩa. Mọi lỗi đều nêu đường dẫn file.

use std::fs;
use std::io;
use std::path::Path;

use xuong_loi::Loi;

use crate::mo_ta::{self, NoiDung};

pub(crate) const TEN_TEP: &str = "plugin.toml";

pub(crate) fn nap_plugin(tep: &Path) -> Result<NoiDung, Loi> {
    let noi_dung = fs::read_to_string(tep).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => Loi::KhongThay(format!("không có file plugin: {}", tep.display())),
        _ => Loi::Dia(format!("không đọc được {}: {e}", tep.display())),
    })?;
    // đường dẫn tuyệt đối nhưng KHÔNG canonicalize (tránh tiền tố `\\?\` của Windows lọt vào đối số)
    let tuyet_doi = std::path::absolute(tep).unwrap_or_else(|_| tep.to_path_buf());
    let thu_muc = tuyet_doi.parent().unwrap_or(Path::new(".")).to_path_buf();
    mo_ta::doc(&noi_dung, &thu_muc).map_err(|e| Loi::MoTaSai(format!("{}: {e}", tep.display())))
}

pub(crate) fn nap_thu_muc(thu_muc: &Path) -> Result<Vec<NoiDung>, Loi> {
    if !thu_muc.is_dir() {
        return Err(Loi::KhongThay(format!("không có thư mục plugin: {}", thu_muc.display())));
    }
    let loi_dia = |e: io::Error| Loi::Dia(format!("không đọc được thư mục {}: {e}", thu_muc.display()));
    let mut con = Vec::new();
    for muc in fs::read_dir(thu_muc).map_err(loi_dia)? {
        let duong = muc.map_err(loi_dia)?.path();
        if duong.is_dir() && duong.join(TEN_TEP).is_file() {
            con.push(duong);
        }
    }
    con.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    con.iter().map(|d| nap_plugin(&d.join(TEN_TEP))).collect()
}
