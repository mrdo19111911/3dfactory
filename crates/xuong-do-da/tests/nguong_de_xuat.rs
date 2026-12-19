//! ĐỀ XUẤT rà ngưỡng mức P của cổng da (CHỈ ĐO + MÔ PHỎNG, không đổi ngưỡng/cổng/tư thế/golden).
//! - `mo_phong`: chạy CỔNG P thật (`chay_cong_k`, k = 6) cho app (mặc định, + GOC_GON, + GOC_GON + DE_XUAT_CAI) và các mốc
//!   tham chiếu (A14, AV1, B_LBS, B_DQS, B_GOC, B_GOC_LBS, C_A18, C_A18_DQS), đo lại từng ô bằng đúng thước cổng (kiểm trùng),
//!   rồi chấm lại bằng bảng "mức A" (`bang_a.rs`) và bảng "mức B" (`bang_b.rs`, số đo thêm `do_them.rs`).
//! - `pha_thu`: phá thử lưới thật (Antonia, app + GOC_GON) và chấm bằng ngưỡng cũ / mức A / mức B.
//! Cần `MOC_THU_MUC` (npz của `vang_py/_moc_tham_chieu*.py`, như `moc_tham_chieu`). `ND_MD` = file ghi bảng chi tiết.
//! Chạy: `cargo test -p xuong-do-da --release --test nguong_de_xuat -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[path = "moc_tham_chieu/nap.rs"]
mod nap;
#[path = "nguong_de_xuat/bang_a.rs"]
mod bang_a;
#[path = "nguong_de_xuat/bang_b.rs"]
mod bang_b;
#[path = "nguong_de_xuat/chay.rs"]
mod chay;
#[path = "nguong_de_xuat/do_them.rs"]
mod do_them;
#[path = "nguong_de_xuat/in_bang.rs"]
mod in_bang;
#[path = "nguong_de_xuat/pha.rs"]
mod pha;

use chay::KetQua;
use chung_cong::{antonia, lbs};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

fn dqs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
    g.chuan_bi(nv);
    g
}

/// app + GOC_GON (`them_vao2`, như `ngon_cai_cong`) và app + GOC_GON + ứng viên ngón cái `DE_XUAT_CAI`.
pub fn app_ngon(app: &NhanVat, cai: bool) -> NhanVat {
    use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2};
    use xuong_phu::ngon_cai::{them_vao, CauHinhNgonCai};
    let co_so = CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() };
    let ch = if cai { CauHinhNgonCai { co_so, ..CauHinhNgonCai::DE_XUAT_CAI } } else { CauHinhNgonCai { co_so, ..Default::default() } };
    them_vao(app, &ch).expect("ngón")
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1; cần MOC_THU_MUC"]
fn mo_phong() {
    // hồ sơ theo thước lồi/lõm CŨ (trước vung_ke, đợt 14): cổng và đường đo lại (chuan_bi_vung trần) cùng không lọc chuỗi kề
    xuong_do_da::cong::vung_ke::voi_thuoc_ke_cu(mo_phong_cu);
}

fn mo_phong_cu() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = app_ngon(&app, false);
    let app_c = app_ngon(&app, true);
    let nv14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("#14");
    let a14 = nap::da_python(&nv14, "phu14_antonia_f32");
    let v1 = xuong_phu::chuoi::them_chuoi(&goc, &phu).expect("V1");
    let av1 = nap::da_python(&v1, "phu_antonia");
    let a18 = nap::nhan_vat("moc_a18");
    let goc_tron = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, true)) };
    let goc_lbs = |nvk: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(nvk, false)) };
    let ds: Vec<KetQua> = vec![
        chay::chay("APP", &app, &lbs, &phu),
        chay::chay("APP_E", &app_e, &lbs, &phu),
        chay::chay("APP_E_CAI", &app_c, &lbs, &phu),
        chay::chay("A14", &a14, &lbs, &phu),
        chay::chay("AV1", &av1, &lbs, &phu),
        chay::chay("B_LBS", &goc, &lbs, &khong),
        chay::chay("B_DQS", &goc, &dqs, &khong),
        chay::chay("B_GOC", &goc, &goc_tron, &khong),
        chay::chay("B_GOC_LBS", &goc, &goc_lbs, &khong),
        chay::chay("C_A18", &a18, &lbs, &khong),
        chay::chay("C_A18_DQS", &a18, &dqs, &khong),
    ];
    let md = in_bang::tat_ca(&ds);
    println!("{}", md.0);
    if let Ok(p) = std::env::var("ND_MD") {
        std::fs::write(&p, format!("{}\n{}", md.0, md.1)).expect("ghi md");
        println!("ĐÃ GHI {p}");
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn pha_thu() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let app = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let app_e = app_ngon(&app, false);
    let md = pha::tat_ca(&app_e, &phu);
    println!("{md}");
    if let Ok(p) = std::env::var("ND_PHA_MD") {
        std::fs::write(&p, &md).expect("ghi md");
        println!("ĐÃ GHI {p}");
    }
}
