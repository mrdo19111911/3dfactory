//! Nhân giải uốn NHANH dùng trong `buoc` (gói tối ưu VAI-1.9): cùng công thức `uon::giai_uon_kep` (kẹp),
//! tính bằng mảng [f32; 3] với hàm `inline(always)` (bản dựng release dùng opt-level "s" không chắc nội tuyến
//! phép toán glam), atan2 đa thức (`nhan::atan2_nhanh`), một sqrt + ba nghịch đảo, kẹp so bình phương.

use crate::nhan::{atan2_nhanh, GoiUon};
use crate::kieu::Vec3;
use crate::vi_tri::Kho;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::f32::consts::PI;

type V = [f32; 3];

#[inline(always)]
fn lay<K: Kho + ?Sized>(x: &K, i: usize) -> V {
    x.lay(i).to_array()
}
#[inline(always)]
fn tru(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline(always)]
fn cong(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline(always)]
fn nhan(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline(always)]
fn cham(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline(always)]
fn cheo(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Bọc góc về (−π, π] (đầu vào ∈ (−3π, 3π) — hiệu của hai góc ∈ [−π, π]).
#[inline(always)]
fn boc(g: f32) -> f32 {
    if g > PI {
        g - 2.0 * PI
    } else if g <= -PI {
        g + 2.0 * PI
    } else {
        g
    }
}

/// Một lượt uốn (KẸP, như `uon::giai_uon_kep` với `kep`); cộng số bỏ qua / số lần kẹp vào `(bo, kep_dem)`.
/// `lambda[k]` (bit f32) của `goi[k]`. Gọi song song an toàn khi các lát `goi` không chung đỉnh (cùng màu).
pub fn quet_uon<K: Kho + ?Sized>(x: &mut K, goi: &[GoiUon], lambda: &[AtomicU32], kep: f32, dem: &mut (u64, u64)) {
    let kep2 = kep * kep;
    for (u, la) in goi.iter().zip(lambda) {
        let lam = f32::from_bits(la.load(Relaxed));
        let [ia, ib, ic, id] = u.p.map(|i| i as usize);
        let a = lay(x, ia);
        let e = tru(lay(x, ib), a);
        let (ca, da) = (tru(lay(x, ic), a), tru(lay(x, id), a));
        let le2 = cham(e, e);
        let (n1, n2) = (cheo(e, ca), cheo(da, e));
        let (l1, l2) = (cham(n1, n1), cham(n2, n2));
        // Suy biến như `uon::hinh_hoc`: |e| > 1e-9, chiều cao/|e| > 1e-6 ⇔ |N|² > (1e-6·|e|²)².
        let nguong = 1e-6 * le2;
        if !(le2 > 1e-18) || !(l1 > nguong * nguong && l2 > nguong * nguong) || !(l1 + l2 + le2).is_finite() {
            dem.0 += 1;
            continue;
        }
        let le = le2.sqrt();
        let (r1, r2, nle) = (l1.recip(), l2.recip(), le.recip());
        let c = boc(atan2_nhanh(cham(cheo(n2, n1), e) * nle, cham(n1, n2)) - u.goc0);
        let nle2 = nle * nle;
        let (tc, td) = (cham(ca, e) * nle2, cham(da, e) * nle2);
        let (gc, gd) = (nhan(n1, r1 * le), nhan(n2, r2 * le));
        let gb = nhan(cong(nhan(gc, tc), nhan(gd, td)), -1.0);
        let ga = nhan(cong(cong(gb, gc), gd), -1.0);
        let g2 = [cham(ga, ga), cham(gb, gb), le2 * r1, le2 * r2];
        let w = u.w;
        let mau = w[0] * g2[0] + w[1] * g2[1] + w[2] * g2[2] + w[3] * g2[3] + u.alpha;
        if mau == 0.0 {
            continue;
        }
        if !(mau > 1e-20) || !mau.is_finite() {
            dem.0 += 1;
            continue;
        }
        let mut dl = (-c - u.alpha * lam) / mau;
        // Dời lớn nhất² = dl²·max(w²·|∇|²); ngưỡng² = kep²·min(|e|², h_c², h_d²), h² = |N|²/|e|².
        let m = (w[0] * w[0] * g2[0]).max(w[1] * w[1] * g2[1]).max(w[2] * w[2] * g2[2]).max(w[3] * w[3] * g2[3]);
        let xa2 = dl * dl * m;
        if !dl.is_finite() || !xa2.is_finite() {
            dem.0 += 1;
            continue;
        }
        let gh2 = kep2 * le2.min(l1 * nle2).min(l2 * nle2);
        if xa2 > gh2 {
            dl *= (gh2 / xa2).sqrt();
            dem.1 += 1;
        }
        la.store((lam + dl).to_bits(), Relaxed);
        let g = [ga, gb, gc, gd];
        for k in 0..4 {
            if w[k] != 0.0 {
                let s = w[k] * dl;
                let i = u.p[k] as usize;
                x.dat(i, Vec3::from_array(cong(lay(x, i), nhan(g[k], s))));
            }
        }
    }
}
