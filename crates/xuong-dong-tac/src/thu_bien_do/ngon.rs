//! Đoạn thử nắm tay (chỉ khi có ngón): `_nam` của `_dong_thu.py`.

use std::ops::Range;

use super::ban_le::kiem_doan;
use crate::kieu::{nam_tay, Ben, BoKhung, ChuyenDong, LoiDong};

/// Nắm tay hai bên theo tiến độ `p` (mức nắm = p); trả góc danh nghĩa đốt gần ngón trỏ p · 80°.
pub fn nam(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    kiem_doan(cd, &sl, p)?;
    for ben in [Ben::Trai, Ben::Phai] {
        for (i, f) in sl.clone().enumerate() {
            nam_tay(k, cd, f, ben, p[i]);
        }
    }
    Ok(p.iter().map(|x| x * 80.0).collect())
}
