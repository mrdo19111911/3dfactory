//! KIỂM ĐỘC LẬP vòng 3: nắm tay `nam_tay_vat_ly` (miền DA). Chỉ ĐO/in số. Phần việc A (tái hiện 2 điểm), B (tìm kín nhất + bỏ ràng
//! buộc), C (ngón cái tì cạnh trỏ), D (độ nhạy/4 cấu hình + 9 góc đề xuất), E (bảng ô /30).
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_nam_tay3 -- --ignored --nocapture --test-threads=1 <tên>`
#![allow(dead_code)]

mod chung_cong;
#[path = "nam_tay_vat_ly/ban_kinh.rs"]
mod ban_kinh;
#[path = "nam_tay_vat_ly/capsule.rs"]
mod capsule;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_vat_ly/da_phat.rs"]
mod da_phat;
#[path = "nam_tay_vat_ly/danh_doi.rs"]
mod danh_doi;
#[path = "nam_tay_vat_ly/do_bang.rs"]
mod do_bang;
#[path = "nam_tay_vat_ly/goc_bang.rs"]
mod goc_bang;
#[path = "nam_tay_vat_ly/tim.rs"]
mod tim;
#[path = "nam_tay_vat_ly/tim_kiem.rs"]
mod tim_kiem;
#[path = "kiem_nam_tay3/do_diem.rs"]
mod do_diem;
#[path = "kiem_nam_tay3/thuoc.rs"]
mod thuoc;
#[path = "kiem_nam_tay3/tim_doc_lap.rs"]
mod tim_doc_lap;
#[path = "kiem_nam_tay3/phan_b.rs"]
mod phan_b;
#[path = "kiem_nam_tay3/phan_d.rs"]
mod phan_d;

use ctx::Ca;
use do_diem::*;
use thuoc::*;
use tim::{Tay, P};
use xuong_phu::ngon::CauHinhNgon;

/// Hai điểm của tác giả (CMC xoắn,gập,dạng | MCP | IP; tay trái) — in bằng `a0_in_diem_tac_gia`.
const TV: P = [-12.9002, -1.3438, -34.3533, 13.4639, 44.5789, 12.1899, 3.0372, 35.1238, 3.3939];
const TV_P75: P = [11.6926, -0.1880, -38.8203, -0.1100, 30.9677, 0.0352, -8.1891, 47.2693, -6.8634];
/// Điểm người kiểm đề xuất (điền sau phần B).
const PROP: P = [0.0; 9];

pub fn ca_cau_hinh(i: usize) -> Ca {
    let cs = cac_cau_hinh();
    Ca::moi(&cs[i].1, &cs[i].2)
}

#[test]
#[ignore = "chậm"]
fn a0_in_diem_tac_gia() {
    let (cd, cg) = (ca_cau_hinh(0), ca_cau_hinh(1));
    let tg = cg.dang(&cg.tt_nam).tg;
    let tv = vec![("tv mặc định".to_string(), cd.bk.clone()), ("tv GOC_GON".to_string(), cg.bk.clone())];
    let mut tat = tv.clone();
    tat.push(("p75 mặc định".to_string(), ban_kinh::phan_vi(&cd, 0.75)));
    tat.push(("p75 GOC_GON".to_string(), ban_kinh::phan_vi(&cg, 0.75)));
    for d in danh_doi::duong(&cg, &tg, &tv, &tat) {
        println!("A0 [{}] khả thi {} xa {:.2} mm góc {:.2}° p = {:.4?}", d.nhan, d.g[0].kha_thi, d.g[0].xa * 1e3, d.g[0].goc, d.g[0].p);
    }
}

#[test]
#[ignore = "chậm"]
fn a_tai_hien() {
    for (ten, p) in [("CHỈ-TV", TV), ("TV+P75", TV_P75)] {
        for i in 0..4 {
            let ca = ca_cau_hinh(i);
            println!("=== A [{ten}] cấu hình {}", cac_cau_hinh()[i].0);
            let t = dung_tu_p(&ca, &p);
            in_day_du(ten, &ca, &t);
            if i == 1 { let c = ca.tt_nam.clone(); in_day_du("cổng", &ca, &c) }
        }
    }
}

#[test]
#[ignore = "chậm"]
fn b_tim_doc_lap() {
    phan_b::chay();
}

#[test]
#[ignore = "chậm"]
fn d_e_de_xuat() {
    let p: P = std::env::var("PROP").ok().map(|x| { let v: Vec<f64> = x.split(',').map(|y| y.trim().parse().unwrap()).collect(); std::array::from_fn(|i| v[i]) }).unwrap_or(PROP);
    phan_d::chay("PROP", &p);
}

#[test]
#[ignore = "chậm"]
fn d_e_diem_tac_gia() {
    phan_d::chay("TV", &TV);
    phan_d::chay("TV+P75", &TV_P75);
}

#[test]
#[ignore = "chậm"]
fn d_tim_4_cau_hinh() {
    let ls: usize = std::env::var("LS").ok().and_then(|x| x.parse().ok()).unwrap_or(40);
    for (le, lui) in [(1.0, 2.0), (1.0, 5.0), (0.5, 2.0), (2.0, 2.0)] { phan_b::tim_4(le, ls, tim_doc_lap::Muc::Xa, lui) }
}
