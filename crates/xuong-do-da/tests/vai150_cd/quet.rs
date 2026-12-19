//! Thước cổng P + N so với #14 cho quét ứng viên #17 (dời nguyên văn từ `vai150_cd.rs`).

use crate::chung_cong::lbs;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong};
use xuong_kieu::kieu::*;

pub const O_VAI: [(&str, &str); 4] = [("vai_90", "upper_arm.L"), ("vai_90", "upper_arm.R"), ("vai_150", "upper_arm.L"), ("vai_150", "upper_arm.R")];

/// (hướng xấu: +1 cao tệ, −1 thấp tệ, 0 xa 1 tệ; sàn; giá trị) — cùng luật "tệ hơn > 5 %" với `bang_16.rs`.
pub fn chi_so_so(c: &ChiSo) -> [(i8, f64, f64); 11] {
    [(0, 0.02, c.v_v0 as f64), (-1, 0.1, c.r_r0 as f64), (1, 1.0, c.lat as f64), (1, 1.0, c.xuyen_them as f64),
     (1, 1.0, c.nep_moi as f64), (1, 1.0, c.gian2 as f64), (1, 1.0, c.bep05 as f64), (1, 0.1, c.canh_max as f64),
     (-1, 0.1, c.canh_min as f64), (1, 1.0, c.loi_mm as f64), (-1, 1.0, c.lom_mm as f64)]
}
pub const TEN_CS: [&str; 11] = ["V", "r", "lat", "xuyen", "nep", "gian2", "bep05", "cmax", "cmin", "loi", "lom"];

pub fn te_hon(h: i8, san: f64, a: f64, b: f64) -> bool {
    let doi = (b - a).abs() > 0.01 * a.abs().max(b.abs()).max(1e-9) && (b - a).abs() > 1e-6;
    let (xa, xb, r) = if h == 0 { ((a - 1.0).abs(), (b - 1.0).abs(), (a - 1.0).abs().max(san)) } else { (a, b, a.abs().max(san)) };
    doi && (if h == 0 { xb - xa } else { h as f64 * (xb - xa) }) > 0.05 * r
}

/// So `b` với nền `a` (#14): (số đạt, ô trượt mới, (ô, chỉ số) tệ hơn > 5 %).
pub fn so(a: &KetQuaCong, b: &KetQuaCong) -> (usize, Vec<String>, Vec<String>) {
    let mut moi = Vec::new();
    let mut te = Vec::new();
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() { moi.push(format!("{}/{}{:?}", x.tu_the, x.vung, y.truot)); }
        let (ca, cb) = (chi_so_so(&x.chi_so), chi_so_so(&y.chi_so));
        for j in (0..11).filter(|&j| te_hon(ca[j].0, ca[j].1, ca[j].2, cb[j].2)) {
            te.push(format!("{}/{}:{} {:.3}->{:.3}", x.tu_the, x.vung, TEN_CS[j], ca[j].2, cb[j].2));
        }
    }
    (b.o.iter().filter(|o| o.truot.is_empty()).count(), moi, te)
}

pub fn in_bien_the(ten: &str, nv: &NhanVat, n14: &[KetQuaCong; 2]) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let kq = [CapCong::P, CapCong::N].map(|c| chay_cong_k(nv, &lbs, &phu, c, &CauHinhCong::default()));
    for (i, cap) in ["P", "N"].iter().enumerate() {
        let (d, moi, te) = so(&n14[i], &kq[i]);
        println!("Q {ten:22} {cap} {d}/67 | lech_TP {:.3} | cat_k_w {:?} | truot_moi {} {:?} | te_hon5 {} {:?}", kq[i].chung.lech_trai_phai_mm,
                 kq[i].chung.cat_k.as_ref().map(|c| c.w_cat_max), moi.len(), moi, te.len(), te);
    }
    for (t, v) in O_VAI {
        let o = kq[0].o.iter().find(|o| o.tu_the == t && o.vung == v).unwrap();
        let c = &o.chi_so;
        println!("   {t}/{v} V {:.3} bep {} gian2 {} cmin {:.3} cmax {:.2} loi {:.2} lom {:.2} | P {:?}", c.v_v0, c.bep05, c.gian2,
                 c.canh_min, c.canh_max, c.loi_mm, c.lom_mm, o.truot);
    }
}
