//! Đợt 13 (đổi cổng da): tư thế `nam_tay` của cổng = 4 ngón dài cũ + ngón cái MỚI (`tu_the_chuan/nam_tay_cai.rs`).
//! - `trung_bit_diem_kiem`: tư thế cổng TRÙNG TỪNG BIT tư thế mà thước kiểm độc lập (`kiem_nam_tay3`, `Tay::ap_dung` với điểm
//!   `TV_P75`, phải = gương) dựng trên tư thế cũ; 4 ngón dài và mọi xương khác trùng `nam_tay_cu`.
//! - `in_so_kiem` (ignored): in số đo của thước kiểm (`kiem_nam_tay3/do_diem::in_day_du`) cho tư thế cổng MỚI và CŨ — phải
//!   tái hiện: vượt giới hạn 0,000°; lệch gương 0,000 mm; hở cái mặc định trung vị +4,73 / ×1,15 +2,51 / p75 +0,11 mm;
//!   cặp da cái × ngón xuyên 0; đầu cái → mặt đốt giữa 11,4 mm.
//! Chạy: `cargo test -p xuong-do-da --release --test nam_tay_cai_cong -- --include-ignored --nocapture --test-threads=1`.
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

use ctx::Ca;
use tim::{Tay, P};
use xuong_do_da::tu_the_chuan::nam_tay_cai::GOC_CAI_TRAI;
use xuong_do_da::tu_the_chuan::{bo_ten, CachVai};
use xuong_phu::ngon::CauHinhNgon;

/// Điểm "trung vị + p75" của kiểm độc lập (chép từ `kiem_nam_tay3.rs::TV_P75`).
const TV_P75: P = [11.6926, -0.1880, -38.8203, -0.1100, 30.9677, 0.0352, -8.1891, 47.2693, -6.8634];

fn ca() -> Ca {
    Ca::moi(&xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap(), &CauHinhNgon::default())
}

#[test]
fn trung_bit_diem_kiem() {
    assert_eq!(GOC_CAI_TRAI.concat(), TV_P75.to_vec(), "hằng góc trong src khác điểm kiểm");
    let ca = ca();
    let cu = bo_ten(&ca.nv, &["nam_tay_cu"], CachVai::KhongChiaDon).unwrap().remove(0);
    let tg = ca.dang(&cu).tg;
    let mut mong = cu.clone();
    Tay::moi(&ca, &tg, 0).ap_dung(&mut mong, &TV_P75);
    Tay::moi(&ca, &tg, 1).ap_dung(&mut mong, &tim_kiem::guong(&TV_P75));
    let moi = &ca.tt_nam;
    assert_eq!(moi.ten, "nam_tay");
    let cai: Vec<usize> = (0..2).flat_map(|s| ca.dai[s][1].clone()).collect();
    assert_eq!(cai.len(), 6);
    for b in 0..ca.nv.khung.so_xuong() {
        assert_eq!(moi.xoay[b].to_array().map(f32::to_bits), mong.xoay[b].to_array().map(f32::to_bits), "xoay xương {b}");
        assert_eq!(moi.tu_the.cuc_bo[b], mong.tu_the.cuc_bo[b], "cục bộ xương {b}");
        if !cai.contains(&b) {
            assert_eq!(moi.xoay[b], cu.xoay[b], "xương {b} không phải ngón cái mà đổi");
        }
    }
    assert_eq!(moi.vung, cu.vung, "vùng đo (30 ô) phải giữ nguyên");
    assert!(cai.iter().all(|&b| moi.xoay[b] != cu.xoay[b]));
}

/// Hai phía khớp: tư thế `nam_tay` mới của Rust = golden Python dựng độc lập (`vang_py/_sinh_da_nam_tay_moi.py`,
/// `tu_the_nam_tay_moi.npz`): xoay cục bộ |Δq| ≤ 1e-6, ma trận thế giới vị trí ≤ 1e-5 m; tư thế cũ = khoá `nam_tay_cu`.
#[test]
fn trung_golden_python() {
    let nv = chung_cong::antonia();
    let g = xuong_vang::nap::nap("da", "tu_the_nam_tay_moi").unwrap().expect("thiếu xuong/vang/da/tu_the_nam_tay_moi");
    for (ten, khoa) in [("nam_tay", "nam_tay"), ("nam_tay_cu", "nam_tay_cu")] {
        let t = bo_ten(&nv, &[ten], CachVai::KhongChiaDon).unwrap().remove(0);
        let q = g.quat(&format!("vao.xoay.{khoa}")).unwrap();
        // so thành phần (cùng dấu) bằng f64: `angle_between` f32 có nhiễu acos ~0,04° quanh 0
        let lq = (0..nv.khung.so_xuong()).map(|b| {
            let (x, y) = (t.xoay[b].as_dquat(), q[b].as_dquat());
            let y = if x.dot(y) < 0.0 { -y } else { y };
            (x - y).length()
        }).fold(0.0f64, f64::max);
        println!("{ten}: xoay cục bộ lệch golden Python max |Δq| {lq:.2e}");
        assert!(lq <= 1e-6, "{ten} {lq}");
    }
    let t = bo_ten(&nv, &["nam_tay"], CachVai::KhongChiaDon).unwrap().remove(0);
    let mut w = Vec::new();
    xuong_kieu::dong_hoc::the_gioi(&nv.khung, &t.tu_the, &mut w);
    let vang = g.mat4("ra.the_gioi.nam_tay").unwrap();
    let lv = w.iter().zip(&vang).map(|(a, b)| (a.w_axis - b.w_axis).truncate().length()).fold(0.0f32, f32::max);
    println!("nam_tay: vị trí khớp lệch golden {lv:.2e} m");
    assert!(lv <= 1e-5, "{lv}");
}

#[test]
#[ignore = "chậm: --release -- --ignored --nocapture"]
fn in_so_kiem() {
    let ca = ca();
    let cu = bo_ten(&ca.nv, &["nam_tay_cu"], CachVai::KhongChiaDon).unwrap().remove(0);
    do_diem::in_day_du("cổng MỚI", &ca, &ca.tt_nam);
    do_diem::in_day_du("cổng CŨ", &ca, &cu);
}
