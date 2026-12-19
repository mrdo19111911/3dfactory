//! Lưới ô phẳng cho dò cặp tam giác cắt nhau (`phoi_do::cap_cat_loc`).

/// Lưới ô phẳng (đếm–xếp, thay HashMap — đo lại cặp là phần nặng nhất của bộ sinh): ô trong hộp [lo, hi], gộp `s`
/// ô gốc / ô khi hộp quá lớn (kết quả cặp không đổi theo cỡ ô: cặp cắt nhau luôn chung ô; dò từng tam giác một lần).
/// Trong mỗi ô, tam giác theo thứ tự chỉ số tăng (như bản HashMap cũ).
pub(super) struct BangO {
    lo: glam::IVec3,
    s: i64,
    n: [i64; 3],
    dau: Vec<u32>,
    muc: Vec<u32>,
}

impl BangO {
    const TRAN_O: i64 = 1 << 22;

    pub(super) fn moi(hop: &[(glam::IVec3, glam::IVec3)], lo: glam::IVec3, hi: glam::IVec3, lay_vao: &dyn Fn(&(glam::IVec3, glam::IVec3)) -> bool) -> Self {
        let d = |k: usize| hi[k] as i64 - lo[k] as i64 + 1;
        let mut s = 1i64;
        while (0..3).map(|k| (d(k) + s - 1) / s).product::<i64>() > Self::TRAN_O {
            s *= 2;
        }
        let mut b = BangO { lo, s, n: [0, 1, 2].map(|k| (d(k) + s - 1) / s), dau: Vec::new(), muc: Vec::new() };
        let ncell = (b.n[0] * b.n[1] * b.n[2]) as usize;
        let mut dau = vec![0u32; ncell + 1];
        let chon: Vec<(u32, glam::IVec3, glam::IVec3)> = hop.iter().enumerate()
            .filter(|(_, h)| lay_vao(h) && !h.1.cmplt(lo).any() && !h.0.cmpgt(hi).any())
            .map(|(k, h)| (k as u32, b.o(h.0.max(lo)), b.o(h.1.min(hi)))).collect();
        for (_, a, c) in &chon {
            for x in a.x..=c.x { for y in a.y..=c.y { for z in a.z..=c.z { dau[b.chi(x, y, z) + 1] += 1; } } }
        }
        for i in 0..ncell {
            dau[i + 1] += dau[i];
        }
        let mut dien = dau.clone();
        let mut muc = vec![0u32; dau[ncell] as usize];
        for (k, a, c) in &chon {
            for x in a.x..=c.x { for y in a.y..=c.y { for z in a.z..=c.z {
                let i = b.chi(x, y, z);
                muc[dien[i] as usize] = *k;
                dien[i] += 1;
            } } }
        }
        (b.dau, b.muc) = (dau, muc);
        b
    }

    /// Ô (đã gộp) của ô gốc `v` ∈ [lo, hi].
    pub(super) fn o(&self, v: glam::IVec3) -> glam::IVec3 {
        glam::IVec3::from_array([0, 1, 2].map(|k| ((v[k] as i64 - self.lo[k] as i64) / self.s) as i32))
    }

    fn chi(&self, x: i32, y: i32, z: i32) -> usize {
        ((z as i64 * self.n[1] + y as i64) * self.n[0] + x as i64) as usize
    }

    /// Tam giác trong ô (rỗng nếu ngoài lưới).
    pub(super) fn trong(&self, x: i32, y: i32, z: i32) -> &[u32] {
        let ngoai = [x, y, z].iter().zip(self.n).any(|(&v, n)| v < 0 || v as i64 >= n);
        if ngoai {
            return &[];
        }
        let i = self.chi(x, y, z);
        &self.muc[self.dau[i] as usize..self.dau[i + 1] as usize]
    }
}

#[cfg(test)]
mod thu {
    use crate::kieu::Vec3;
    use crate::phoi_do::{tam_cat, BoDoPhoi};
    use crate::phoi_kieu::VaoPhoiHop;

    /// Dò cặp qua lưới ô trùng dò vét cạn (mọi cặp không chung đỉnh), cả bản `loc`.
    #[test]
    fn trung_vet_can() {
        let mut x = 0x2545f4914f6cdd1du64;
        let mut r = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 40) as f32 / (1u64 << 24) as f32 };
        // 200 tam giác nhỏ (cạnh ~1 mm) rải trong hộp 1 cm: ô ~2 mm, nhiều ô.
        let mut nen = Vec::new();
        for _ in 0..200 {
            let c = Vec3::new(r(), r(), r()) * 0.01;
            nen.extend((0..3).map(|_| c + (Vec3::new(r(), r(), r()) - 0.5) * 0.002));
        }
        let tam: Vec<[u32; 3]> = (0..200u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect();
        let (bo_tam, dong) = (vec![false; tam.len()], vec![true; nen.len()]);
        let bo = BoDoPhoi::moi(&VaoPhoiHop { nen: &nen, tam: &tam, bo_tam: &bo_tam, dong: &dong });
        let q = |t: [u32; 3]| t.map(|i| nen[i as usize]);
        let mut vet = Vec::new();
        for k in 0..tam.len() {
            for m in k + 1..tam.len() {
                if tam_cat(q(tam[k]), q(tam[m])) {
                    vet.push((k as u32, m as u32));
                }
            }
        }
        assert!(!vet.is_empty());
        assert_eq!(bo.cap_cat(&nen).iter().map(|c| (c.0, c.1)).collect::<Vec<_>>(), vet);
        let loc: Vec<bool> = (0..600).map(|i| i < 60).collect();
        let vet_loc: Vec<_> = vet.iter().copied().filter(|&(k, m)| k < 20 || m < 20).collect();
        assert_eq!(bo.cap_cat_loc(&nen, Some(&loc)).iter().map(|c| (c.0, c.1)).collect::<Vec<_>>(), vet_loc);
    }
}
