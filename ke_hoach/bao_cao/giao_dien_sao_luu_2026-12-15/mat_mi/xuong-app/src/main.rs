//! Bin `xuong-app` (TẠM tên này: bin `xuong-xem` của crate cũ còn sống; đổi tên khi gỡ crate cũ — phải hỏi người dùng).
//! Chỉ khởi tạo: cài hook panic, đọc đối số, mở cửa sổ (logic ở `ung_dung_chay.rs`).
use std::process::ExitCode;
use xuong_app::{kich_ban, kich_ban_cua_so, loi, ung_dung};

fn main() -> ExitCode {
    loi::cai_hook_panic(&ung_dung::duong_log());
    let doi = ung_dung::doi_so(&std::env::args().skip(1).collect::<Vec<_>>());
    if doi.tro_giup {
        println!("{}", ung_dung::CACH_DUNG);
        return ExitCode::SUCCESS;
    }
    if let Some(loi) = &doi.loi {
        eprintln!("xuong-app: {loi}");
        return ExitCode::from(2);
    }
    if let Some(tep) = kich_ban::tep_kich_ban() {
        return kich_ban::chay(ung_dung::dung_app(&doi), &tep); // cửa sổ ẩn + kịch bản: không mở cửa sổ
    }
    if let Some(tep) = kich_ban_cua_so::tep() {
        return kich_ban_cua_so::chay(ung_dung::dung_app(&doi), &tep); // cửa sổ thật ngoài màn hình + kịch bản
    }
    match ung_dung::chay_voi(ung_dung::dung_app(&doi)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xuong-app: {e}");
            ExitCode::from(1)
        }
    }
}
