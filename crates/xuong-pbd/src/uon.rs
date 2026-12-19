//! Ràng buộc góc nhị diện CÓ DẤU kiểu XPBD (VAI-1.4, gói sửa). Quy ước φ (phẳng = 0, φ ∈ (−π, π]) ở `kieu.rs`.
//!
//! φ = atan2((N2×N1)·ê, N1·N2) với N1 = e×(c−a), N2 = (d−a)×e, e = b − a (N chưa chuẩn hoá: atan2 bất biến
//! theo tỉ lệ dương). C = bọc(φ − goc0) về (−π, π].
//!
//! Gradient (dạng "discrete shells"/Bridson 2003 — chính xác, trơn tại phẳng, KHÔNG chia cho sin):
//!   q1 = N1/|N1|², q2 = N2/|N2|², t_c = (c−a)·e/|e|², t_d = (d−a)·e/|e|²,
//!   ∇_c φ = |e|·q1,  ∇_d φ = |e|·q2,
//!   ∇_b φ = −|e|·(t_c·q1 + t_d·q2),  ∇_a φ = −(∇_b + ∇_c + ∇_d) (Σ = 0 theo cấu trúc → bảo toàn động lượng).
//! (∇_c φ = n̂1 / chiều cao của c trên cạnh chung: c đi theo n̂1 thì tam giác 1 quay quanh cạnh một góc δ/h.)
//!
//! An toàn suy biến: cạnh chung ≈ 0, tam giác rất mỏng (chiều cao < 1e-6·|cạnh chung|, gồm diện tích 0),
//! chỉ số ngoài mảng, mẫu số Σ w·|∇C|² + α̃ không dương/không hữu hạn, hoặc Δx không hữu hạn → bỏ qua ràng buộc
//! (trả `false`, không NaN, không đổi x, λ). Mọi đỉnh w = 0 và mem = 0 → không có gì để dời, trả `true`.
//! Đỉnh w = 0 không bị ghi (giữ nguyên từng bit).

use crate::kieu::{RangBuocUon, Vec3};
use std::f32::consts::PI;

/// Ngưỡng tỉ lệ chiều cao tam giác / cạnh chung dưới đó coi tam giác suy biến.
const MONG_MIN: f32 = 1e-6;
/// Ngưỡng kẹp độ dời mỗi lần giải uốn trong `buoc` (tỉ lệ với kích thước cục bộ, xem `giai_uon_kep`):
/// dời ≤ 0,25·chiều cao ⇔ tam giác quay ≤ ~14° mỗi lần lặp.
///
/// NGUYÊN NHÂN PHÁT NỔ (đo ở VAI-1.6/1.8: buoc_con = 1, vong ≤ 2, uốn mem = 0, tấm rơi lên cầu → |v|, giãn
/// ~1e15): bước con lớn làm lưới nhàu/lật khi va chạm, |C| tới ~π; bước tuyến tính hoá của ràng buộc góc
/// CỨNG muốn sửa hết C trong một lần nên dời đỉnh ~|C|·√(w_k/w_c)·h (tới vài lần kích thước tam giác).
/// Gauss–Seidel giải nối tiếp các cặp kề dùng tam giác ĐÃ bị phóng to → kích thước tăng theo cấp số nhân
/// dọc chuỗi ràng buộc trong MỘT vòng, mà kéo (1 vòng) không kéo lại kịp. Kẹp độ dời theo kích thước cục
/// bộ chặn hệ số khuếch đại đó; ràng buộc bình thường (|C| nhỏ) không bị chạm tới.
pub const KEP_UON: f32 = 0.25;
/// Ngưỡng tuyệt đối độ dài cạnh chung (mét).
const CANH_MIN: f32 = 1e-9;

/// Hình học trung gian của bộ 4 đỉnh.
struct HinhHoc {
    /// Cạnh chung e = b − a, |e|.
    e: Vec3,
    le: f32,
    /// c − a, d − a.
    ca: Vec3,
    da: Vec3,
    /// Pháp tuyến định hướng nhất quán (chưa chuẩn hoá) và |N|².
    n1: Vec3,
    n2: Vec3,
    l1: f32,
    l2: f32,
}

/// Tính hình học; `None` nếu suy biến (cạnh chung ≈ 0, tam giác mỏng/diện tích 0, chỉ số ngoài mảng).
fn hinh_hoc(x: &[Vec3], p: [u32; 4]) -> Option<HinhHoc> {
    let lay = |i: u32| x.get(i as usize).copied();
    let (a, b, c, dd) = (lay(p[0])?, lay(p[1])?, lay(p[2])?, lay(p[3])?);
    let e = b - a;
    let (ca, da) = (c - a, dd - a);
    let le = e.length();
    if !(le > CANH_MIN) || !le.is_finite() {
        return None;
    }
    let (n1, n2) = (e.cross(ca), da.cross(e));
    let (l1, l2) = (n1.length_squared(), n2.length_squared());
    // |N| = |e|·chiều cao → chiều cao/|e| = |N|/|e|²; so sánh bình phương.
    let nguong = MONG_MIN * le * le;
    let nguong2 = nguong * nguong;
    if !(l1 > nguong2 && l2 > nguong2) || !l1.is_finite() || !l2.is_finite() {
        return None;
    }
    Some(HinhHoc { e, le, ca, da, n1, n2, l1, l2 })
}

/// φ từ hình học: atan2((N2×N1)·ê, N1·N2).
fn goc(h: &HinhHoc) -> f32 {
    let sin = h.n2.cross(h.n1).dot(h.e) / h.le;
    let cos = h.n1.dot(h.n2);
    sin.atan2(cos)
}

/// Bọc góc về (−π, π].
pub fn boc_goc(g: f32) -> f32 {
    let mut r = g % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    } else if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

/// Góc nhị diện có dấu φ (rad, (−π, π], phẳng = 0) của bộ 4 đỉnh `p`; suy biến → 0 (coi như phẳng).
pub fn goc_nhi_dien(x: &[Vec3], p: [u32; 4]) -> f32 {
    hinh_hoc(x, p).map_or(0.0, |h| goc(&h))
}

/// Gradient ∇φ theo [a, b, c, d] (công thức đầu file).
fn grad(h: &HinhHoc) -> [Vec3; 4] {
    let (q1, q2) = (h.n1 / h.l1, h.n2 / h.l2);
    let e2 = h.le * h.le;
    let (tc, td) = (h.ca.dot(h.e) / e2, h.da.dot(h.e) / e2);
    let gc = q1 * h.le;
    let gd = q2 * h.le;
    let gb = -(q1 * (tc * h.le) + q2 * (td * h.le));
    let ga = -(gb + gc + gd);
    [ga, gb, gc, gd]
}

/// Gradient ∇φ theo 4 đỉnh của `p` (để kiểm); `None` nếu suy biến.
pub fn grad_goc(x: &[Vec3], p: [u32; 4]) -> Option<[Vec3; 4]> {
    hinh_hoc(x, p).map(|h| grad(&h))
}

/// Giải MỘT ràng buộc uốn tại chỗ, KHÔNG kẹp. `dt` = bước con (> 0); `lambda` của ràng buộc này trong bước
/// con hiện tại. Trả `false` nếu bỏ qua vì suy biến (xem đầu file), `true` nếu đã giải.
pub fn giai_uon(x: &mut [Vec3], w: &[f32], u: &RangBuocUon, lambda: &mut f32, dt: f32) -> bool {
    giai_uon_kep(x, w, u, lambda, dt, f32::INFINITY) != KetQuaUon::BoQua
}

/// Kết quả `giai_uon_kep`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KetQuaUon {
    /// Đã giải đủ bước.
    Giai,
    /// Đã giải nhưng bước bị thu nhỏ vì vượt ngưỡng kẹp.
    Kep,
    /// Bỏ qua vì suy biến (không đổi x, λ).
    BoQua,
}

/// Như `giai_uon` nhưng kẹp: nếu đỉnh dời xa nhất đi quá `kep` × min(|cạnh chung|, chiều cao của c, của d)
/// thì thu nhỏ Δλ (và mọi Δx) cùng tỉ lệ để đỉnh đó dời đúng ngưỡng (giữ hướng, giữ Σ m·Δx = 0).
/// `kep` = ∞ → không kẹp (đúng `giai_uon`). Lý do kẹp: xem `KEP_UON`.
pub fn giai_uon_kep(x: &mut [Vec3], w: &[f32], u: &RangBuocUon, lambda: &mut f32, dt: f32, kep: f32) -> KetQuaUon {
    use KetQuaUon::*;
    let Some(h) = hinh_hoc(x, u.p) else { return BoQua };
    let idx = u.p.map(|i| i as usize);
    if idx.iter().any(|&i| i >= w.len()) {
        return BoQua;
    }
    let c = boc_goc(goc(&h) - u.goc0);
    let g = grad(&h);
    let alpha = if u.mem > 0.0 {
        if !(dt > 0.0) {
            return BoQua;
        }
        u.mem / (dt * dt)
    } else {
        0.0
    };
    let mau: f32 = (0..4).map(|k| w[idx[k]] * g[k].length_squared()).sum::<f32>() + alpha;
    if mau == 0.0 {
        // Mọi đỉnh cố định, cứng: không có gì để dời.
        return Giai;
    }
    if !(mau > 1e-20) || !mau.is_finite() {
        return BoQua;
    }
    let mut dl = (-c - alpha * *lambda) / mau;
    // Tính hết trước rồi mới ghi để mọi Δx dùng cùng hình học (và bỏ qua toàn bộ nếu có số không hữu hạn).
    let mut dx = [0, 1, 2, 3].map(|k| w[idx[k]] * dl * g[k]);
    if !dl.is_finite() || !dx.iter().all(|v| v.is_finite()) {
        return BoQua;
    }
    let mut kq = Giai;
    let xa = dx.iter().map(|d| d.length()).fold(0.0f32, f32::max);
    // Kích thước cục bộ = min(|e|, chiều cao c, chiều cao d) (|N| = |e|·chiều cao).
    let gioi_han = kep * h.le.min(h.l1.sqrt() / h.le).min(h.l2.sqrt() / h.le);
    if xa > gioi_han {
        let s = gioi_han / xa;
        dl *= s;
        dx = dx.map(|d| d * s);
        kq = Kep;
    }
    *lambda += dl;
    for k in 0..4 {
        if w[idx[k]] != 0.0 {
            x[idx[k]] += dx[k];
        }
    }
    kq
}
