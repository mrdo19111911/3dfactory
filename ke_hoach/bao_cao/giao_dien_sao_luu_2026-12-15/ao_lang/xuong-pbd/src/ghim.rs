//! Ghim đỉnh vào điểm đích (VAI-1.5). Điểm đích do lớp trên cập nhật mỗi khung (đi theo da thân).
//!
//! - `mem = 0` (cứng): x[dinh] ← dich, bất kể w (lệch đích = 0 tuyệt đối).
//!   Lựa chọn với đỉnh w = 0: ghim cứng VẪN đặt vào đích, vì đích đi theo da thân — đỉnh cố định
//!   phải bám theo thân chứ không đứng yên trong không gian. λ không đổi (ghim cứng không dùng λ).
//! - `mem > 0` (mềm, XPBD): C = |x − dich|, n̂ = (x − dich)/C, α̃ = mem/dt²;
//!   Δλ = (−C − α̃·λ)/(w + α̃); λ += Δλ; x += w·Δλ·n̂. Bỏ qua nếu C < 1e-12 hoặc w + α̃ = 0.
//!   Đỉnh w = 0 với ghim mềm: λ vẫn cập nhật nhưng x giữ nguyên từng bit (khối lượng vô hạn).
//! - Trả `bool`: `false` = bỏ qua vì SUY BIẾN (chỉ số ngoài mảng, đích/mẫu số/kết quả không hữu hạn);
//!   đã ở đích (C < 1e-12) hoặc w + α̃ = 0 không phải suy biến → `true`.

use crate::kieu::{Ghim, Vec3};

/// Ngưỡng khoảng cách dưới đó coi như đã ở đích (hướng n̂ không xác định).
const KC_MIN: f32 = 1e-12;

/// Giải MỘT ghim tại chỗ. `dt` = bước con (> 0); `lambda` của ghim này trong bước con hiện tại.
pub fn giai_ghim(x: &mut [Vec3], w: &[f32], g: &Ghim, lambda: &mut f32, dt: f32) -> bool {
    let i = g.dinh as usize;
    if i >= x.len() || i >= w.len() || !g.dich.is_finite() {
        return false;
    }
    if g.mem == 0.0 {
        // Ghim cứng: gán thẳng → lệch đích đúng bằng 0.
        x[i] = g.dich;
        return true;
    }
    let wi = w[i];
    let alpha = g.mem / (dt * dt);
    let mau = wi + alpha;
    if mau == 0.0 {
        return true;
    }
    if !(mau > 0.0) || !mau.is_finite() {
        return false;
    }
    let d = x[i] - g.dich;
    let c = d.length();
    if !c.is_finite() {
        return false;
    }
    if !(c >= KC_MIN) {
        return true;
    }
    let n = d / c;
    let dl = (-c - alpha * *lambda) / mau;
    if !dl.is_finite() {
        return false;
    }
    *lambda += dl;
    if wi != 0.0 {
        x[i] += n * (wi * dl);
    }
    true
}
