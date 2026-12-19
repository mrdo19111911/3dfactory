//! KIỂM ĐỘC LẬP đợt 4 miền DA (xuong-do-da): DA-3.4 (thể tích thân), DA-3.14 (bảng ngưỡng), DA-3.15 (cổng + báo cáo).
//! Tự viết; nền bảng A chép tay từ 02_da.md (`kiem_dot4/bang.rs`); số "đáp án" Python lấy từ script độc lập của người kiểm
//! (numpy trên golden `vang/da/lbs_antonia*.npz`, `phu_antonia_f32_*.npz`, thước `kiem_da_phu/thuoc.py`).
//! Xem số: `-- --nocapture`. Tốc độ: `--release -- --ignored --nocapture`.
//! Chia thành các file trong `kiem_da_3_dot4/` cho mỗi file < 200 dòng (khẳng định giữ nguyên).

mod kiem_dot4;
#[path = "kiem_da_3_dot4/n1_nguong.rs"]
mod n1_nguong;
#[path = "kiem_da_3_dot4/v_the_tich.rs"]
mod v_the_tich;
#[path = "kiem_da_3_dot4/c_cong.rs"]
mod c_cong;
