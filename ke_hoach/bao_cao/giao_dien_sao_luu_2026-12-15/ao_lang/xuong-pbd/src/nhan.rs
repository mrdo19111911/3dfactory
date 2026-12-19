//! Nhân giải NHANH dùng trong `buoc` (gói tối ưu VAI-1.9). Cùng công thức với `keo::giai_keo`,
//! `neo_xa::giai_neo_xa`, `uon::giai_uon_kep` (bản tham chiếu, giữ cho test), nhưng:
//! - dữ liệu ràng buộc ĐÓNG GÓI sẵn (`goi`: chỉ số đã kiểm < số đỉnh, w từng đầu, α̃, 1/mẫu số kéo) →
//!   không tra w, không `Option`, không kiểm chỉ số trong vòng lặp nóng;
//! - bỏ `sqrt`/chia thừa: so sánh bình phương; kéo tính √l² và 1/l² SONG SONG (không nối tiếp sqrt → chia);
//!   uốn: |∇_c|² = |e|²/|N1|² có sẵn, kẹp so bình phương;
//! - uốn dùng `atan2_nhanh` (đa thức thuần f32, xác định, sai số < 1e-5 rad) thay lời gọi thư viện.
//! Kết quả khác bản tham chiếu chỉ ở làm tròn / sai số atan2 (test `tests/nhan.rs` so hai bản).

use crate::kieu::Ghim;
use crate::vi_tri::Kho;
// Nhân uốn ở `nhan_uon`.
use std::f32::consts::{FRAC_PI_2, PI};

/// Ràng buộc kéo đóng gói: chỉ số đỉnh, độ dài nghỉ, w hai đầu (đỉnh ghim cứng = 0), α̃ = mem/dt_con² và
/// 1/(wa + wb + α̃) (> 0, hữu hạn — ràng buộc khác bị lọc lúc đóng gói).
#[derive(Clone, Copy, Debug, Default)]
pub struct GoiKeo {
    pub a: u32,
    pub b: u32,
    pub l0: f32,
    pub wa: f32,
    pub wb: f32,
    pub alpha: f32,
    pub nghich_mau: f32,
}

/// Ràng buộc uốn đóng gói: 4 chỉ số, góc nghỉ, α̃ = mem/dt_uốn², w bốn đỉnh.
#[derive(Clone, Copy, Debug, Default)]
pub struct GoiUon {
    pub p: [u32; 4],
    pub goc0: f32,
    pub alpha: f32,
    pub w: [f32; 4],
}

/// Neo tầm xa đóng gói: đỉnh tự do (w > 0), chỉ số ghim (< số ghim), bán kính.
#[derive(Clone, Copy, Debug, Default)]
pub struct GoiNeo {
    pub dinh: u32,
    pub ghim: u32,
    pub d: f32,
}

/// Một lượt kéo theo thứ tự gói; trả số ràng buộc bỏ qua vì suy biến.
pub fn quet_keo<K: Kho + ?Sized>(x: &mut K, goi: &[GoiKeo], lambda: &mut [f32]) -> u64 {
    goi.iter().zip(lambda.iter_mut()).map(|(r, l)| !mot_keo(x, r, l) as u64).sum()
}

/// Như `quet_keo` nhưng đi NGƯỢC thứ tự gói (cùng λ). Xuôi + ngược = Gauss–Seidel ĐỐI XỨNG (xem `buoc`).
pub fn quet_keo_nguoc<K: Kho + ?Sized>(x: &mut K, goi: &[GoiKeo], lambda: &mut [f32]) -> u64 {
    goi.iter().zip(lambda.iter_mut()).rev().map(|(r, l)| !mot_keo(x, r, l) as u64).sum()
}

/// Giải một ràng buộc kéo đóng gói; `false` = bỏ qua vì suy biến.
#[inline(always)]
fn mot_keo<K: Kho + ?Sized>(x: &mut K, r: &GoiKeo, l: &mut f32) -> bool {
    let (a, b) = (r.a as usize, r.b as usize);
    let (pa, pb) = (x.lay(a), x.lay(b));
    let d = pa - pb;
    let l2 = d.length_squared();
    // !(l2 >= ..) bắt cả NaN; ngưỡng như `keo::DAI_MIN` (1e-12 m) bình phương.
    if !(l2 >= 1e-24) || !l2.is_finite() {
        return false;
    }
    let (dai, nghich_l2) = (l2.sqrt(), l2.recip());
    let dl = (r.l0 - dai - r.alpha * *l) * r.nghich_mau;
    if !dl.is_finite() {
        return false;
    }
    *l += dl;
    // n̂·Δλ = d·Δλ/|d| = d·Δλ·|d|/|d|².
    let n = d * (dl * dai * nghich_l2);
    if r.wa != 0.0 {
        x.dat(a, pa + n * r.wa);
    }
    if r.wb != 0.0 {
        x.dat(b, pb - n * r.wb);
    }
    true
}

/// Một lượt neo tầm xa (một phía). Ghim có đích không hữu hạn: bỏ qua neo đó.
pub fn quet_neo<K: Kho + ?Sized>(x: &mut K, goi: &[GoiNeo], g: &[Ghim]) {
    for n in goi {
        let (i, dich) = (n.dinh as usize, g[n.ghim as usize].dich);
        let d = x.lay(i) - dich;
        let l2 = d.length_squared();
        if l2 > n.d * n.d && l2.is_finite() && dich.is_finite() {
            x.dat(i, dich + d * (n.d * l2.sqrt().recip()));
        }
    }
}

/// atan2(y, x) ∈ [−π, π] bằng đa thức bậc 11 trên [0, 1] (sai số < 1e-5 rad), thuần cộng/nhân/một phép
/// chia f32 → xác định từng bit, gọi nội tuyến. (0, 0) → 0. Đầu vào phải hữu hạn.
#[inline]
pub fn atan2_nhanh(y: f32, x: f32) -> f32 {
    let (ax, ay) = (x.abs(), y.abs());
    let (nho, lon) = (ax.min(ay), ax.max(ay));
    if lon == 0.0 {
        return 0.0;
    }
    let a = nho / lon;
    let s = a * a;
    let mut r = (((((-0.011_721_2 * s + 0.052_653_32) * s - 0.116_432_87) * s + 0.193_543_46) * s - 0.332_623_47) * s
        + 0.999_977_26)
        * a;
    if ay > ax {
        r = FRAC_PI_2 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 {
        -r
    } else {
        r
    }
}

