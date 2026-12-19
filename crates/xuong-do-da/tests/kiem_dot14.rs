//! KIỂM ĐỘC LẬP đợt 14 miền DA — CỔNG ĐO + ứng viên xương phụ (người kiểm tự đo, không dùng số tác giả).
//! `bang`: (1) 22 ô ngưỡng P mức A · `cong`: bảng P/N các cấu hình (1)(4)(5)(7) · `pha`: phá thử ngưỡng mới (1) ·
//! `bit`: (2a) 63 ô trùng bit thước cũ · `tro`: (2c)(2d)(2e) gốc trỏ/nhẫn · `co`: (4) cổ ngửa ngoài mẫu.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_dot14 -- --include-ignored --nocapture --test-threads=1 <tên>`.
#![allow(dead_code)]

mod chung_cong;
#[path = "kiem_dot14/bang.rs"]
mod k_bang;
#[path = "kiem_dot14/bit.rs"]
mod bit;
#[path = "kiem_dot14/cfg.rs"]
mod cfg;
#[path = "vung_ke_chung/ca.rs"]
mod ca;
#[path = "ba_dang/dang.rs"]
mod dang;
#[path = "kiem_dot14/co.rs"]
mod co;
#[path = "kiem_dot14/cong.rs"]
mod cong;
#[path = "kiem_nguong/ctx.rs"]
mod ctx;
#[path = "kiem_nguong/bang.rs"]
mod bang;
#[path = "kiem_nguong/pha.rs"]
mod pha;
#[path = "kiem_nguong/pha_xuyen.rs"]
mod pha_xuyen;
#[path = "nguong_a/pha_a.rs"]
mod pha_a;
#[path = "kiem_dot14/pha.rs"]
mod k_pha;
#[path = "kiem_dot14/tro.rs"]
mod tro;
#[path = "kiem_dot14/tro2.rs"]
mod tro2;

pub use chung_cong::lbs;
