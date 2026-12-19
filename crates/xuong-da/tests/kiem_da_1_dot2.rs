//! Kiểm độc lập DA-1.2 (LBS), DA-1.3 (DQS), DA-1.4 (CoR thô), DA-1.9 (đa luồng + pháp tuyến). Không dùng
//! `gia.rs`, `chung_lbs`, `da_cu.rs` của tác giả: tự dựng lưới/da/khung, tự tính đáp số f64, tự chép thuật toán xem cũ.
//! Đo tốc độ: `cargo test -p xuong-da --release --test kiem_da_1_dot2 -- --ignored --nocapture --test-threads=1`.
#[path = "kiem_da_1_dot2/chung.rs"]
mod chung;
#[path = "kiem_da_1_dot2/t12_lbs.rs"]
mod t12_lbs;
#[path = "kiem_da_1_dot2/t13_dqs.rs"]
mod t13_dqs;
#[path = "kiem_da_1_dot2/t14_cor.rs"]
mod t14_cor;
#[path = "kiem_da_1_dot2/t19_luong.rs"]
mod t19_luong;
