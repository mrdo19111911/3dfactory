//! NGƯỜI KIỂM ĐỘC LẬP đề xuất ngưỡng lồi/lõm háng 90°, ngồi xổm, vai 150° + số đo lệch pháp tuyến phía thân (tự cài lại, không chép code tác giả).
//! - `kiem_ab`: (a) N có chấm lồi/lõm ô đùi+vai 150 không; (b) lồi/lõm thật, độ nhạy k, P /67 trước/sau lớp (i).
//! - `kiem_c` : (c) số đo lệch pháp tuyến: cỡ tập, ổn định bit, lệch của các ứng viên xương phụ (3 cách tham chiếu).
//! - `kiem_d` : (d) phá thử độc lập (pháp tuyến / tiếp tuyến / trượt cầu; nhiều cỡ mảng, nhiều vị trí).
//! Cần `MOC_THU_MUC`. Ghi markdown ra `KNL_DIR/<tên>.md` nếu đặt. Chạy: `--release --test kiem_nguong_loi -- --ignored --nocapture <tên>`.
#![allow(dead_code)]

mod chung_cong;
#[path = "kiem_nguong_loi/ab.rs"]
mod ab;
#[path = "kiem_nguong_loi/doi.rs"]
mod doi;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;
#[path = "kiem_nguong_loi/o.rs"]
mod o;
#[path = "kiem_nguong_loi/pha.rs"]
mod pha;
#[path = "kiem_nguong_loi/phap.rs"]
mod phap;
#[path = "kiem_nguong_loi/ung.rs"]
mod ung;

fn ghi(ten: &str, md: &str) {
    println!("{md}");
    if let Ok(d) = std::env::var("KNL_DIR") {
        std::fs::write(format!("{d}/{ten}.md"), md).expect("ghi md");
    }
}

#[test]
#[ignore = "nặng; cần MOC_THU_MUC"]
fn kiem_ab() {
    ghi("ab", &ab::chay());
}

#[test]
#[ignore = "nặng; cần MOC_THU_MUC"]
fn kiem_c() {
    ghi("c", &ung::chay());
}

#[test]
#[ignore = "nặng; cần MOC_THU_MUC"]
fn kiem_d() {
    ghi("d", &pha::chay());
}
