//! Dữ liệu giả: chạy một vùng trên đầu giả của `xuong_mat::gia` với mọi núm của vùng = 1.

use crate::kieu::{RaVung, Trs, VungMat};
use xuong_mat::kieu::Muc;
use xuong_mat::gia::dau_gia;

/// Dựng vùng trên đầu giả rồi lái mọi núm của vùng ở w = 1. Trả (kết quả dựng, tư thế xương).
pub fn chay_thu(v: &dyn VungMat) -> (RaVung, Vec<Trs>) {
    let g = dau_gia();
    let ra = v.dung(&g.vao(Muc::Phim)).expect("vùng dựng được trên đầu giả");
    let mut w = [0.0f32; 52];
    v.nut().iter().for_each(|n| w[n.chi_so()] = 1.0);
    let mut tt = vec![Trs::DON_VI; ra.xuong.len()];
    v.lai(&ra, &w, &mut tt);
    (ra, tt)
}

/// Kiểm chung cho test từng vùng: da đủ đỉnh, tổng trọng số 1, có xương chuyển động.
pub fn kiem_vung(v: &dyn VungMat) {
    let (ra, tt) = chay_thu(v);
    let n = dau_gia().nv.dinh.len();
    assert_eq!(ra.da.so_dinh(), n);
    for i in 0..n {
        let s: f32 = ra.da.hang(i).1.iter().sum();
        assert!((s - 1.0).abs() < 1e-5, "đỉnh {i}: {s}");
    }
    assert!(!v.nut().is_empty());
    assert!(tt.iter().any(|t| *t != Trs::DON_VI), "{:?} không lái xương nào", v.ten());
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::moi::VungMoi;

    #[test]
    fn chay_vung_moi() {
        kiem_vung(&VungMoi);
    }
}
