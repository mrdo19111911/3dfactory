//! Ràng buộc khoảng cách XPBD (VAI-1.3), Macklin 2016.
//!
//! C = |xa − xb| − l0, ∇C_a = n̂ = (xa − xb)/|xa − xb|, ∇C_b = −n̂, α̃ = mem/dt².
//! Δλ = (−C − α̃·λ) / (wa + wb + α̃); λ += Δλ; xa += wa·Δλ·n̂; xb −= wb·Δλ·n̂.
//! Trả `bool`: `false` = bỏ qua vì SUY BIẾN (chỉ số ngoài mảng, |xa − xb| < 1e-12, mẫu số/kết quả không hữu hạn) — không đổi x, λ;
//! `true` = đã giải, kể cả khi wa + wb + α̃ = 0 (hai đầu cố định, cứng: không có gì để dời, không coi là suy biến).
//! Đỉnh có w = 0 không bị ghi lại (giữ nguyên từng bit, kể cả dấu của số 0).

use crate::kieu::{RangBuocKeo, Vec3};

/// Ngưỡng độ dài dưới đó hướng n̂ không xác định → bỏ qua ràng buộc.
const DAI_MIN: f32 = 1e-12;

/// Giải MỘT ràng buộc kéo tại chỗ. `dt` = bước con (> 0); `lambda` của ràng buộc này trong bước con hiện tại.
/// Trả `false` nếu bỏ qua vì suy biến.
pub fn giai_keo(x: &mut [Vec3], w: &[f32], k: &RangBuocKeo, lambda: &mut f32, dt: f32) -> bool {
    let (a, b) = (k.a as usize, k.b as usize);
    if a >= x.len() || b >= x.len() || a >= w.len() || b >= w.len() {
        return false;
    }
    let (wa, wb) = (w[a], w[b]);
    let alpha = k.mem / (dt * dt);
    let mau = wa + wb + alpha;
    if mau == 0.0 {
        return true;
    }
    // `!(mau > 0)` bắt cả NaN lẫn số âm.
    if !(mau > 0.0) || !mau.is_finite() {
        return false;
    }
    let d = x[a] - x[b];
    let l = d.length();
    // `!(l >= DAI_MIN)` bắt cả hai điểm trùng nhau lẫn NaN.
    if !(l >= DAI_MIN) || !l.is_finite() {
        return false;
    }
    let n = d / l;
    let c = l - k.l0;
    let dl = (-c - alpha * *lambda) / mau;
    if !dl.is_finite() {
        return false;
    }
    *lambda += dl;
    if wa != 0.0 {
        x[a] += n * (wa * dl);
    }
    if wb != 0.0 {
        x[b] -= n * (wb * dl);
    }
    true
}
