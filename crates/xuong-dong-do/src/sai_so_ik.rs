//! Đo sai số IK: khoảng cách giữa đầu xương và đích theo khung (FK f64).

use crate::kieu::{BoKhung, ChuyenDong, V3};
use xuong_dong::xoay_tg::the_gioi_d;

/// max theo khung |đầu xương `xuong` − `dich[f]`| (m). `dich` dài ≠ cd.so_khung, chỉ số xương ngoài phạm vi, hoặc
/// điểm không hữu hạn → NaN (không panic, không ra số đẹp). Clip 0 khung → 0.
pub fn sai_so_diem(k: &BoKhung, cd: &ChuyenDong, xuong: usize, dich: &[V3]) -> f64 {
    if dich.len() != cd.so_khung || xuong >= k.so_xuong() || cd.xoay.len() < cd.so_khung * k.so_xuong() {
        return f64::NAN;
    }
    let mut m = 0.0f64;
    for (f, d) in dich.iter().enumerate() {
        let e = (the_gioi_d(k, cd, f)[xuong].w_axis.truncate() - *d).length();
        if !e.is_finite() {
            return f64::NAN;
        }
        m = m.max(e);
    }
    m
}
