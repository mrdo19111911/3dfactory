//! Tra xương theo tên VRM (qua `BoKhung::ten_vrm`, không ghi cứng tên xương nguồn). Port `chi_so`, `can`
//! của `bo_xuong/_dong_xoay.py`.

use crate::kieu::{Ben, BoKhung, LoiDong, TenVrm};

/// Chỉ số xương mang tên VRM `t`. Thiếu: `bat_buoc` → `Err(ThieuXuong([t]))`, không thì `Ok(None)`.
pub fn chi_so(k: &BoKhung, t: TenVrm, bat_buoc: bool) -> Result<Option<usize>, LoiDong> {
    match k.vrm_xuong(t) {
        Some(i) => Ok(Some(i)),
        None if bat_buoc => Err(LoiDong::ThieuXuong(vec![t])),
        None => Ok(None),
    }
}

/// Chỉ số xương bắt buộc (thiếu → `ThieuXuong`). Gọn cho `chi_so(k, t, true)`.
pub fn bat(k: &BoKhung, t: TenVrm) -> Result<usize, LoiDong> {
    k.vrm_xuong(t).ok_or_else(|| LoiDong::ThieuXuong(vec![t]))
}

/// Chỉ số xương tuỳ chọn (thiếu → None). Gọn cho `chi_so(k, t, false)`.
pub fn tuy(k: &BoKhung, t: TenVrm) -> Option<usize> {
    k.vrm_xuong(t)
}

/// Kiểm đủ xương: thiếu bất kỳ → `ThieuXuong` nêu ĐỦ các tên thiếu (theo thứ tự `ds`).
/// `dong_tac` = tên động tác (để ghi chú lỗi khi cần; `LoiDong::ThieuXuong` chỉ mang danh sách tên).
pub fn can(k: &BoKhung, ds: &[TenVrm], dong_tac: &str) -> Result<(), LoiDong> {
    let _ = dong_tac;
    let thieu: Vec<TenVrm> = ds.iter().copied().filter(|t| k.vrm_xuong(*t).is_none()).collect();
    if thieu.is_empty() {
        Ok(())
    } else {
        Err(LoiDong::ThieuXuong(thieu))
    }
}

/// Đổi tên xương bên TRÁI `t_trai` sang bên `ben` (Phai → `doi_ben()`); xương giữa giữ nguyên.
/// Thay cho cách ghép chuỗi `ben + "UpperArm"` của Python.
pub fn theo_ben(ben: Ben, t_trai: TenVrm) -> TenVrm {
    match ben {
        Ben::Trai => t_trai,
        Ben::Phai => t_trai.doi_ben(),
    }
}
