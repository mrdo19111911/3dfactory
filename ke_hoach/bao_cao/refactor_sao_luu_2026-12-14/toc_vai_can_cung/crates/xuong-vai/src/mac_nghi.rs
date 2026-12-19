//! Mặc bộ đồ lên thân ở dáng nghỉ: phân loại mảnh → lọc mảnh hỏng → vừa dáng (đẩy áo khỏi thân). Dời nguyên văn từ
//! `tests/chung_that/phien.rs::vua_bo` (không gồm bắt panic / đếm số đo của test).

use crate::kiem_dau_vao::loc_manh_hong;
use crate::kieu::{BoDo, ThanMac, TruongKc};
use crate::phan_loai_manh::phan_loai_bo;
use crate::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

/// `bo` đã nạp, `than` + `kc` = thân ở dáng nghỉ và trường khoảng cách của nó, `cao` = cao người mặc gốc (mét, nếu biết).
/// Trả (bộ đã vừa dáng, danh sách (tên mảnh, độ lệch) của mảnh hỏng bị loại).
pub fn mac_nghi(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    phan_loai_bo(&mut bo, than, kc, &[]);
    // Kiểm đầu vào (một chỗ duy nhất): mảnh ôm không nằm trên thân bị loại + báo, không vừa dáng/mô phỏng.
    let (bo, manh_hong) = loc_manh_hong(&bo, kc, ti_le_cao(than, cao));
    let (moi, _) = vua_dang_do(&bo, than, kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    (moi, manh_hong)
}
