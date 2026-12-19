//! "Dấu nghỉ" của Chia nhỏ (GIAO_DIEN_XUAT X-7): băm FNV-1a 64 các trường của `DuAn` quyết định HÌNH NGHỈ của da và
//! vải. `ChiaCanh` lập lại bảng chia khi dấu này đổi và đã yên đủ khung. Hàm nhận `DuAn` THẬT của app, không phải
//! bản đã `phu_mat_song` (chớp mắt tự nhiên đổi mí mỗi khung nhưng không phải hình nghỉ).
//!
//! ĐÃ GỒM (đổi một trong các trường này thì đỉnh da / vải ở tư thế nghỉ đổi):
//! - `than`: thanh dáng người (tên + bit f32, duyệt `BTreeMap` theo khoá nên tất định);
//! - `mat`: núm ARKit + thanh hình mặt / biểu cảm do người dùng đặt;
//! - `nut_gat_tay`: nút gạt chỉnh tay.
//!
//! ĐÃ LOẠI: `phien_ban`, `toc` (tóc không chia), `do_mac` (mặc / cởi đồ đổi id lưới nên `ChiaCanh` đã lập lại),
//! `clip`, `giay`, `xoay_tay` (tư thế, không phải hình nghỉ: phát clip giữ bảng), `may_quay`, `cai_dat` (cách gắn da,
//! mô phỏng vải), `co_nguoi` (phóng đều, ngưỡng góc không đổi), `ngoai_hinh` (màu), `do_lot` (màu / bật), `tham_so`
//! (tóc, ánh sáng).
use crate::kieu::DuAn;
use std::collections::BTreeMap;

const GOC: u64 = 0xcbf2_9ce4_8422_2325;
const NGUYEN_TO: u64 = 0x0000_0100_0000_01b3;

fn bam(mut h: u64, byte: &[u8]) -> u64 {
    for b in byte {
        h = (h ^ u64::from(*b)).wrapping_mul(NGUYEN_TO);
    }
    h
}

/// Băm một map: số phần tử rồi từng (khoá, độ dài khoá, bit f32); `nhan` ngăn trộn lẫn hai map.
fn bam_map(mut h: u64, nhan: u8, m: &BTreeMap<String, f32>) -> u64 {
    h = bam(h, &[nhan]);
    h = bam(h, &(m.len() as u64).to_le_bytes());
    for (k, v) in m {
        h = bam(h, &(k.len() as u64).to_le_bytes());
        h = bam(h, k.as_bytes());
        h = bam(h, &v.to_bits().to_le_bytes());
    }
    h
}

/// Dấu nghỉ của dự án (xem đầu tệp: trường nào gồm / loại).
pub fn dau_nghi(d: &DuAn) -> u64 {
    let h = bam_map(GOC, 1, &d.than);
    let h = bam_map(h, 2, &d.mat);
    bam_map(h, 3, &d.nut_gat_tay)
}
