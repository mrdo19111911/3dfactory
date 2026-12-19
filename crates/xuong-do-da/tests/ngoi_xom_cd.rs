//! Bẹp đùi khi NGỒI XỔM (DA-5.2 đợt 14): chẩn đoán bằng đúng thước cổng P (LBS, k = 6, `CauHinhCong::default()`).
//! - `nx_tat_nhom`: app mặc định, #14, không xương phụ (B_LBS), tắt từng nhóm (xoắn / bản lề / khớp cầu / khớp cầu háng);
//!   mốc rig gốc B_GOC / B_GOC_LBS nếu có `MOC_THU_MUC`. Mỗi biến thể: P, ô chi dưới, soi bẹp ô ngồi xổm đùi T.
//! - `nx_quet_20`: quét ứng viên `CauHinhPhu20` (`NX_QUET="rong,vong,tran_dai,k_tran;…"`).
//! Chạy: `cargo test -p xuong-do-da --release --test ngoi_xom_cd -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "ngoi_xom_cd/bien.rs"]
mod bien;
#[allow(dead_code)]
#[path = "moc_tham_chieu/gan_goc.rs"]
mod gan_goc;
#[allow(dead_code)]
#[path = "moc_tham_chieu/nap.rs"]
mod nap;
#[path = "ngoi_xom_cd/soi.rs"]
mod soi;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

fn do_mot(ten: &str, nv: &NhanVat, tao: &dyn Fn(&NhanVat) -> Box<dyn GanDa>, phu: &[Box<dyn XuongPhu>]) {
    let t = std::time::Instant::now();
    let kq = chay_cong_k(nv, tao, phu, CapCong::P, &CauHinhCong::default());
    let dat = kq.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("== {ten}: P {dat}/{} |V thân−1| {:.4} lệch T/P {:.3} mm chung trượt {:?} ({} xương, {:.0} s)", kq.o.len(),
             kq.the_tich_than, kq.lech_trai_phai_mm, kq.chung.truot, nv.khung.so_xuong(), t.elapsed().as_secs_f64());
    bien::in_o_chi_duoi(&kq);
    soi::soi_bep(nv, tao, phu, "ngoi_xom", "thigh.L");
    soi::soi_bep(nv, tao, phu, "hang_90", "thigh.L");
    soi::k_cau(nv, "thigh.L");
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn nx_tat_nhom() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let khong: Vec<Box<dyn XuongPhu>> = Vec::new();
    for (ten, nv, co) in bien::tat_tung_nhom(&goc) {
        do_mot(&ten, &nv, &lbs, if co { &phu } else { &khong });
    }
    if std::env::var("MOC_THU_MUC").is_ok() {
        let tron = |n: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(n, true)) };
        let lbs_goc = |n: &NhanVat| -> Box<dyn GanDa> { Box::new(nap::gan_goc(n, false)) };
        do_mot("B_GOC (rig gốc + DQS trộn)", &goc, &tron, &khong);
        do_mot("B_GOC_LBS (rig gốc, LBS)", &goc, &lbs_goc, &khong);
        let dqs = |n: &NhanVat| -> Box<dyn GanDa> {
            let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
            g.chuan_bi(n);
            g
        };
        do_mot("B_DQS", &goc, &dqs, &khong);
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn nx_quet_20() {
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    for (ten, nv, _) in bien::quet_20(&goc) {
        do_mot(&ten, &nv, &lbs, &phu);
    }
}
