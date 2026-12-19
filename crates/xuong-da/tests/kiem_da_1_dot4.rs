//! KIỂM ĐỘC LẬP đợt 4 miền DA (xuong-da): DA-1.5 (CoR nhanh), DA-1.6 (CoR áp dụng), DA-1.7 (cắt k).
//! Tự viết, không dùng test của tác giả (chỉ mượn bộ nạp golden `chung_cor`). Xem số: `-- --nocapture`.
//! Phần nặng chạy `--release -- --ignored --nocapture`.
//! Chia thành các file trong `kiem_da_1_dot4/` cho mỗi file < 200 dòng (khẳng định giữ nguyên).

mod chung_cor;
mod kiem_dot4;
#[path = "kiem_da_1_dot4/a_nhanh.rs"]
mod a_nhanh;
#[path = "kiem_da_1_dot4/b_cor.rs"]
mod b_cor;
#[path = "kiem_da_1_dot4/b6_the_tich.rs"]
mod b6_the_tich;
