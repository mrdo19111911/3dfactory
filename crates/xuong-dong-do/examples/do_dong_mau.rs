//! `cargo run -p xuong-dong-do --example do_dong_mau`: thử khói bảng PASS/FAIL trên bộ sinh giả
//! `xuong_dong::gia::DongTacGia`, thoát mã ≠ 0 nếu có FAIL. `xuong-dong-do` không được phụ thuộc
//! `xuong-dong-tac`, nên bản chạy MỌI động tác thật (+ SVG) là `cargo run -p xuong-dong-tac --example do_dong`.

use xuong_dong::gia::{khung_gia, DongTacGia};
use xuong_dong_do::kieu::*;

fn main() {
    let k = khung_gia(0, true, &[]);
    let ds: Vec<Box<dyn BoSinhDongTac>> = vec![Box::new(DongTacGia)];
    let mut bang = Vec::new();
    for bs in &ds {
        match bs.sinh(&k, &ThamSo::moi(30.0)) {
            Ok(ra) => {
                let (ket_qua, dat) = do_tat_ca(&k, &ra, &nguong_cho(bs.ten()));
                bang.push(DongBaoCao { ten: bs.ten().to_string(), ket_qua, dat });
            }
            Err(e) => eprintln!("{}: {e}", bs.ten()),
        }
    }
    print!("{}", bang_bao_cao(&bang));
    if bang.iter().any(|d| !d.dat) {
        std::process::exit(1);
    }
}
