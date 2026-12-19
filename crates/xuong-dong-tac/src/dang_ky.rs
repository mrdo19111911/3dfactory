//! Đăng ký động tác: danh sách đủ 7 bộ sinh (GD sinh thanh trượt, app gọi `sinh`).

use crate::kieu::{BoSinhDongTac, Chay, DiBo, DungNghi, Ngoi, QuayNguoi, Tho, ThuBienDo};

/// 7 bộ sinh theo thứ tự: di_bo, tho, thu_bien_do, dung_nghi, chay, ngoi, quay_nguoi.
pub fn danh_sach() -> Vec<Box<dyn BoSinhDongTac>> {
    // DONG-4.5: đủ 7 bộ sinh; mỗi bộ tự kiểm tham số (`ThamSo::kiem`) và xương bắt buộc (`can`) — xem tests/dang_ky.rs.
    vec![
        Box::new(DiBo),
        Box::new(Tho),
        Box::new(ThuBienDo),
        Box::new(DungNghi),
        Box::new(Chay),
        Box::new(Ngoi),
        Box::new(QuayNguoi),
    ]
}
