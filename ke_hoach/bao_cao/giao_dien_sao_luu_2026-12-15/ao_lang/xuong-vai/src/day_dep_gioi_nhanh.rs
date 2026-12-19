//! `gioi_han` của `DayDep` (giới hạn giãn lưới hiển thị xen thoát) bản NHANH, kết quả TRÙNG BIT bản gốc (`day_dep_gioi`):
//! - cạnh chỉ được thử lại khi một đầu vừa dời (chiếu hoặc thoát) kể từ lần thử trước — như `gioi_han_nhanh` của proxy;
//! - đỉnh vừa dời chỉ truy vấn kc khi cận dưới Lipschitz không chứng minh được kc ≥ `KHE_DEP`: với trường 1-Lipschitz
//!   đúng dưới `lip`, kc(p) ≥ min(d_cu, lip) − |p − p_cu| (d_cu = kc đã biết ở p_cu); khi đó bản gốc truy vấn rồi bỏ
//!   qua (kc ≥ KHE) — cùng kết quả. (Ghi chú `day_truot`: KcHop của thân tự chồng KHÔNG Lipschitz → chỉ dùng với `lip`.)
//! ĐO 2026-12-16 (`tests/do_ao_nhanh_kb.rs`): bản gốc chiếm 4–17 ms/khung khi đi bộ, ~125 ms squat công sở.

use super::{thoat_theo_vet, DayDep, GIOI_DEP, KHE_DEP, VONG_DEP};
use crate::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

/// Dung sai số học (m) cộng vào cận Lipschitz.
const DUNG_SAI_LIP: f32 = 1e-5;

impl DayDep {
    /// Như `gioi_han(dep, kc)` (trùng bit khi `so_vong` ≥ `VONG_DEP`). `goc` = lưới dựng, `lip` như `dinh_nhanh`.
    pub(super) fn gioi_han_nhanh(&self, dep: &mut [Vec3], goc: &[Vec3], kc: &dyn TruongKc, lip: f32, so_vong: usize) {
        gioi_han_nhanh(&self.canh, &self.kc_dung, dep, goc, kc, lip, so_vong)
    }
}

/// Thân của `DayDep::gioi_han_nhanh` theo trường (để chạy song song với bước trượt). `kc_dung` = kc tại `goc`.
#[allow(clippy::too_many_arguments)]
pub(super) fn gioi_han_nhanh(canh: &[(u32, u32, f32)], kc_dung: &[(f32, Vec3)], dep: &mut [Vec3], goc: &[Vec3], kc: &dyn TruongKc, lip: f32, so_vong: usize) {
    {
        let (n, m) = (dep.len(), canh.len());
        // Kề đỉnh → chỉ số cạnh (CSR), dựng mỗi lần gọi: O(n + E).
        let mut dau = vec![0u32; n + 1];
        canh.iter().for_each(|c| (dau[c.0 as usize + 1] += 1, dau[c.1 as usize + 1] += 1).1);
        (0..n).for_each(|i| dau[i + 1] += dau[i]);
        let mut ke = vec![0u32; dau[n] as usize];
        let mut vt: Vec<u32> = dau[..n].to_vec();
        for (k, c) in canh.iter().enumerate() {
            for v in [c.0 as usize, c.1 as usize] {
                (ke[vt[v] as usize] = k as u32, vt[v] += 1);
            }
        }
        // kc đã biết mỗi đỉnh: (vị trí, kc) — từ `kc_dung` nếu đỉnh còn đúng chỗ dựng.
        let mut biet: Vec<(Vec3, f32)> = (0..n).map(|i| match kc_dung.get(i) {
            Some(k) if dep[i] == goc[i] && k.0.is_finite() => (dep[i], k.0),
            _ => (Vec3::NAN, f32::NAN),
        }).collect();
        let he = (1.0 + GIOI_DEP) * (1.0 + GIOI_DEP);
        let mut ung = vec![true; m];
        let (mut doi, mut ds) = (vec![false; n], Vec::<u32>::new());
        let mut cu = dep.to_vec();
        let danh = |ung: &mut [bool], v: usize| ke[dau[v] as usize..dau[v + 1] as usize].iter().for_each(|&k| ung[k as usize] = true);
        for _ in 0..so_vong.min(VONG_DEP) {
            cu.copy_from_slice(dep);
            let mut vuot = false;
            for k in (0..m).chain((0..m).rev()) {
                if !std::mem::replace(&mut ung[k], false) {
                    continue;
                }
                let (a, b, l0) = canh[k];
                let (a, b) = (a as usize, b as usize);
                let d = dep[a] - dep[b];
                let (l2, lim2) = (d.length_squared(), l0 * l0 * he);
                if l2 > lim2 && l2.is_finite() {
                    let l = l2.sqrt();
                    let s = 0.5 * (l - lim2.sqrt()) / l;
                    (dep[a] -= d * s, dep[b] += d * s);
                    for v in [a, b] {
                        danh(&mut ung, v);
                        if !std::mem::replace(&mut doi[v], true) {
                            ds.push(v as u32);
                        }
                    }
                    vuot = true;
                }
            }
            ds.sort_unstable();
            for &v in &ds {
                let (v, p) = (v as usize, dep[v as usize]);
                doi[v] = false;
                let (pc, dc) = biet[v];
                if dc.is_finite() && dc.min(lip) - p.distance(pc) - DUNG_SAI_LIP >= KHE_DEP {
                    continue;
                }
                let d = kc.kc(p).0;
                biet[v] = (p, d);
                if d < KHE_DEP {
                    dep[v] = thoat_theo_vet(kc, p, Some(cu[v]));
                    if dep[v] != p {
                        biet[v] = (Vec3::NAN, f32::NAN);
                        danh(&mut ung, v);
                    }
                }
            }
            ds.clear();
            if !vuot {
                break;
            }
        }
    }
}
