//! Tích phân Euler bán ẩn của XPBD (VAI-1.2). Hàm thuần: chỉ đọc/ghi qua tham số, không trạng thái ẩn.
//!
//! Một bước con dt:
//! 1. `du_doan`: x_cu ← x; với đỉnh w > 0: v ← (v + g·dt) · max(0, 1 − tat_dan·dt); x ← x + v·dt.
//!    Đỉnh w = 0: không đổi x, v (v nên = 0).
//! 2. (giải ràng buộc trên x)
//! 3. `cap_nhat_van_toc`: với đỉnh w > 0: v ← (x − x_cu)/dt; đỉnh w = 0: v ← 0.
//! 4. (tuỳ chọn, `buoc` dùng) `kep_van_toc`: kẹp |v| ≤ v_max.
//!
//! Nghiệm rời rạc của sơ đồ khi không có ràng buộc, tat_dan = 0 (rơi tự do), sau n bước:
//!   v_n = v_0 + n·g·dt,  x_n = x_0 + n·dt·v_0 + g·dt²·n(n+1)/2.
//! Khác nghiệm liên tục x_0 + v_0·t + ½g·t² (t = n·dt) đúng ½·g·dt·t (sai số bậc 1 của Euler bán ẩn).

use crate::kieu::{Vai, Vec3};

/// Bước 1. `x_cu.len() == v.x.len()`; dt > 0.
pub fn du_doan(v: &mut Vai, trong_luc: Vec3, tat_dan: f32, dt: f32, x_cu: &mut [Vec3]) {
    x_cu.copy_from_slice(&v.x);
    // Hệ số tắt dần nhân vào vận tốc, kẹp ≥ 0 để bước lớn không đảo chiều vận tốc.
    let giu = (1.0 - tat_dan * dt).max(0.0);
    let dv = trong_luc * dt;
    for i in 0..v.x.len() {
        // Đỉnh cố định (w = 0) bỏ qua hoàn toàn: x, v giữ nguyên từng bit.
        if v.w[i] == 0.0 {
            continue;
        }
        let vi = (v.v[i] + dv) * giu;
        v.v[i] = vi;
        v.x[i] += vi * dt;
    }
}

/// Bước 3. `x_cu` là vị trí trước `du_doan` của cùng bước con; dt > 0.
///
/// Tính v = (x − x_cu)/dt dưới dạng TƯƠNG ĐƯƠNG CHÍNH XÁC (trong số thực)
///   v = v_dd + (x − x_dd)/dt,  x_dd = x_cu + v_dd·dt,  v_dd = `v.v` hiện có (vận tốc dự đoán).
/// Đẳng thức đúng với mọi v_dd, nên không thêm tiền điều kiện; nhưng khi ràng buộc không dời đỉnh thì
/// x = x_dd từng bit (cùng phép tính với `du_doan`) → v = v_dd chính xác, không đưa sai số làm tròn
/// của x (f32, ~ulp(x)/dt) ngược vào vận tốc. Dạng thô (x − x_cu)/dt làm rơi tự do 60 bước lệch ~6e-5 m.
pub fn cap_nhat_van_toc(v: &mut Vai, x_cu: &[Vec3], dt: f32) {
    let nghich_dt = 1.0 / dt;
    for i in 0..v.x.len() {
        if v.w[i] == 0.0 {
            v.v[i] = Vec3::ZERO;
            continue;
        }
        let v_dd = v.v[i];
        if !v_dd.is_finite() {
            // Đoán hỏng: quay về dạng thô.
            v.v[i] = (v.x[i] - x_cu[i]) * nghich_dt;
            continue;
        }
        let x_dd = x_cu[i] + v_dd * dt;
        v.v[i] = v_dd + (v.x[i] - x_dd) * nghich_dt;
    }
}

/// Kẹp |v| ≤ `v_max` (giữ hướng) cho mọi đỉnh; trả số đỉnh bị kẹp. `v_max` = ∞ hoặc không dương/NaN →
/// không kẹp gì. v không hữu hạn KHÔNG bị sửa (để `buoc` phát hiện và báo, không che NaN).
/// Chỉ sửa v (sau `cap_nhat_van_toc`), không sửa x: vị trí bước này giữ nguyên, bước sau đi chậm lại.
pub fn kep_van_toc(v: &mut Vai, v_max: f32) -> u32 {
    if !(v_max > 0.0) || !v_max.is_finite() {
        return 0;
    }
    let gh2 = v_max * v_max;
    let mut dem = 0;
    for vi in v.v.iter_mut() {
        let l2 = vi.length_squared();
        if l2 > gh2 && l2.is_finite() {
            *vi *= v_max / l2.sqrt();
            dem += 1;
        }
    }
    dem
}
