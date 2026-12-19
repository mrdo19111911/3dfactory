//! Ngưỡng dùng chung của lõi (KIEN_TRUC §5 #23). Ngưỡng so golden nằm ở `xuong_vang::nguong`.

/// Sai số cho phép của tổng trọng số da mỗi đỉnh: |Σw − 1| ≤ 1e-5 (f32 cộng 8–15 ô không đạt 1e-6 chắc chắn).
pub const TONG_TRONG_SO: f32 = 1e-5;
