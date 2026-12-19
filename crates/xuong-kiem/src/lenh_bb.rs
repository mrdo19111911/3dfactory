//! KIEM-1.10 — hai lệnh con về biên bản: `bien-ban` và `doi-chieu` (tách khỏi `lenh.rs` cho gọn).

use std::path::Path;

use crate::kieu::LoiKiem;
use crate::lenh::ThamSo;
use crate::{bien_ban, cong, doi_chieu};

/// `bien-ban [--gon]`: bảng ID ↔ kết luận (bỏ bảng khi `--gon`), rồi nhóm XONG/ĐANG/CHƯA và danh sách file hỏng.
/// Mã thoát 0 (kể cả có file hỏng: chúng được báo, không chặn); thư mục lỗi đọc → 2.
pub fn lenh_bien_ban(ts: &ThamSo, g: &Path) -> Result<i32, LoiKiem> {
    let d = bien_ban::doc_tat_ca(&g.join("kiem").join("bien_ban"))?;
    let tep = cong::doc_thu_muc(&g.join("kiem").join("cong"))?;
    if ts.co_bat("gon") {
        for (t, l) in &d.hong {
            println!("HỎNG {t}: {l}");
        }
    } else {
        print!("{}", bien_ban::in_bang(&d));
    }
    print!("{}", bien_ban::in_tom_tat(&bien_ban::tom_tat(&d.ds, &tep)));
    Ok(0)
}

/// `doi-chieu [--chi-cong] [--checklist <file>]`: mỗi ID checklist có cổng và/hoặc biên bản; thiếu → mã thoát 1.
pub fn lenh_doi_chieu(ts: &ThamSo, g: &Path) -> Result<i32, LoiKiem> {
    let duong = ts.lay("checklist").map(std::path::PathBuf::from).unwrap_or_else(|| g.join("ke_hoach").join("CHECKLIST.md"));
    let chuoi = std::fs::read_to_string(&duong).map_err(|loi| LoiKiem::Io { duong: duong.clone(), loi })?;
    let muc = doi_chieu::doc_checklist(&chuoi);
    if muc.is_empty() {
        return Err(LoiKiem::DinhDang { nguon: duong.display().to_string(), mo_ta: "không đọc được mục nào từ bảng".into() });
    }
    let tep = cong::doc_thu_muc(&g.join("kiem").join("cong"))?;
    let bb = bien_ban::doc_tat_ca(&g.join("kiem").join("bien_ban"))?;
    let kq = doi_chieu::doi_chieu(&muc, &tep, &bb.ds);
    let chi_cong = ts.co_bat("chi-cong");
    print!("{}", doi_chieu::in_doi_chieu(&kq, chi_cong));
    Ok(doi_chieu::ma_thoat(&kq, chi_cong))
}
