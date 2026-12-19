//! Dữ liệu giả của `xuong-dong-tac` (DONG-0.3): các khung thử (đủ ngón / không ngón / thiếu xương tuỳ chọn /
//! roll khác / thiếu bắt buộc). Khung người giả Python: 53 xương có ngón, 23 không ngón.

use crate::kieu::{BoKhung, TenVrm};
use xuong_dong::gia::khung_gia;

/// Các xương tuỳ chọn bị bỏ trong ca "thieu_tuy_chon".
pub const BO_TUY_CHON: [TenVrm; 5] =
    [TenVrm::LeftToes, TenVrm::RightToes, TenVrm::LeftShoulder, TenVrm::RightShoulder, TenVrm::Neck];

/// (tên ca, khung) để chạy mọi động tác: đủ ngón (53), không ngón (23), thiếu Toes + Shoulder + Neck (18),
/// đủ ngón với roll khác (53) — kết quả thế giới của hai ca đủ ngón phải như nhau.
pub fn cac_khung_gia() -> Vec<(&'static str, BoKhung)> {
    vec![
        ("du", khung_gia(0, true, &[])),
        ("khong_ngon", khung_gia(1, false, &[])),
        ("thieu_tuy_chon", khung_gia(2, false, &BO_TUY_CHON)),
        ("du_roll_khac", khung_gia(77, true, &[])),
    ]
}

/// Khung thiếu xương bắt buộc (leftFoot) để thử lỗi `ThieuXuong`.
pub fn khung_thieu_bat_buoc() -> BoKhung {
    khung_gia(0, false, &[TenVrm::LeftFoot])
}
