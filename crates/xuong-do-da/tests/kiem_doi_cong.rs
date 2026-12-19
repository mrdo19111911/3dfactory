//! KIỂM ĐỘC LẬP lượt "đổi cổng da" (đợt 13, miền DA; người kiểm). Không dùng số của tác giả: tự dựng, tự đo.
//! (1)(2)(5) `khoa`: golden cũ/15 tư thế/ngưỡng P/mặc định xương phụ · (3) `nam_tay` · (4) `vai150` · (6) `nen` ·
//! (7)(8) `v_than`. Chạy: `cargo test -p xuong-do-da --release --test kiem_doi_cong -- --include-ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "nam_tay_vat_ly/ban_kinh.rs"]
mod ban_kinh;
#[path = "nam_tay_vat_ly/capsule.rs"]
mod capsule;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_vat_ly/do_bang.rs"]
mod do_bang;
#[path = "kiem_nam_tay3/do_diem.rs"]
mod do_diem;
#[path = "nam_tay_vat_ly/goc_bang.rs"]
mod goc_bang;
#[path = "kiem_nam_tay3/thuoc.rs"]
mod thuoc;
#[path = "nam_tay_vat_ly/tim.rs"]
mod tim;
#[path = "nam_tay_vat_ly/tim_kiem.rs"]
mod tim_kiem;

#[path = "kiem_doi_cong/khoa.rs"]
mod khoa;
#[path = "kiem_doi_cong/nam_tay.rs"]
mod nam_tay;
#[path = "kiem_doi_cong/nen.rs"]
mod nen;
#[path = "kiem_doi_cong/v_than.rs"]
mod v_than;
#[path = "kiem_doi_cong/vai150.rs"]
mod vai150;
