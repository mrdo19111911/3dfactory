//! NGƯỜI KIỂM ĐỘC LẬP bảng đề xuất rà ngưỡng P (da). CHỈ ĐO: không đổi src/, ngưỡng, cổng. `#[ignore]`.
//! - `ap_bang`: áp mức A/B (viết lại độc lập) lên 3 cấu hình app, in ô trượt, dải nếp.
//! - `moc_mat_do`: mật độ tam giác + đối xứng của mốc A18 so với Antonia (cần MOC_THU_MUC).
//! - `pha_thu`: phá thử lưới thật (biến dạng tự viết) trên bảng cũ / A / B.
//! Chạy: `MOC_THU_MUC=... KN_MD=<file> cargo test -p xuong-do-da --release --test kiem_nguong -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "kiem_nguong/ap.rs"]
mod ap;
#[path = "kiem_nguong/bang.rs"]
mod bang;
#[path = "kiem_nguong/ctx.rs"]
mod ctx;
#[path = "kiem_nguong/moc.rs"]
mod moc;
#[path = "kiem_nguong/nhay.rs"]
mod nhay;
#[path = "kiem_nguong/pha.rs"]
mod pha;
#[path = "kiem_nguong/pha_xuyen.rs"]
mod pha_xuyen;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;

use chung_cong::{antonia, lbs};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub fn app_ngon(app: &NhanVat, cai: bool) -> NhanVat {
    use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
    use xuong_phu::ngon_cai::{them_vao, CauHinhNgonCai};
    let co_so = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    let ch = if cai { CauHinhNgonCai { co_so, ..CauHinhNgonCai::DE_XUAT_CAI } } else { CauHinhNgonCai { co_so, ..Default::default() } };
    them_vao(app, &ch).expect("ngón")
}

fn ghi(md: &str, bien: &str) {
    println!("{md}");
    if let Ok(p) = std::env::var(bien) {
        std::fs::write(&p, md).expect("ghi md");
    }
}

#[test]
#[ignore = "nặng"]
fn ap_bang() {
    // hồ sơ theo thước lồi/lõm CŨ (trước vung_ke, đợt 14): cổng và đường đo lại (chuan_bi_vung trần) cùng không lọc chuỗi kề
    xuong_do_da::cong::vung_ke::voi_thuoc_ke_cu(ap_bang_cu);
}

fn ap_bang_cu() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let mut md = String::from("## Áp mức A/B độc lập (cổng P thật, k = 6)\n");
    ap::ap_bang("APP", &app, &lbs, &phu, &mut md);
    ap::ap_bang("APP_E", &app_ngon(&app, false), &lbs, &phu, &mut md);
    ap::ap_bang("APP_E_CAI", &app_ngon(&app, true), &lbs, &phu, &mut md);
    ghi(&md, "KN_AP_MD");
}

#[test]
#[ignore = "nặng; cần MOC_THU_MUC"]
fn moc_mat_do() {
    ghi(&moc::chay(), "KN_MOC_MD");
}

#[test]
#[ignore = "nặng"]
fn pha_thu() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = app_ngon(&app, false);
    let mut md = pha::tat_ca(&app_e, &phu);
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    md.push_str(&pha::lbs_thuan(&goc, &khong));
    ghi(&md, "KN_PHA_MD");
}

#[test]
#[ignore = "nặng; cần MOC_THU_MUC"]
fn nhay_dai() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let mut md = String::from("## Độ nhạy B1 theo w\n");
    nhay::quet_w("APP_E_CAI", &app_ngon(&app, true), &phu, &mut md);
    nhay::quet_w("APP", &app, &phu, &mut md);
    nhay::quet_w("B_LBS", &goc, &khong, &mut md);
    nhay::quet_w("C_A18", &nap::nhan_vat("moc_a18"), &khong, &mut md);
    let cx = ctx::Ctx::moi(&app_ngon(&app, false), &lbs, &phu);
    nhay::ep_mang(&cx, &mut md);
    ghi(&md, "KN_NHAY_MD");
}
