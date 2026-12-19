//! B2 của `day_dep` (xem đầu `day_dep.rs`): thoát nhất quán theo MẢNG rồi làm trơn trường dời bằng `giai_lap::giai_tq`.

use super::{thoat, thoat_theo_vet, DayDep, DOI_MAX, KHE_DEP, LUOT_BU, VONG_CG_TRON, W_RANG, W_TU_DO};
use crate::giai_lap::{giai_tq, ThamSoLap};
use crate::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

/// Gốc union-find (nén nửa đường).
fn re(c: &mut [u32], mut x: u32) -> u32 {
    while c[x as usize] != x {
        c[x as usize] = c[c[x as usize] as usize];
        x = c[x as usize];
    }
    x
}

impl DayDep {
    /// B2 (xem đầu tệp): thoát nhất quán theo mảng rồi làm trơn trường dời của đỉnh ngoài khối cứng.
    pub(super) fn lam_tron(&mut self, goc: &[Vec3], dep: &mut [Vec3], vet: &[bool], kc: &dyn TruongKc, co_vet: bool) {
        let n = dep.len();
        let mut khoi = vec![false; n];
        self.khoi.iter().flatten().for_each(|&i| khoi[i as usize] = true);
        let doi: Vec<bool> = (0..n).map(|i| dep[i] != goc[i] && !khoi[i] && dep[i].is_finite() && goc[i].is_finite()).collect();
        if !doi.contains(&true) {
            self.d_truoc.clear();
            return;
        }
        let mut cha: Vec<u32> = (0..n as u32).collect();
        for &(a, b, _) in self.canh.iter().filter(|e| doi[e.0 as usize] && doi[e.1 as usize]) {
            let (ra, rb) = (re(&mut cha, a), re(&mut cha, b));
            cha[ra.max(rb) as usize] = ra.min(rb);
        }
        let mut huong = vec![Vec3::ZERO; n];
        for i in (0..n).filter(|&i| doi[i] && vet[i]) {
            huong[re(&mut cha, i as u32) as usize] += (dep[i] - goc[i]).normalize_or_zero();
        }
        for i in (0..n).filter(|&i| doi[i] && !vet[i]) {
            let u = huong[re(&mut cha, i as u32) as usize].normalize_or_zero();
            let c = goc[i] + u * DOI_MAX;
            if u != Vec3::ZERO && kc.kc(c).0 >= KHE_DEP {
                dep[i] = thoat_theo_vet(kc, goc[i], Some(c));
            }
        }
        let delta: Vec<Vec3> = (0..n).map(|i| if doi[i] { dep[i] - goc[i] } else { Vec3::ZERO }).collect();
        let w: Vec<f32> = doi.iter().map(|&m| if m { W_RANG } else { W_TU_DO }).collect();
        let ts = ThamSoLap { kappa: 1.0, vong_cg: VONG_CG_TRON, sai_so: 1e-8 };
        if self.d_truoc.len() != n {
            self.d_truoc = vec![Vec3::ZERO; n];
        }
        let (mut dich, mut vp, mut w) = (delta, vec![Vec3::ZERO; n], w);
        let Some(lap) = self.lap.as_ref() else { return };
        // Lượt ngoài: giải màn chắn; đỉnh nào (ngoài khối) còn trong khe thì thành đỉnh ràng với đích = D + độ dời
        // thoát của chính nó (gần mặt nên nhỏ), giải lại. Hết lượt mới `thoat` từng đỉnh phần dư.
        for _ in 0..LUOT_BU {
            vp.iter_mut().zip(&dich).zip(&w).for_each(|((v, d), &wi)| *v = *d * wi);
            giai_tq(lap, &w, &vp, &ts, &mut self.d_truoc, &mut self.nho_lap);
            let mut thieu = false;
            for i in (0..n).filter(|&i| !khoi[i] && goc[i].is_finite() && self.d_truoc[i].is_finite()) {
                let p = goc[i] + self.d_truoc[i];
                if kc.kc(p).0 < KHE_DEP {
                    (dich[i], w[i], thieu) = (self.d_truoc[i] + thoat(kc, p) - p, W_RANG, true);
                }
            }
            if !thieu {
                break;
            }
        }
        for i in (0..n).filter(|&i| !khoi[i] && goc[i].is_finite() && self.d_truoc[i].is_finite()) {
            let p = goc[i] + self.d_truoc[i];
            dep[i] = if kc.kc(p).0 < KHE_DEP { thoat_theo_vet(kc, p, co_vet.then(|| self.truoc[i])) } else { p };
        }
    }
}
