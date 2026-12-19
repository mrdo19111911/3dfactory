//! Phép đo một dáng combo (MAT-6.3): cặp tam giác da cắt nhau (lưới băm, không chung đỉnh; độ sâu = quãng tối thiểu
//! phải đẩy để tách), giãn cạnh so lưới nghỉ (max, p99, chỗ), tam giác lật. Dùng cho bộ sinh hình sửa; test chấm
//! bằng phép đo độc lập của `xuong-mat-vung/tests/do_vung`.

use crate::kieu::Vec3;
use crate::phoi_kieu::{DoPhoiHop, VaoPhoiHop};
use crate::phoi_o::BangO;
use std::collections::HashSet;

/// Đoạn [a, b] cắt tam giác (Möller–Trumbore, kể cả biên).
fn doan_cat(a: Vec3, b: Vec3, [q0, q1, q2]: [Vec3; 3]) -> bool {
    let (e1, e2, d) = (q1 - q0, q2 - q0, b - a);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-24 {
        return false;
    }
    let (f, s) = (1.0 / det, a - q0);
    let u = f * s.dot(h);
    let q = s.cross(e1);
    let (v, t) = (f * d.dot(q), f * e2.dot(q));
    (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)
}

/// Hai tam giác (toạ độ) cắt nhau: một cạnh của tam giác này xuyên tam giác kia.
pub fn tam_cat(a: [Vec3; 3], b: [Vec3; 3]) -> bool {
    (0..3).any(|k| doan_cat(a[k], a[(k + 1) % 3], b) || doan_cat(b[k], b[(k + 1) % 3], a))
}

/// Độ sâu cặp cắt (m): phần lấn ít hơn của mỗi tam giác sang mặt phẳng tam giác kia, lấy nhỏ hơn hai chiều.
pub fn do_sau(a: [Vec3; 3], b: [Vec3; 3]) -> f32 {
    let lan = |a: [Vec3; 3], b: [Vec3; 3]| {
        let n = (b[1] - b[0]).cross(b[2] - b[0]).normalize_or_zero();
        let (d, m) = a.iter().fold((0.0f32, 0.0f32), |(d, m), p| {
            let s = (*p - b[0]).dot(n);
            (d.max(s), m.max(-s))
        });
        d.min(m)
    };
    lan(a, b).min(lan(b, a))
}

/// Bộ đo dựng một lần trên lưới nghỉ.
pub struct BoDoPhoi {
    pub tam: Vec<[u32; 3]>,
    pub bo_tam: Vec<bool>,
    /// Cạnh không trùng của da và độ dài nghỉ.
    pub canh: Vec<(u32, u32)>,
    pub dai0: Vec<f32>,
    /// Cạnh trung vị của da (m) — thước đo cỡ lưới.
    pub canh_tv: f32,
    phap0: Vec<Vec3>,
    nghi: HashSet<(u32, u32)>,
    /// Cặp cắt (k < m, sâu) và tỉ số giãn ở lưới nghỉ — gốc đo nhanh dáng chỉ dời một phần (`phoi_trang`).
    pub(crate) cap0: Vec<(u32, u32, f32)>,
    pub(crate) gian0: Vec<f32>,
    /// Lưới nghỉ (phía đúng của cặp cắt khi đẩy tách).
    pub nen: Vec<Vec3>,
}

/// Cạnh không trùng của tập tam giác.
pub fn canh_cua(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
    e.sort_unstable();
    e.dedup();
    e
}

fn lay(p: &[Vec3], t: [u32; 3]) -> [Vec3; 3] {
    t.map(|i| p[i as usize])
}

impl BoDoPhoi {
    pub fn moi(vao: &VaoPhoiHop) -> Self {
        let canh = canh_cua(vao.tam);
        let dai0: Vec<f32> = canh.iter().map(|&(a, b)| vao.nen[a as usize].distance(vao.nen[b as usize])).collect();
        let mut s = dai0.clone();
        s.sort_unstable_by(f32::total_cmp);
        let canh_tv = s.get(s.len() / 2).copied().unwrap_or(1e-3).max(1e-6);
        let phap0 = vao.tam.iter().map(|t| { let q = lay(vao.nen, *t); (q[1] - q[0]).cross(q[2] - q[0]) }).collect();
        let mut bo = BoDoPhoi { tam: vao.tam.to_vec(), bo_tam: vao.bo_tam.to_vec(), canh, dai0, canh_tv, phap0, nghi: HashSet::new(), cap0: Vec::new(), gian0: Vec::new(), nen: vao.nen.to_vec() };
        bo.cap0 = bo.cap_cat(vao.nen);
        bo.nghi = bo.cap0.iter().map(|&(a, b, _)| (a, b)).collect();
        bo.gian0 = bo.gian(vao.nen);
        bo
    }

    /// Mọi cặp tam giác cắt nhau trên dáng `p`: (k < m, độ sâu m). Lưới băm ô = 2 × cạnh trung vị; thứ tự tất định.
    pub fn cap_cat(&self, p: &[Vec3]) -> Vec<(u32, u32, f32)> {
        self.cap_cat_loc(p, None)
    }

    /// Như `cap_cat` nhưng chỉ các cặp có ít nhất một tam giác chạm đỉnh `loc` (None = mọi cặp).
    pub fn cap_cat_loc(&self, p: &[Vec3], loc: Option<&[bool]>) -> Vec<(u32, u32, f32)> {
        let o = 2.0 * self.canh_tv;
        let ob = |v: Vec3| (v / o).floor().as_ivec3();
        // Hộp bao thực (nới 0,1 µm ≫ sai số làm tròn f32 ở cỡ mặt) — loại nhanh cặp không chạm trước phép thử cắt.
        let hf: Vec<(Vec3, Vec3)> = self.tam.iter().map(|t| {
            let q = lay(p, *t);
            (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]))
        }).collect();
        let hop: Vec<(glam::IVec3, glam::IVec3)> = hf.iter().map(|&(a, b)| (ob(a), ob(b))).collect();
        // Có `loc`: chỉ băm tam giác chạm hộp bao (theo ô) của các tam giác chạm `loc` — cặp ngoài hộp không thể có.
        // Tam giác bay xa (> 64 ô, dữ liệu hỏng) bỏ khỏi băm để không nổ bộ nhớ.
        let ch: Vec<bool> = self.tam.iter().map(|t| loc.is_none_or(|l| t.iter().any(|&i| l[i as usize]))).collect();
        let hop_lo = |(a, b): &(glam::IVec3, glam::IVec3)| (*b - *a).max_element() <= 64;
        let (mut lo, mut hi) = (glam::IVec3::MAX, glam::IVec3::MIN);
        for (h, _) in hop.iter().zip(&ch).filter(|(h, &c)| c && (loc.is_some() || hop_lo(h))) {
            (lo, hi) = (lo.min(h.0), hi.max(h.1));
        }
        if lo.cmpgt(hi).any() {
            return Vec::new();
        }
        let bam = BangO::moi(&hop, lo, hi, &hop_lo);
        let mut ra = Vec::new();
        let mut thay = vec![u32::MAX; self.tam.len()];
        for (k, (a, b)) in hop.iter().enumerate().filter(|(k, _)| ch[*k]) {
            let (t, qk) = (self.tam[k], lay(p, self.tam[k]));
            let (lk, hk) = (hf[k].0 - Vec3::splat(1e-7), hf[k].1 + Vec3::splat(1e-7));
            let (a, b) = (bam.o(a.max(lo)), bam.o(b.min(hi)));
            for x in a.x..=b.x { for y in a.y..=b.y { for z in a.z..=b.z {
                for &m in bam.trong(x, y, z) {
                    let u = self.tam[m as usize];
                    // Cả hai chạm `loc` thì chỉ xét một lần (k < m); không thì xét từ phía chạm.
                    if m as usize == k || (m as usize) < k && ch[m as usize] || thay[m as usize] == k as u32 || t.iter().any(|i| u.contains(i)) {
                        continue;
                    }
                    thay[m as usize] = k as u32;
                    let (lm, hm) = hf[m as usize];
                    if lm.cmpgt(hk).any() || hm.cmplt(lk).any() {
                        continue;
                    }
                    let qm = lay(p, u);
                    if tam_cat(qk, qm) {
                        ra.push(((k as u32).min(m), (k as u32).max(m), do_sau(qk, qm)));
                    }
                }
            } } }
        }
        ra.sort_unstable_by_key(|c| (c.0, c.1));
        ra
    }

    /// Cặp "thêm": không có ở lưới nghỉ và không chạm tam giác lót khuất.
    pub fn la_them(&self, a: u32, b: u32) -> bool {
        !self.nghi.contains(&(a, b)) && !self.bo_tam[a as usize] && !self.bo_tam[b as usize]
    }

    /// Đo dáng `p`: cặp cắt hai cách đếm (`sau_cham` m = ngưỡng chấm độ sâu), giãn cạnh, tam giác lật.
    pub fn do_dang(&self, p: &[Vec3], sau_cham: f32, gian_toi_da: f32) -> DoPhoiHop {
        let cap = self.cap_cat(p);
        let mut r = DoPhoiHop { cap_tuyet_doi: cap.len(), ..Default::default() };
        for &(a, b, s) in &cap {
            r.sau_tuyet_doi_mm = r.sau_tuyet_doi_mm.max(s * 1e3);
            if self.la_them(a, b) {
                r.cap_them += 1;
                r.cap_them_sau += usize::from(s > sau_cham);
                r.sau_them_mm = r.sau_them_mm.max(s * 1e3);
            }
        }
        let g = self.gian(p);
        let mut s = g.clone();
        s.sort_unstable_by(f32::total_cmp);
        if let Some((k, &m)) = g.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)) {
            (r.gian_max, r.canh_max) = (m, self.canh[k]);
        }
        r.gian_p99 = s.get(((s.len() as f32 * 0.99) as usize).min(s.len().saturating_sub(1))).copied().unwrap_or(0.0);
        r.so_canh_qua = g.iter().filter(|&&x| x > gian_toi_da).count();
        r.mat_lat = self.tam.iter().zip(&self.phap0).filter(|(t, n0)| {
            let q = lay(p, **t);
            (q[1] - q[0]).cross(q[2] - q[0]).dot(**n0) < 0.0
        }).count();
        r
    }

    /// Tỉ số giãn từng cạnh (độ dài dáng / độ dài nghỉ).
    pub fn gian(&self, p: &[Vec3]) -> Vec<f32> {
        self.canh.iter().zip(&self.dai0).map(|(&(a, b), &l)| p[a as usize].distance(p[b as usize]) / l.max(1e-12)).collect()
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn hai_tam_cat_va_khong_cat() {
        // Hai tam giác vuông góc đan nhau: cắt, sâu = phần lấn nhỏ hơn.
        let nen = vec![
            Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.2, 0.2, -0.1), Vec3::new(0.2, 0.2, 0.3), Vec3::new(0.3, 0.5, 0.3),
        ];
        let tam = [[0, 1, 2], [3, 4, 5]];
        assert!(tam_cat(lay(&nen, tam[0]), lay(&nen, tam[1])));
        assert!((do_sau(lay(&nen, tam[0]), lay(&nen, tam[1])) - 0.1).abs() < 1e-6);
        let mut xa = nen.clone();
        xa[3..].iter_mut().for_each(|p| p.z += 0.5);
        assert!(!tam_cat(lay(&xa, tam[0]), lay(&xa, tam[1])));
        let (bo, dong) = ([false; 2], [true; 6]);
        let b = BoDoPhoi::moi(&VaoPhoiHop { nen: &xa, tam: &tam, bo_tam: &bo, dong: &dong });
        assert_eq!(b.cap_cat(&xa).len(), 0);
        let d = b.do_dang(&nen, 0.05, 2.0);
        assert_eq!((d.cap_tuyet_doi, d.cap_them, d.cap_them_sau), (1, 1, 1));
        assert_eq!(b.do_dang(&nen, 0.2, 2.0).cap_them_sau, 0);
    }
}
