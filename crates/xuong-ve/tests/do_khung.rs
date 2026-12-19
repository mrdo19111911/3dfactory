//! XEM-8.1/8.4: đo khung/giây cảnh giả trong cửa sổ ẨN, ở bản tối ưu (chạy `main` trên luồng chính: harness = false).
//! Chỉ chạy khi có `XUONG_XEM_AN_CUA_SO=1` và `XUONG_XEM_THOAT_SAU`, không thì in "BỎ QUA" (để `cargo test`
//! thường không mở cửa sổ). Ví dụ (Git Bash, thư mục `xuong`):
//!   XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_THOAT_SAU=10 cargo test --release -p xuong-ve --offline --test do_khung
//!   (thêm XUONG_XEM_KHONG_VSYNC=1 để tắt vsync). Dòng tóm tắt `xuong-ve: đo — …` in ra stderr lúc thoát.

use xuong_ve::gia::UngDungGia;
use xuong_ve::tat_dinh::cau_hinh;

fn main() {
    let c = cau_hinh();
    if !c.an_cua_so || c.thoat_sau.is_none() {
        println!("BỎ QUA do_khung: cần XUONG_XEM_AN_CUA_SO=1 và XUONG_XEM_THOAT_SAU");
        return;
    }
    if let Err(e) = xuong_ve::chay(Box::new(UngDungGia::moi())) {
        eprintln!("LỖI: {e}");
        std::process::exit(1);
    }
}
