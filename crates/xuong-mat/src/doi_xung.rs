//! Cặp đỉnh gương qua mặt phẳng x = 0 (lưới băm không gian tự viết, O(n)) + đo lệch trái/phải (MAT-1.4).
//! Hệ glTF: gương của (x, y, z) là (−x, y, z); đơn vị vào mét, số đo ra mm.

use std::collections::HashMap;

use crate::kieu::Vec3;

/// Ô của lưới băm (chỉ số nguyên theo 3 trục).
type O = [i64; 3];

/// Lưới băm đều: ô cạnh `canh` → các đỉnh trong ô. Mọi điểm cách q < `canh` nằm trong 27 ô quanh ô của q.
struct LuoiBam {
    canh: f32,
    o: HashMap<O, Vec<u32>>,
}

impl LuoiBam {
    fn o_cua(&self, p: Vec3) -> O {
        let f = |v: f32| (v / self.canh).floor() as i64;
        [f(p.x), f(p.y), f(p.z)]
    }

    fn dung(dinh: &[Vec3], canh: f32) -> Self {
        let mut l = LuoiBam { canh, o: HashMap::with_capacity(dinh.len()) };
        for (i, p) in dinh.iter().enumerate() {
            let k = l.o_cua(*p);
            l.o.entry(k).or_default().push(i as u32);
        }
        l
    }

    /// Đỉnh gần `q` nhất với khoảng cách < `canh` (hoà → chỉ số nhỏ hơn, cho tất định).
    fn gan_nhat(&self, dinh: &[Vec3], q: Vec3) -> Option<(u32, f32)> {
        let [a, b, c] = self.o_cua(q);
        let mut tot: Option<(u32, f32)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(ds) = self.o.get(&[a + dx, b + dy, c + dz]) else { continue };
                    for &j in ds {
                        let d = dinh[j as usize].distance(q);
                        let hon = match tot {
                            None => d < self.canh,
                            Some((tj, td)) => d < td || (d == td && j < tj),
                        };
                        if hon {
                            tot = Some((j, d));
                        }
                    }
                }
            }
        }
        tot
    }
}

/// Gương qua mặt phẳng x = 0.
fn guong(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Với mỗi đỉnh: chỉ số đỉnh gần ảnh gương của nó nhất nếu cách < `nguong` (mét), không thì None.
/// Đỉnh nằm trên mặt phẳng giữa tự ghép với chính nó. `nguong` ≤ 0 hoặc không hữu hạn → toàn None.
pub fn cap_guong(dinh: &[Vec3], nguong: f32) -> Vec<Option<u32>> {
    if !(nguong.is_finite() && nguong > 0.0) {
        return vec![None; dinh.len()];
    }
    let l = LuoiBam::dung(dinh, nguong);
    dinh.iter().map(|p| l.gan_nhat(dinh, guong(*p)).map(|(j, _)| j)).collect()
}

/// Lệch cặp trên chính lưới `dinh` (mm): |gương(p_i) − p_j| với j = cặp của i; đỉnh không cặp → None.
pub fn lech_cap(dinh: &[Vec3], cap: &[Option<u32>]) -> Vec<Option<f32>> {
    cap.iter()
        .enumerate()
        .map(|(i, c)| c.map(|j| guong(dinh[i]).distance(dinh[j as usize]) * 1000.0))
        .collect()
}

/// (p95, max) của danh sách (sắp xếp tại chỗ); rỗng → (0, 0). p95 = phần tử thứ round(0,95·(n−1)).
pub fn p95_max(l: &mut [f32]) -> (f32, f32) {
    if l.is_empty() {
        return (0.0, 0.0);
    }
    l.sort_by(f32::total_cmp);
    let p95 = l[((l.len() - 1) as f32 * 0.95).round() as usize];
    (p95, l[l.len() - 1])
}

/// Lệch đối xứng của biến dạng `bien` so với `nen` (mm): với cặp (i, j), so delta_i với gương của delta_j.
/// Trả (p95, max). Không có cặp nào → (0, 0).
pub fn do_lech(nen: &[Vec3], bien: &[Vec3], cap: &[Option<u32>]) -> (f32, f32) {
    let mut l: Vec<f32> = cap
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let j = (*c)? as usize;
            let (di, dj) = (bien[i] - nen[i], bien[j] - nen[j]);
            Some(di.distance(guong(dj)) * 1000.0)
        })
        .collect();
    p95_max(&mut l)
}

/// Thống kê cặp gương trên một tập đỉnh được chọn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThongKeCap {
    /// Số đỉnh được chọn.
    pub so_dinh: usize,
    /// Số đỉnh có cặp (lệch < ngưỡng đã dùng khi dựng `cap`).
    pub co_cap: usize,
    /// co_cap / so_dinh (0 khi rỗng).
    pub ty_le: f64,
    /// p95 và max lệch cặp (mm) trên các đỉnh có cặp.
    pub p95_mm: f32,
    pub max_mm: f32,
}

/// Thống kê cặp của các đỉnh `chon` trên lưới `dinh`.
pub fn thong_ke_cap(dinh: &[Vec3], cap: &[Option<u32>], chon: &[u32]) -> ThongKeCap {
    let mut l: Vec<f32> = chon
        .iter()
        .filter_map(|&i| cap[i as usize].map(|j| guong(dinh[i as usize]).distance(dinh[j as usize]) * 1000.0))
        .collect();
    let co_cap = l.len();
    let (p95_mm, max_mm) = p95_max(&mut l);
    let ty_le = if chon.is_empty() { 0.0 } else { co_cap as f64 / chon.len() as f64 };
    ThongKeCap { so_dinh: chon.len(), co_cap, ty_le, p95_mm, max_mm }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;

    /// Vét cạn để đối chiếu lưới băm.
    fn vet_can(dinh: &[Vec3], nguong: f32) -> Vec<Option<u32>> {
        dinh.iter()
            .map(|p| {
                let g = guong(*p);
                let (i, d) = dinh.iter().enumerate().map(|(i, q)| (i, q.distance(g))).fold(
                    (usize::MAX, f32::INFINITY),
                    |a, b| if b.1 < a.1 { b } else { a },
                );
                (d < nguong).then_some(i as u32)
            })
            .collect()
    }

    #[test]
    fn dau_gia_doi_xung_tuyet_doi() {
        let g = dau_gia();
        let cap = cap_guong(&g.nv.dinh, 5e-4);
        assert!(cap.iter().all(|c| c.is_some()), "100 % đỉnh đầu giả phải có cặp");
        let mut bien = g.nv.dinh.clone();
        for h in &g.l3[..2] {
            for (&c, d) in h.chi_so.iter().zip(&h.delta) {
                bien[c as usize] += *d;
            }
        }
        let (p95, max) = do_lech(&g.nv.dinh, &bien, &cap);
        assert!(p95 < 1e-3 && max < 1e-3, "{p95} {max}");
        let tat_ca: Vec<u32> = (0..g.nv.dinh.len() as u32).collect();
        let tk = thong_ke_cap(&g.nv.dinh, &cap, &tat_ca);
        assert_eq!(tk.ty_le, 1.0);
        assert!(tk.max_mm < 1e-3, "{tk:?}");
    }

    #[test]
    fn bam_trung_vet_can() {
        let g = dau_gia();
        // Làm lệch vài đỉnh để có cả đỉnh không cặp.
        let mut d = g.nv.dinh.clone();
        for (k, p) in d.iter_mut().enumerate().step_by(37) {
            p.x += 1e-3 * (k % 3) as f32;
        }
        for ng in [5e-4, 2e-3] {
            assert_eq!(cap_guong(&d, ng), vet_can(&d, ng), "ngưỡng {ng}");
        }
    }

    #[test]
    fn phat_hien_lech_va_bien() {
        let d = vec![Vec3::new(0.01, 0.0, 0.0), Vec3::new(-0.01, 0.0, 0.0), Vec3::new(0.0, 0.1, 0.0)];
        let cap = cap_guong(&d, 5e-4);
        assert_eq!(cap, vec![Some(1), Some(0), Some(2)]);
        let mut b = d.clone();
        b[0].y += 0.002; // chỉ bên trái dời 2 mm
        let (p95, max) = do_lech(&d, &b, &cap);
        assert!((max - 2.0).abs() < 1e-3 && (p95 - 2.0).abs() < 1e-3, "{p95} {max}");
        assert!(cap_guong(&d, 0.0).iter().all(Option::is_none));
        assert_eq!(p95_max(&mut []), (0.0, 0.0));
    }
}
