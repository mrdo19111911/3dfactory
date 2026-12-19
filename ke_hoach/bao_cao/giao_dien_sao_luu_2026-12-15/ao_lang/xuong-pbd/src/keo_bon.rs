//! KÉO BỐN CẠNH MỘT LÚC (SSE2, có sẵn trên mọi x86-64), một luồng: cùng kết quả với `nhan::quet_keo` rồi
//! `quet_keo_nguoc` đi từng cạnh (test cuối tệp).
//! - TẦNG: Gauss–Seidel chỉ phụ thuộc thứ tự của các cặp cạnh CHUNG ĐỈNH. Tầng(j) = 1 + tầng lớn nhất của cạnh đứng
//!   trước có chung đỉnh với j; sắp theo tầng (ổn định) giữ nguyên thứ tự mọi cặp chung đỉnh → kết quả không đổi, mà
//!   cạnh cùng tầng không chung đỉnh.
//! - NHÓM: tối đa bốn cạnh liền nhau không chung đỉnh, thiếu thì chêm cạnh giả ở hai đỉnh thừa cuối mảng.
//! - LÔ: tối đa `LO` nhóm liền nhau không chung đỉnh. Trong một lô tính hết phần dời rồi mới ghi: căn và chia (trễ ~25
//!   nhịp) của các nhóm chạy gối nhau thay vì nhóm sau chờ nhóm trước.
//! Vị trí chép sang mảng 16 byte một đỉnh trong lúc kéo. Không FMA. Đỉnh ghim cứng (w = 0) được ghi lại đúng chỗ cũ.

use crate::kieu::Vec3;
use crate::nhan::GoiKeo;
use std::arch::x86_64::*;

/// Số nhóm tối đa mỗi lô.
const LO: usize = 8;

/// Bốn số thực thẳng hàng 16 byte.
#[derive(Clone, Copy, Debug, Default)]
#[repr(align(16))]
struct V4([f32; 4]);

impl V4 {
    #[inline(always)]
    fn lay(&self) -> __m128 {
        // SAFETY: `V4` dài 16 byte, thẳng hàng 16.
        unsafe { _mm_load_ps(self.0.as_ptr()) }
    }
    #[inline(always)]
    fn dat(&mut self, v: __m128) {
        // SAFETY: như `lay`.
        unsafe { _mm_store_ps(self.0.as_mut_ptr(), v) }
    }
}

/// Bốn ràng buộc kéo không chung đỉnh (trường như `GoiKeo`, xếp theo cột).
#[derive(Clone, Copy, Debug)]
struct Nhom {
    a: [u32; 4],
    b: [u32; 4],
    l0: V4,
    wa: V4,
    wb: V4,
    alpha: V4,
    nghich_mau: V4,
}

/// Gói kéo đã gom + bộ đệm vị trí và λ.
#[derive(Clone, Debug, Default)]
pub struct KeoBon {
    nhom: Vec<Nhom>,
    /// Lô i = `nhom[lo[i]..lo[i + 1]]`.
    lo: Vec<usize>,
    x: Vec<V4>,
    lambda: Vec<V4>,
}

/// Thứ tự `goi` theo tầng phụ thuộc trên `n` đỉnh (xem đầu tệp). O(E log E).
fn theo_tang(goi: &[GoiKeo], n: usize) -> Vec<usize> {
    let mut cuoi = vec![0u32; n];
    let mut tt: Vec<(u32, usize)> = goi.iter().enumerate().map(|(j, r)| {
        let (a, b) = (r.a as usize, r.b as usize);
        let t = 1 + cuoi[a].max(cuoi[b]);
        (cuoi[a], cuoi[b]) = (t, t);
        (t, j)
    }).collect();
    tt.sort_by_key(|x| x.0);
    tt.into_iter().map(|x| x.1).collect()
}

impl KeoBon {
    /// Gom gói `goi` (chỉ số < `n`) trên `n` đỉnh. λ = 0.
    pub fn dung(&mut self, goi: &[GoiKeo], n: usize) {
        // Cạnh giả: hai đỉnh thừa cách nhau đúng l0 = 1, w = 0 → không bao giờ dời, không suy biến.
        let gia = GoiKeo { a: n as u32, b: n as u32 + 1, l0: 1.0, nghich_mau: 1.0, ..Default::default() };
        // Nhóm/lô gần nhất chạm từng đỉnh.
        let (mut o_nhom, mut o_lo) = (vec![usize::MAX; n], vec![usize::MAX; n]);
        let (mut bon, mut k) = ([gia; 4], 0);
        self.nhom.clear();
        self.lo.clear();
        let mut dong = |bon: &mut [GoiKeo; 4], nhom: &mut Vec<Nhom>| {
            let i = nhom.len();
            let that = || bon.iter().filter(|r| r.a < n as u32).flat_map(|r| [r.a as usize, r.b as usize]);
            let dau = self.lo.last().copied().unwrap_or(0);
            if i == 0 || i - dau == LO || that().any(|v| o_lo[v] == self.lo.len()) {
                self.lo.push(i);
            }
            that().for_each(|v| o_lo[v] = self.lo.len());
            let cot = |f: fn(&GoiKeo) -> f32| V4(bon.map(|r| f(&r)));
            nhom.push(Nhom { a: bon.map(|r| r.a), b: bon.map(|r| r.b), l0: cot(|r| r.l0), wa: cot(|r| r.wa), wb: cot(|r| r.wb), alpha: cot(|r| r.alpha), nghich_mau: cot(|r| r.nghich_mau) });
            *bon = [gia; 4];
        };
        for j in theo_tang(goi, n) {
            let (r, i) = (goi[j], self.nhom.len());
            if k == 4 || (k > 0 && (o_nhom[r.a as usize] == i || o_nhom[r.b as usize] == i)) {
                dong(&mut bon, &mut self.nhom);
                k = 0;
            }
            let i = self.nhom.len();
            (o_nhom[r.a as usize], o_nhom[r.b as usize]) = (i, i);
            bon[k] = r;
            k += 1;
        }
        if k > 0 {
            dong(&mut bon, &mut self.nhom);
        }
        self.lo.push(self.nhom.len());
        self.x.resize(n + 2, V4::default());
        (self.x[n], self.x[n + 1]) = (V4::default(), V4([1.0, 0.0, 0.0, 0.0]));
        self.lambda.resize(self.nhom.len(), V4::default());
        self.xoa_lambda();
    }

    /// Đặt mọi λ = 0.
    pub fn xoa_lambda(&mut self) {
        self.lambda.fill(V4::default());
    }

    /// `so` cặp lượt kéo xuôi rồi ngược trên `x` (đúng `n` đỉnh đã dựng); trả số lần bỏ qua vì suy biến.
    pub fn keo(&mut self, x: &mut [Vec3], so: u32) -> u64 {
        self.x.iter_mut().zip(x.iter()).for_each(|(q, p)| *q = V4([p.x, p.y, p.z, 0.0]));
        let (mut bo, so_lo) = (0, self.lo.len() - 1);
        for _ in 0..so {
            // SAFETY: mọi x86-64 có SSE2.
            (0..so_lo).chain((0..so_lo).rev()).for_each(|i| bo += unsafe { self.mot_lo(i) });
        }
        x.iter_mut().zip(&self.x).for_each(|(p, q)| *p = Vec3::new(q.0[0], q.0[1], q.0[2]));
        bo
    }

    /// Giải một lô: phép tính từng làn y như `nhan::mot_keo`; làn suy biến không dời, không đổi λ.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn mot_lo(&mut self, i: usize) -> u64 {
        let r = self.lo[i]..self.lo[i + 1];
        let (nhom, x) = (&self.nhom[r.clone()], &mut self.x[..]);
        let mut doi = [[_mm_setzero_ps(); 4]; LO];
        let mut tot = 0;
        for ((r, l), doi) in nhom.iter().zip(&mut self.lambda[r]).zip(&mut doi) {
            let d = [0, 1, 2, 3].map(|k| _mm_sub_ps(x[r.a[k] as usize].lay(), x[r.b[k] as usize].lay()));
            let (t0, t1) = (_mm_unpacklo_ps(d[0], d[1]), _mm_unpacklo_ps(d[2], d[3]));
            let (t2, t3) = (_mm_unpackhi_ps(d[0], d[1]), _mm_unpackhi_ps(d[2], d[3]));
            let (dx, dy, dz) = (_mm_movelh_ps(t0, t1), _mm_movehl_ps(t1, t0), _mm_movelh_ps(t2, t3));
            let l2 = _mm_add_ps(_mm_add_ps(_mm_mul_ps(dx, dx), _mm_mul_ps(dy, dy)), _mm_mul_ps(dz, dz));
            let (dai, lam) = (_mm_sqrt_ps(l2), l.lay());
            let dl = _mm_mul_ps(_mm_sub_ps(_mm_sub_ps(r.l0.lay(), dai), _mm_mul_ps(r.alpha.lay(), lam)), r.nghich_mau.lay());
            // |dl| < ∞ ⇒ l2 hữu hạn; l2 ≥ ngưỡng sai khi NaN.
            let huu_han = _mm_cmplt_ps(_mm_andnot_ps(_mm_set1_ps(-0.0), dl), _mm_set1_ps(f32::INFINITY));
            let duoc = _mm_and_ps(_mm_cmpge_ps(l2, _mm_set1_ps(1e-24)), huu_han);
            tot += _mm_movemask_ps(duoc).count_ones();
            l.dat(_mm_add_ps(lam, _mm_and_ps(duoc, dl)));
            let s = _mm_and_ps(duoc, _mm_mul_ps(_mm_mul_ps(dl, dai), _mm_div_ps(_mm_set1_ps(1.0), l2)));
            *doi = [
                _mm_mul_ps(d[0], _mm_shuffle_ps::<0x00>(s, s)),
                _mm_mul_ps(d[1], _mm_shuffle_ps::<0x55>(s, s)),
                _mm_mul_ps(d[2], _mm_shuffle_ps::<0xAA>(s, s)),
                _mm_mul_ps(d[3], _mm_shuffle_ps::<0xFF>(s, s)),
            ];
        }
        for (r, doi) in nhom.iter().zip(&doi) {
            for k in 0..4 {
                let (a, b) = (r.a[k] as usize, r.b[k] as usize);
                x[a].dat(_mm_add_ps(x[a].lay(), _mm_mul_ps(doi[k], _mm_set1_ps(r.wa.0[k]))));
                x[b].dat(_mm_sub_ps(x[b].lay(), _mm_mul_ps(doi[k], _mm_set1_ps(r.wb.0[k]))));
            }
        }
        (4 * nhom.len()) as u64 - tot as u64
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::nhan::{quet_keo, quet_keo_nguoc};

    /// Lưới 13×13 + đường chéo, hàng đầu ghim, thứ tự cạnh xáo tất định, có hai cạnh suy biến: trùng số với bản từng cạnh.
    #[test]
    fn trung_tung_canh() {
        let (m, mut s) = (13usize, 0x9e37_79b9u32);
        let mut ngau = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as f32 / u32::MAX as f32 };
        let mut x: Vec<Vec3> = (0..m * m).map(|i| Vec3::new((i % m) as f32, (i / m) as f32, ngau()) * 0.01 * (0.8 + 0.4 * ngau())).collect();
        x[40] = x[41];
        x[90] = x[90 + m];
        let mut goi: Vec<GoiKeo> = (0..m * m).flat_map(|i| [(i + 1, i % m + 1 < m), (i + m, true), (i + m + 1, i % m + 1 < m)].map(|(j, co)| (i, j, co)))
            .filter(|&(_, j, co)| co && j < m * m)
            .map(|(a, b, _)| {
                let (wa, wb, alpha) = ((a >= m) as u32 as f32 * (1.0 + ngau()), (b >= m) as u32 as f32 * (1.0 + ngau()), 0.1 * ngau());
                GoiKeo { a: a as u32, b: b as u32, l0: 0.01, wa, wb, alpha, nghich_mau: (wa + wb + alpha).recip() }
            }).collect();
        (1..goi.len()).rev().for_each(|i| goi.swap(i, (ngau() * i as f32) as usize));
        let (mut a, mut la, mut bo) = (x.clone(), vec![0.0f32; goi.len()], 0);
        for _ in 0..5 {
            bo += quet_keo(&mut a[..], &goi, &mut la) + quet_keo_nguoc(&mut a[..], &goi, &mut la);
        }
        let mut k = KeoBon::default();
        k.dung(&goi, x.len());
        let mut b = x.clone();
        assert_eq!(k.keo(&mut b, 2) + k.keo(&mut b, 3), bo);
        assert!(bo > 0 && a != x);
        assert_eq!(a, b);
    }
}
