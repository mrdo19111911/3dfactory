//! KIỂM ĐỘC LẬP lượt 3 "đổi cổng da" (đợt 13, miền DA). Tự dựng, tự đo, không gọi code tác giả để tính số cần kiểm.
//! `tu_the_k`: (1) tư thế vai_150 theo `xuong_don.rs` tự chép + (5) |V thân−1| 17 tư thế · `pham_vi`: (2) phạm vi thước/nền ·
//! `phong`: (3)(4) phá thử phồng/lõm cục bộ theo pháp tuyến + thước tự chép + phân rã.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_doi_cong3 -- --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "kiem_doi_cong3/chung.rs"]
mod chung;
#[path = "kiem_doi_cong3/pham_vi.rs"]
mod pham_vi;
#[path = "kiem_doi_cong3/phu.rs"]
mod phu;
#[path = "kiem_doi_cong3/phong.rs"]
mod phong;
#[path = "kiem_doi_cong3/tu_the_k.rs"]
mod tu_the_k;
