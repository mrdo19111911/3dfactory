//! KIEM-1.10 (đề nghị 3 của miền LÕI) — đối chiếu bảng `ke_hoach/CHECKLIST.md` với cổng `kiem/cong/*.toml`
//! và biên bản `kiem/bien_ban/*.toml`: mỗi ID trong bảng phải có ≥ 1 cổng và/hoặc ≥ 1 biên bản.
//! `xuong-kiem doi-chieu` in danh sách thiếu, mã thoát 1 khi thiếu.

use std::collections::HashSet;

use crate::kieu::{BienBan, DoiChieu, TepCong};

/// Một dòng bảng checklist: ID và cờ "đã bỏ/gộp" (cột trạng thái cuối bắt đầu bằng `bỏ`).
#[derive(Debug, Clone, PartialEq)]
pub struct MucChecklist {
    pub id: String,
    pub bo: bool,
}

/// ID hợp lệ: `<MIỀN in hoa>-<chữ số>…` (vd `KIEM-1.10`, `NGUON-3.x`), không rỗng sau dấu `-`.
fn la_id(s: &str) -> bool {
    match s.split_once('-') {
        Some((mien, duoi)) => {
            !mien.is_empty()
                && mien.bytes().all(|b| b.is_ascii_uppercase())
                && duoi.bytes().next().is_some_and(|b| b.is_ascii_digit())
                && duoi.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
        }
        None => false,
    }
}

/// Đọc mọi dòng bảng `| ID | … | trạng thái |` của file checklist (chỉ đọc). Dòng không có ID hợp lệ ở ô đầu
/// (tiêu đề, dòng `---`, ô tổng) bị bỏ; ID trùng chỉ giữ lần đầu. Mục `~~gạch~~` vẫn lấy ID bên trong.
pub fn doc_checklist(chuoi: &str) -> Vec<MucChecklist> {
    let mut thay = HashSet::new();
    let mut ra = Vec::new();
    for dong in chuoi.lines() {
        let d = dong.trim();
        if !d.starts_with('|') {
            continue;
        }
        let o: Vec<&str> = d.trim_matches('|').split('|').map(str::trim).collect();
        let id = o[0].trim_matches('~').trim();
        if o.len() < 2 || !la_id(id) || !thay.insert(id.to_string()) {
            continue;
        }
        let bo = o.last().is_some_and(|t| t.trim_start_matches('~').starts_with("bỏ"));
        ra.push(MucChecklist { id: id.to_string(), bo });
    }
    ra
}

/// Đối chiếu: mục `bo` không tính. `thieu_cong` = không có cổng; `thieu_ca_hai` = không có cổng và không có biên bản.
pub fn doi_chieu(muc: &[MucChecklist], cong: &[TepCong], bien_ban: &[BienBan]) -> DoiChieu {
    let co_cong: HashSet<&str> = cong.iter().flat_map(|t| t.cong.iter().map(|c| c.id.as_str())).collect();
    let co_bb: HashSet<&str> = bien_ban.iter().map(|b| b.id.as_str()).collect();
    let mut kq = DoiChieu::default();
    for m in muc.iter().filter(|m| !m.bo) {
        kq.so_id += 1;
        if !co_cong.contains(m.id.as_str()) {
            kq.thieu_cong.push(m.id.clone());
            if !co_bb.contains(m.id.as_str()) {
                kq.thieu_ca_hai.push(m.id.clone());
            }
        }
    }
    kq
}

/// In kết quả; `chi_cong` = bắt buộc có cổng (mặc định: cổng HOẶC biên bản là đủ).
pub fn in_doi_chieu(d: &DoiChieu, chi_cong: bool) -> String {
    let can = if chi_cong { &d.thieu_cong } else { &d.thieu_ca_hai };
    let mut ra = format!("{} ID cần phủ; thiếu cổng: {}; thiếu cả cổng lẫn biên bản: {}\n", d.so_id, d.thieu_cong.len(), d.thieu_ca_hai.len());
    ra.push_str(&format!("THIẾU ({}): {}\n", can.len(), can.join(", ")));
    ra
}

/// Mã thoát: 0 khi không thiếu (theo chế độ), 1 khi thiếu.
pub fn ma_thoat(d: &DoiChieu, chi_cong: bool) -> i32 {
    i32::from(!(if chi_cong { &d.thieu_cong } else { &d.thieu_ca_hai }).is_empty())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::gia;

    const BANG: &str = "| ID | việc | trạng thái |\n|---|---|---|\n| GIA-1 | a | xong |\n| GIA-9 | b | chưa |\n| GIA-8 | ~~c~~ gộp | bỏ |\n| ~~GIA-7~~ | d | bỏ |\n| GIA-4 | e \\| f | trượt |\n| **Tổng** | 1 | — |\n| GIA-1 | trùng | xong |\n";

    #[test]
    fn doc_bang_bo_tieu_de_va_trung() {
        let m = doc_checklist(BANG);
        let id: Vec<(&str, bool)> = m.iter().map(|x| (x.id.as_str(), x.bo)).collect();
        assert_eq!(id, [("GIA-1", false), ("GIA-9", false), ("GIA-8", true), ("GIA-7", true), ("GIA-4", false)]);
    }

    #[test]
    fn doi_chieu_thieu_cong_va_ca_hai() {
        let d = doi_chieu(&doc_checklist(BANG), &[gia::cong_gia()], &[]);
        assert_eq!(d.so_id, 3);
        assert_eq!(d.thieu_cong, ["GIA-9"]);
        assert_eq!(ma_thoat(&d, true), 1);
        // GIA-9 có biên bản → chế độ mặc định đủ, chế độ chỉ-cổng vẫn thiếu.
        let bb = gia::bien_ban_gia();
        let mut b9 = bb[0].clone();
        b9.id = "GIA-9".into();
        let d = doi_chieu(&doc_checklist(BANG), &[gia::cong_gia()], &[b9]);
        assert_eq!((ma_thoat(&d, false), ma_thoat(&d, true)), (0, 1));
        assert!(in_doi_chieu(&d, false).contains("THIẾU (0)"));
    }
}
