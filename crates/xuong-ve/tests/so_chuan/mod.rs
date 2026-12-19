//! So ảnh vừa vẽ với ảnh chuẩn đã duyệt `kiem/anh_chuan/xem/<ten>` — cùng cách/ngưỡng như `kiem_xem_6_2`:
//! kênh lệch > 8/255 tính là điểm lệch, tỉ lệ điểm lệch ≤ 0,5 %. KHÔNG ghi/sửa ảnh chuẩn.
#![allow(dead_code)]

use std::path::PathBuf;

use xuong_ve::kieu::AnhRgba8;

/// Trả tỉ lệ lệch (0..1) ở ngưỡng kênh 8/255; in một dòng; panic nếu > 0,5 % hoặc thiếu ảnh chuẩn.
pub fn so_chuan(a: &AnhRgba8, ten: &str) -> f64 {
    let tag = "so_chuan";
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_chuan/xem").join(ten);
    let chuan = xuong_anh::png::doc_png(&std::fs::read(&p).unwrap_or_else(|e| panic!("thiếu ảnh chuẩn {p:?}: {e}"))).unwrap();
    let so = xuong_anh::so::so_anh(a, &chuan, 8).unwrap();
    let so0 = xuong_anh::so::so_anh(a, &chuan, 0).unwrap();
    println!("[{tag}] so ảnh chuẩn {ten}: lệch {:.4} % điểm (kênh 8/255; ngưỡng 0: {:.4} %)", so.ti_le_lech * 100.0, so0.ti_le_lech * 100.0);
    assert!(so.ti_le_lech <= 0.005, "{ten}: lệch ảnh chuẩn {:.3} % > 0,5 %", so.ti_le_lech * 100.0);
    so.ti_le_lech
}
