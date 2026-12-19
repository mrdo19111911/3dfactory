//! Khởi chạy từ dòng lệnh: `xuong-xem [file.glb]` (tách khỏi `main.rs` để main chỉ gọi).

use crate::ung_dung::XemNhanVat;
use std::path::PathBuf;

const HUONG_DAN: &str = "dùng: xuong-xem [file.glb]\n  Mở cửa sổ xem 3D, gắn da bằng CPU (không giới hạn số xương mỗi đỉnh).\n  File được theo dõi: có bản mới là tự nạp lại. Không có file: hiện nhân vật giả.";

/// Chạy với các đối số (không gồm tên chương trình). Trả mã thoát: 0 = xong, 1 = lỗi.
pub fn chay(doi_so: &[String]) -> i32 {
    if doi_so.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HUONG_DAN}");
        return 0;
    }
    let tep = doi_so.first().map(PathBuf::from);
    match crate::ve::chay(Box::new(XemNhanVat::moi(tep))) {
        Ok(()) => 0,
        Err(loi) => {
            eprintln!("LỖI: {loi}");
            1
        }
    }
}
