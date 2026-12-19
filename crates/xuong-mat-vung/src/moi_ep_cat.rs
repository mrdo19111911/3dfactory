//! Cắt cạnh–tam giác giữa hai môi (MAT-5.6) cho bước dựng trường khép `moi_ep` (đã chuyển vào `bo_sao_luu_2026-12-14\mat\`): các cặp cắt ở lưới nghỉ (chỗ hai
//! môi cài răng lược sẵn có), cặp cạnh gần chạm suy biến ở lưới nghỉ, và cặp cắt MỚI trên một dáng thử (để trường
//! khép tự bớt chỗ làm hai môi xuyên nhau). Chỉ chạy lúc dựng, không lúc trộn.

use crate::kieu::Vec3;

/// Khoá cặp cắt: (cạnh a < b, tam giác).
type Khoa = (u32, u32, [u32; 3]);

/// Cạnh [pa, pb] cắt tam giác (Möller–Trumbore) → độ sâu = đầu cạnh gần mặt phẳng tam giác hơn; None nếu không cắt.
pub fn cat_canh(pa: Vec3, pb: Vec3, [q0, q1, q2]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2, d) = (q1 - q0, q2 - q0, pb - pa);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-18 {
        return None;
    }
    let (f, s) = (1.0 / det, pa - q0);
    let u = f * s.dot(h);
    let q = s.cross(e1);
    let v = f * d.dot(q);
    let t = f * e2.dot(q);
    if !(0.0..=1.0).contains(&u) || v < 0.0 || u + v > 1.0 || !(0.0..=1.0).contains(&t) {
        return None;
    }
    let nm = e1.cross(e2).normalize_or_zero();
    Some((pa - q0).dot(nm).abs().min((pb - q0).dot(nm).abs()))
}

/// Khoảng cách giữa hai ĐOẠN [p1, q1] và [p2, q2] (kẹp tham số trong [0, 1]).
pub fn doan_doan(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> f32 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f, c, b) = (d1.dot(d1), d2.dot(d2), d2.dot(r), d1.dot(r), d1.dot(d2));
    if a < 1e-30 || e < 1e-30 {
        return p1.distance(p2).min(q1.distance(q2)).min(p1.distance(q2)).min(q1.distance(p2));
    }
    let mau = a * e - b * b;
    let mut s = if mau > 1e-30 { ((b * f - c * e) / mau).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e;
    if t < 0.0 {
        t = 0.0;
        s = (-c / a).clamp(0.0, 1.0);
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) / a).clamp(0.0, 1.0);
    }
    (p1 + d1 * s).distance(p2 + d2 * t)
}

/// Cạnh không trùng của tập tam giác.
fn canh_cua(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
    e.sort_unstable();
    e.dedup();
    e
}

/// Hộp bao của các đỉnh `ds` trên dáng `p`.
fn hop(p: &[Vec3], ds: &[u32]) -> (Vec3, Vec3) {
    ds.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(p[i as usize]), hi.max(p[i as usize])))
}

/// Hai môi (0 = trên, 1 = dưới): cạnh, tam giác và các cặp cắt ở lưới nghỉ (đã sắp xếp).
pub struct CatMoi {
    canh: [Vec<(u32, u32)>; 2],
    tam: [Vec<[u32; 3]>; 2],
    nghi: Vec<Khoa>,
}

impl CatMoi {
    pub fn dung(nghi: &[Vec3], tam: [Vec<[u32; 3]>; 2]) -> Self {
        let canh = [canh_cua(&tam[0]), canh_cua(&tam[1])];
        let mut c = CatMoi { canh, tam, nghi: Vec::new() };
        c.nghi = c.cat(nghi, None);
        c.nghi.sort_unstable();
        c
    }

    /// Mọi cặp (cạnh môi này, tam giác môi kia) cắt nhau trên dáng `p`; `dong` (nếu có): chỉ xét cặp có ít nhất một
    /// đỉnh dời (cặp đứng yên giữ nguyên như lưới nghỉ). Lọc nhanh: tam giác sắp theo x, quét theo hộp bao.
    fn cat(&self, p: &[Vec3], dong: Option<&[bool]>) -> Vec<Khoa> {
        let doi = |i: u32| dong.is_none_or(|m| m.get(i as usize).copied().unwrap_or(false));
        let mut out = Vec::new();
        for k in 0..2 {
            let mut ds: Vec<((Vec3, Vec3), [u32; 3], bool)> = self.tam[1 - k].iter().map(|t| (hop(p, t), *t, t.iter().any(|&i| doi(i)))).collect();
            ds.sort_unstable_by(|a, b| a.0 .0.x.total_cmp(&b.0 .0.x));
            let rong = ds.iter().map(|x| x.0 .1.x - x.0 .0.x).fold(0.0f32, f32::max);
            let lo_x: Vec<f32> = ds.iter().map(|x| x.0 .0.x).collect();
            for &(a, b) in &self.canh[k] {
                let (lo, hi) = hop(p, &[a, b]);
                let canh_dong = doi(a) || doi(b);
                let (dau, cuoi) = (lo_x.partition_point(|&x| x < lo.x - rong), lo_x.partition_point(|&x| x <= hi.x));
                for &((tlo, thi), t, td) in &ds[dau..cuoi] {
                    if !(canh_dong || td) || lo.cmpgt(thi).any() || hi.cmplt(tlo).any() {
                        continue;
                    }
                    if cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])).is_some() {
                        out.push((a, b, t));
                    }
                }
            }
        }
        out
    }

    /// Các cặp (cạnh môi này, tam giác môi kia) cắt nhau ở lưới nghỉ (đã sắp xếp).
    pub fn cap_nghi(&self) -> &[(u32, u32, [u32; 3])] {
        &self.nghi
    }

    /// Đỉnh thuộc cặp cắt ở lưới nghỉ (chỗ hai môi cài răng lược).
    pub fn dinh_cai(&self) -> Vec<u32> {
        self.nghi.iter().flat_map(|&(a, b, t)| [a, b, t[0], t[1], t[2]]).collect()
    }

    /// Đỉnh của các cặp cắt MỚI (không có ở lưới nghỉ) trên dáng `p`; `dong` = đỉnh có doi so với lưới nghỉ.
    pub fn dinh_cat_moi(&self, p: &[Vec3], dong: &[bool]) -> Vec<u32> {
        self.cat(p, Some(dong)).into_iter().filter(|k| self.nghi.binary_search(k).is_err()).flat_map(|(a, b, t)| [a, b, t[0], t[1], t[2]]).collect()
    }

    /// Đỉnh của các cặp (cạnh môi trên, cạnh môi dưới) không chung đỉnh, cách nhau (đoạn–đoạn) < `nguong` trên dáng
    /// `p`: hai môi chạm suy biến — mọi doi tương đối ở đó đều đẩy cạnh này qua mặt môi kia.
    pub fn dinh_suy_bien(&self, p: &[Vec3], nguong: f32) -> Vec<u32> {
        let mut duoi: Vec<((Vec3, Vec3), (u32, u32))> = self.canh[1].iter().map(|&(a, b)| (hop(p, &[a, b]), (a, b))).collect();
        duoi.sort_unstable_by(|x, y| x.0 .0.x.total_cmp(&y.0 .0.x));
        let lo_x: Vec<f32> = duoi.iter().map(|x| x.0 .0.x).collect();
        let mut out = Vec::new();
        for &(a, b) in &self.canh[0] {
            let (lo, hi) = hop(p, &[a, b]);
            let het = lo_x.partition_point(|&x| x <= hi.x + nguong);
            for &((dlo, dhi), (c, d)) in &duoi[..het] {
                if (dhi - lo).cmplt(Vec3::splat(-nguong)).any() || (hi - dlo).cmplt(Vec3::splat(-nguong)).any() || [a, b].iter().any(|i| *i == c || *i == d) {
                    continue;
                }
                if doan_doan(p[a as usize], p[b as usize], p[c as usize], p[d as usize]) < nguong {
                    out.extend([a, b, c, d]);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn doan_doan_va_suy_bien() {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        assert!((doan_doan(v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.5, 1e-3, -1.0), v(0.5, 1e-3, 1.0)) - 1e-3).abs() < 1e-7);
        assert!((doan_doan(v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(2.0, 0.0, 0.0), v(3.0, 0.0, 0.0)) - 1.0).abs() < 1e-7);
        // Môi trên: tam giác (0,1,2) cao 1e-3; môi dưới: (3,4,5) có cạnh 3–4 bắt chéo dưới cạnh 0–1 cách 1e-4.
        let p = vec![v(0.0, 1e-4, 0.0), v(1.0, 1e-4, 0.0), v(0.5, 1e-3, 1.0), v(0.5, 0.0, -0.5), v(0.5, 0.0, 0.5), v(0.5, -1e-3, -1.0)];
        let cm = CatMoi::dung(&p, [vec![[0, 1, 2]], vec![[3, 4, 5]]]);
        assert!(cm.dinh_cai().is_empty());
        let mut s = cm.dinh_suy_bien(&p, 2e-4);
        s.sort_unstable();
        s.dedup();
        assert_eq!(s, vec![0, 1, 3, 4]);
        assert!(cm.dinh_suy_bien(&p, 5e-5).is_empty());
        // Hạ cạnh 0–1 xuống dưới cạnh 3–4: cặp cắt mới.
        let mut q = p.clone();
        q[0].y -= 1e-3;
        q[1].y -= 1e-3;
        let dong = [true, true, false, false, false, false];
        assert!(!cm.dinh_cat_moi(&q, &dong).is_empty());
        assert!(cm.dinh_cat_moi(&p, &dong).is_empty());
    }
}
