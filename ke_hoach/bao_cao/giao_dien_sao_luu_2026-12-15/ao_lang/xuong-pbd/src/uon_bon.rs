//! UỐN BỐN RÀNG BUỘC MỘT LÚC (SSE2, có sẵn trên mọi x86-64) cho các ràng buộc CÙNG MÀU (`to_mau`: không chung đỉnh): phép
//! tính từng làn y như `nhan_uon::quet_uon` → cùng kết quả (test cuối tệp); phần lẻ < 4 giải bằng chính `quet_uon`.

use crate::nhan::GoiUon;
use crate::nhan_uon::quet_uon;
use crate::vi_tri::{Chung, O};
use std::arch::x86_64::*;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

type M = __m128;
type V = [M; 3];

/// Như `quet_uon`, `goi` không hai ràng buộc chung đỉnh.
pub fn quet_uon_bon(x: &mut Chung, goi: &[GoiUon], lambda: &[AtomicU32], kep: f32, dem: &mut (u64, u64)) {
    let (bon, le) = goi.as_chunks::<4>();
    let (lam, lam_le) = lambda.split_at(4 * bon.len());
    for (u, l) in bon.iter().zip(lam.as_chunks::<4>().0) {
        // SAFETY: mọi x86-64 có SSE2.
        unsafe { mot_bon(x.0, u, l, kep * kep, dem) };
    }
    quet_uon(x, le, lam_le, kep, dem);
}

/// Đổi bốn hàng thành cột (chỉ ba cột đầu).
#[inline]
#[target_feature(enable = "sse2")]
fn cot(h: [M; 4]) -> V {
    let (t0, t1) = (_mm_unpacklo_ps(h[0], h[1]), _mm_unpacklo_ps(h[2], h[3]));
    let (t2, t3) = (_mm_unpackhi_ps(h[0], h[1]), _mm_unpackhi_ps(h[2], h[3]));
    [_mm_movelh_ps(t0, t1), _mm_movehl_ps(t1, t0), _mm_movelh_ps(t2, t3)]
}
#[inline]
#[target_feature(enable = "sse2")]
fn lay(x: &[O], i: u32) -> M {
    let o = &x[i as usize];
    let f = |k: usize| f32::from_bits(o[k].load(Relaxed));
    _mm_setr_ps(f(0), f(1), f(2), 0.0)
}
#[inline]
#[target_feature(enable = "sse2")]
fn tru(a: V, b: V) -> V {
    [_mm_sub_ps(a[0], b[0]), _mm_sub_ps(a[1], b[1]), _mm_sub_ps(a[2], b[2])]
}
#[inline]
#[target_feature(enable = "sse2")]
fn cong(a: V, b: V) -> V {
    [_mm_add_ps(a[0], b[0]), _mm_add_ps(a[1], b[1]), _mm_add_ps(a[2], b[2])]
}
#[inline]
#[target_feature(enable = "sse2")]
fn nhan(a: V, s: M) -> V {
    [_mm_mul_ps(a[0], s), _mm_mul_ps(a[1], s), _mm_mul_ps(a[2], s)]
}
#[inline]
#[target_feature(enable = "sse2")]
fn cham(a: V, b: V) -> M {
    _mm_add_ps(_mm_add_ps(_mm_mul_ps(a[0], b[0]), _mm_mul_ps(a[1], b[1])), _mm_mul_ps(a[2], b[2]))
}
#[inline]
#[target_feature(enable = "sse2")]
fn cheo(a: V, b: V) -> V {
    let f = |i: usize, j: usize| _mm_sub_ps(_mm_mul_ps(a[i], b[j]), _mm_mul_ps(a[j], b[i]));
    [f(1, 2), f(2, 0), f(0, 1)]
}
/// `m` ? `a` : `b`.
#[inline]
#[target_feature(enable = "sse2")]
fn chon(m: M, a: M, b: M) -> M {
    _mm_or_ps(_mm_and_ps(m, a), _mm_andnot_ps(m, b))
}
#[inline]
#[target_feature(enable = "sse2")]
fn am(a: M) -> M {
    _mm_xor_ps(a, _mm_set1_ps(-0.0))
}
#[inline]
#[target_feature(enable = "sse2")]
fn huu_han(a: M) -> M {
    _mm_cmplt_ps(_mm_andnot_ps(_mm_set1_ps(-0.0), a), _mm_set1_ps(f32::INFINITY))
}
#[inline]
#[target_feature(enable = "sse2")]
fn so_lan(m: M) -> u64 {
    _mm_movemask_ps(m).count_ones() as u64
}

/// `nhan::atan2_nhanh` bốn làn.
#[inline]
#[target_feature(enable = "sse2")]
fn atan2(y: M, x: M) -> M {
    let (dau, khong) = (_mm_set1_ps(-0.0), _mm_setzero_ps());
    let (ax, ay) = (_mm_andnot_ps(dau, x), _mm_andnot_ps(dau, y));
    let lon = _mm_max_ps(ax, ay);
    let a = _mm_div_ps(_mm_min_ps(ax, ay), lon);
    let s = _mm_mul_ps(a, a);
    let r = [0.052_653_32, -0.116_432_87, 0.193_543_46, -0.332_623_47, 0.999_977_26]
        .iter()
        .fold(_mm_set1_ps(-0.011_721_2), |r, &h| _mm_add_ps(_mm_mul_ps(r, s), _mm_set1_ps(h)));
    let r = _mm_mul_ps(r, a);
    let r = chon(_mm_cmpgt_ps(ay, ax), _mm_sub_ps(_mm_set1_ps(FRAC_PI_2), r), r);
    let r = chon(_mm_cmplt_ps(x, khong), _mm_sub_ps(_mm_set1_ps(PI), r), r);
    let r = _mm_xor_ps(r, _mm_and_ps(_mm_cmplt_ps(y, khong), dau));
    _mm_andnot_ps(_mm_cmpeq_ps(lon, khong), r)
}

/// Bốn ràng buộc không chung đỉnh; làn bị bỏ qua không dời, không đổi λ.
#[inline]
#[target_feature(enable = "sse2")]
fn mot_bon(x: &[O], u: &[GoiUon; 4], la: &[AtomicU32; 4], kep2: f32, dem: &mut (u64, u64)) {
    let (mot, f4) = (_mm_set1_ps(1.0), |f: [f32; 4]| _mm_setr_ps(f[0], f[1], f[2], f[3]));
    let hang = [0, 1, 2, 3].map(|k| u.map(|u| lay(x, u.p[k])));
    let [a, b, c, d] = hang.map(|h| cot(h));
    let lam = f4([0, 1, 2, 3].map(|i| f32::from_bits(la[i].load(Relaxed))));
    let (alpha, goc0) = (f4(u.map(|u| u.alpha)), f4(u.map(|u| u.goc0)));
    let w = [0, 1, 2, 3].map(|k| f4(u.map(|u| u.w[k])));
    let (e, ca, da) = (tru(b, a), tru(c, a), tru(d, a));
    let le2 = cham(e, e);
    let (n1, n2) = (cheo(e, ca), cheo(da, e));
    let (l1, l2) = (cham(n1, n1), cham(n2, n2));
    let ng = _mm_mul_ps(_mm_set1_ps(1e-6), le2);
    let ng2 = _mm_mul_ps(ng, ng);
    let lanh = _mm_and_ps(_mm_cmpgt_ps(le2, _mm_set1_ps(1e-18)), _mm_and_ps(_mm_cmpgt_ps(l1, ng2), _mm_cmpgt_ps(l2, ng2)));
    let lanh = _mm_and_ps(lanh, huu_han(_mm_add_ps(_mm_add_ps(l1, l2), le2)));
    let le = _mm_sqrt_ps(le2);
    let (r1, r2, nle) = (_mm_div_ps(mot, l1), _mm_div_ps(mot, l2), _mm_div_ps(mot, le));
    let g = _mm_sub_ps(atan2(_mm_mul_ps(cham(cheo(n2, n1), e), nle), cham(n1, n2)), goc0);
    let (pi, hai_pi) = (_mm_set1_ps(PI), _mm_set1_ps(2.0 * PI));
    let g = chon(_mm_cmpgt_ps(g, pi), _mm_sub_ps(g, hai_pi), chon(_mm_cmple_ps(g, am(pi)), _mm_add_ps(g, hai_pi), g));
    let nle2 = _mm_mul_ps(nle, nle);
    let (tc, td) = (_mm_mul_ps(cham(ca, e), nle2), _mm_mul_ps(cham(da, e), nle2));
    let (gc, gd) = (nhan(n1, _mm_mul_ps(r1, le)), nhan(n2, _mm_mul_ps(r2, le)));
    let gb = cong(nhan(gc, tc), nhan(gd, td)).map(|v| am(v));
    let ga = cong(cong(gb, gc), gd).map(|v| am(v));
    let g2 = [cham(ga, ga), cham(gb, gb), _mm_mul_ps(le2, r1), _mm_mul_ps(le2, r2)];
    let mau = [0, 1, 2, 3].iter().fold(_mm_setzero_ps(), |s, &k| _mm_add_ps(s, _mm_mul_ps(w[k], g2[k])));
    let mau = _mm_add_ps(mau, alpha);
    // mau = 0: không có gì để dời (không đếm là hỏng).
    let co = _mm_andnot_ps(_mm_and_ps(lanh, _mm_cmpeq_ps(mau, _mm_setzero_ps())), _mm_cmpeq_ps(mot, mot));
    let duoc = _mm_and_ps(lanh, _mm_and_ps(_mm_cmpgt_ps(mau, _mm_set1_ps(1e-20)), huu_han(mau)));
    let dl = _mm_div_ps(_mm_sub_ps(am(g), _mm_mul_ps(alpha, lam)), mau);
    let m = [0, 1, 2, 3].iter().fold(_mm_setzero_ps(), |s, &k| _mm_max_ps(s, _mm_mul_ps(_mm_mul_ps(w[k], w[k]), g2[k])));
    let xa2 = _mm_mul_ps(_mm_mul_ps(dl, dl), m);
    let duoc = _mm_and_ps(duoc, _mm_and_ps(huu_han(dl), huu_han(xa2)));
    let gh2 = _mm_mul_ps(_mm_set1_ps(kep2), _mm_min_ps(_mm_min_ps(le2, _mm_mul_ps(l1, nle2)), _mm_mul_ps(l2, nle2)));
    let vuot = _mm_and_ps(duoc, _mm_cmpgt_ps(xa2, gh2));
    (dem.0, dem.1) = (dem.0 + so_lan(_mm_andnot_ps(duoc, co)), dem.1 + so_lan(vuot));
    let dl = chon(vuot, _mm_mul_ps(dl, _mm_sqrt_ps(_mm_div_ps(gh2, xa2))), dl);
    let dl = _mm_and_ps(duoc, dl);
    let mut ra = [0.0f32; 4];
    // SAFETY: `ra` dài 16 byte.
    unsafe { _mm_storeu_ps(ra.as_mut_ptr(), _mm_add_ps(lam, dl)) };
    la.iter().zip(ra).for_each(|(l, r)| l.store(r.to_bits(), Relaxed));
    for (k, (p, g)) in [a, b, c, d].into_iter().zip([ga, gb, gc, gd]).enumerate() {
        let q = cong(p, nhan(g, _mm_mul_ps(w[k], dl)).map(|v| _mm_and_ps(duoc, v)));
        for (truc, v) in q.into_iter().enumerate() {
            // SAFETY: như trên.
            unsafe { _mm_storeu_ps(ra.as_mut_ptr(), v) };
            u.iter().zip(ra).for_each(|(u, r)| x[u.p[k] as usize][truc].store(r.to_bits(), Relaxed));
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Vec3;
    use crate::vi_tri::chung;

    /// 4·997 + 3 nếp rời nhau (có nếp suy biến, đỉnh không hữu hạn, w = 0, kẹp), năm lượt: trùng số với `quet_uon`.
    #[test]
    fn trung_tung_cai() {
        let mut s = 0x9e37_79b9u32;
        let mut ngau = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as f32 / u32::MAX as f32 * 2.0 - 1.0 };
        let n = 4 * 997 + 3;
        let mut x: Vec<Vec3> = (0..4 * n).map(|_| Vec3::new(ngau(), ngau(), ngau()) * 0.01).collect();
        for k in (0..n).step_by(7) {
            x[4 * k + 2] = x[4 * k + 1];
        }
        x[4 * 50] = Vec3::splat(f32::INFINITY);
        let goi: Vec<GoiUon> = (0..n as u32).map(|k| GoiUon {
            p: [4 * k, 4 * k + 1, 4 * k + 2, 4 * k + 3],
            goc0: 3.0 * ngau(),
            alpha: if k % 11 == 0 { 0.0 } else { ngau().abs() * 1e3 },
            w: [0, 1, 2, 3].map(|i| if k % 11 == 0 || (k + i) % 5 == 0 { 0.0 } else { 1.0 + ngau().abs() }),
        }).collect();
        let l0 = || (0..n).map(|_| AtomicU32::new(0)).collect::<Vec<_>>();
        let (mut a, la, mut da, mut b, lb, mut db) = (x.clone(), l0(), (0, 0), x.clone(), l0(), (0, 0));
        for _ in 0..5 {
            quet_uon(&mut a[..], &goi, &la, 0.2, &mut da);
            quet_uon_bon(&mut chung(&mut b), &goi, &lb, 0.2, &mut db);
        }
        assert!(da == db && da.0 > 0 && da.1 > 0 && a != x, "{da:?} {db:?}");
        assert!(la.iter().zip(&lb).all(|(p, q)| f32::from_bits(p.load(Relaxed)) == f32::from_bits(q.load(Relaxed))));
        assert!(a.iter().zip(&b).all(|(p, q)| p == q || !p.is_finite() && !q.is_finite()));
    }
}
