//! ĐỀ XUẤT ngưỡng lồi/lõm cho háng 90°, ngồi xổm, vai 150° (miền DA; CHỈ ĐO + ĐỀ XUẤT, không đổi src/ngưỡng/nền/golden).
//! - `do_loi`   : (1) lồi/lõm thật của các ô đùi/cánh tay ở app, app+GOC_GON, mốc; N v6 có chấm không; (4) tác động P/N /67 của đề xuất lớp (i).
//! - `pha_loi`  : (2ii) số đo mới "lệch pháp tuyến da phía thân" (vs da LBS thuần) 17 tư thế + cấy lún/phồng; (3) phá thử trước/sau; tác động lớp (ii).
//! Cần `MOC_THU_MUC` (mốc). Ghi markdown vào `NL_MD` nếu đặt.
//! Chạy: `MOC_THU_MUC=... cargo test -p xuong-do-da --release --test nguong_loi -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "nguong_loi/de_xuat.rs"]
mod de_xuat;
#[path = "nguong_loi/do_loi.rs"]
mod do_loi;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;
#[path = "nguong_loi/pha.rs"]
mod pha;
#[path = "nguong_loi/phap.rs"]
mod phap;
#[path = "nguong_loi/sv.rs"]
mod sv;

fn ghi(md: &str) {
    println!("{md}");
    if let Ok(p) = std::env::var("NL_MD") {
        std::fs::write(&p, md).expect("ghi md");
        println!("ĐÃ GHI {p}");
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn do_loi() {
    ghi(&do_loi::chay());
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn pha_loi() {
    ghi(&pha::chay());
}
