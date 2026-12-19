//! Đẩy đỉnh lưới tóc (đã gắn da) ra ngoài da thân — phần của TOC-3.6, ĐƯỜNG TRONG APP (không xuất VRM):
//! lò xo chỉ giữ đoạn xương ngoài collider, đỉnh lệch trục vẫn có thể vào da; bước này sửa ở mức đỉnh.
//! ĐƯỜNG CHẬM (cần trường thân dựng sẵn cho tư thế); đường MỖI KHUNG trong app là `day_nhanh::DayTocNhanh`.
//!
//! Hai pha (bản riêng của xuong-toc, ý giống `day_ao` của xuong-vai): (1) lọc thô bằng collider thế giới —
//! chỉ đỉnh có khoảng cách tới hợp collider < `LOC_GAN` mới đo trường thân (đỉnh xa mọi collider thì xa
//! thân, vì collider bao ≥ 90 % da trong 5 mm); (2) `nguon_toc::day_khoi_da` theo trường kc thân đã đặt tư
//! thế (`KcHop`/`KcLuoi` của lưới thân hiện tại) đẩy đỉnh có kc < `toi_thieu` ra theo pháp tuyến.

use crate::kieu::{TruongKc, VaChamTheGioi, Vec3};
use crate::nguon_toc::day_khoi_da;
use xuong_va_cham::the_gioi::kc_hinh;

/// Đỉnh xa hợp collider hơn mức này (m) bỏ qua pha (2).
pub const LOC_GAN: f32 = 0.05;

/// Đẩy các đỉnh `dinh` (thế giới) ra ngoài trường thân `than` tới kc ≥ `toi_thieu`. `vc` = collider thế giới
/// của tư thế hiện tại (None → đo trường thân cho mọi đỉnh). Trả (số đỉnh đã đo trường thân, số đỉnh đã đẩy).
pub fn day_dinh(dinh: &mut [Vec3], than: &dyn TruongKc, vc: Option<&VaChamTheGioi>, toi_thieu: f32) -> (usize, usize) {
    let chon: Vec<usize> = (0..dinh.len())
        .filter(|&i| match vc {
            Some(v) if !v.hinh.is_empty() => v.hinh.iter().any(|h| !(kc_hinh(dinh[i], h).0 >= LOC_GAN)),
            _ => true,
        })
        .collect();
    let mut tam: Vec<Vec3> = chon.iter().map(|&i| dinh[i]).collect();
    let so = day_khoi_da(&mut tam, than, toi_thieu);
    for (&i, p) in chon.iter().zip(tam) {
        dinh[i] = p;
    }
    (chon.len(), so)
}
