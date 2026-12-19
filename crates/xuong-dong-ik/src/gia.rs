//! Dữ liệu giả của `xuong-dong-ik` (DONG-0.3): ca IK hai đoạn (trong tầm / ngoài tầm / sát gốc) và đích cổ
//! chân đứng yên hoặc trượt đều.

use crate::kieu::{Ben, BoKhung, TenVrm, TRUOC, V3};

/// Một ca IK hai đoạn: (gốc, đích, dai1, dai2, hướng gập). Đích TRONG tầm: |a−b| < |đích−gốc| < a+b.
pub fn ca_hai_doan_gia() -> (V3, V3, f64, f64, V3) {
    (V3::new(0.1, 1.0, 0.0), V3::new(0.1, 0.2, 0.05), 0.42, 0.40, V3::Z)
}

/// Ca đích NGOÀI tầm: |đích−gốc| = 1,0 m > a + b = 0,82 m (IK phải duỗi thẳng về phía đích).
pub fn ca_hai_doan_ngoai_tam() -> (V3, V3, f64, f64, V3) {
    (V3::new(0.1, 1.0, 0.0), V3::new(0.1, 0.0, 0.0), 0.42, 0.40, V3::Z)
}

/// Ca đích SÁT gốc: |đích−gốc| = 0,01 m < |a − b| = 0,02 m (IK phải gập hết cỡ, không NaN).
pub fn ca_hai_doan_sat_goc() -> (V3, V3, f64, f64, V3) {
    (V3::new(0.1, 1.0, 0.0), V3::new(0.1, 0.99, 0.0), 0.42, 0.40, V3::Z)
}

/// Đích cổ chân đứng yên tại vị trí nghỉ (`so_khung` lần) của chân `ben`; thiếu Foot → rỗng.
pub fn dich_co_chan_nghi(k: &BoKhung, ben: Ben, so_khung: usize) -> Vec<V3> {
    let t = xuong_dong::tra_xuong::theo_ben(ben, TenVrm::LeftFoot);
    match k.vrm_xuong(t) {
        Some(i) => vec![xuong_dong::huong::dau_nghi(k, i); so_khung],
        None => Vec::new(),
    }
}

/// Đích cổ chân trượt đều theo TRUOC từ vị trí nghỉ tới thêm `quang_m` ở khung cuối (thiếu Foot → rỗng).
pub fn dich_co_chan_truot(k: &BoKhung, ben: Ben, so_khung: usize, quang_m: f64) -> Vec<V3> {
    let goc = dich_co_chan_nghi(k, ben, so_khung);
    let mau = so_khung.saturating_sub(1).max(1) as f64;
    goc.into_iter().enumerate().map(|(f, p)| p + TRUOC * (quang_m * f as f64 / mau)).collect()
}
