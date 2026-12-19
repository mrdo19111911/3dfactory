//! Pha phát hiện của giải va chạm: tập tam giác ứng viên + BVH, cặp xuyên "khác mảng" (lúc nghỉ cách xa), cạnh cắt
//! và đỉnh lọt (hạt giống cho bước loang), dấu "phía đúng" σ của một mảng so với mảng kia.

use crate::kieu::Vec3;
use xuong_do_da::bvh::{Bvh, Hop};
use xuong_do_da::xuyen::{doan_cat_tam_f64, hai_tam_cat};

/// Vùng làm việc của một vòng: tam giác ứng viên (chỉ số toàn lưới) + BVH của chúng ở tư thế hiện tại
/// (phần tử i của BVH ↔ `chon[i]`).
pub(super) struct VungLam {
    pub chon: Vec<u32>,
    pub bvh: Bvh,
}

impl VungLam {
    pub fn dung(x: &[Vec3], tam: &[[u32; 3]], chon: Vec<u32>) -> VungLam {
        let hop = chon.iter().map(|&k| tam[k as usize].map(|i| x[i as usize])).map(|p| Hop::cua_tam(p[0], p[1], p[2])).collect();
        VungLam { bvh: Bvh::dung_tu_hop(hop), chon }
    }

    /// Mặt nạ đỉnh thuộc ít nhất một tam giác ứng viên.
    pub fn dinh(&self, tam: &[[u32; 3]], n: usize) -> Vec<bool> {
        let mut m = vec![false; n];
        self.chon.iter().flat_map(|&k| tam[k as usize]).for_each(|v| m[v as usize] = true);
        m
    }
}

/// Tam giác ứng viên: có ≥ 1 đỉnh trong hộp bao (nới `le` mỗi phía) của các đỉnh động (m > 0).
pub(super) fn chon_tam(x: &[Vec3], tam: &[[u32; 3]], m: &[f32], le: f32) -> Vec<u32> {
    let mut hop = Hop::RONG;
    for v in (0..m.len()).filter(|&v| m[v] > 0.0) {
        hop = hop.gop(&Hop { min: x[v], max: x[v] });
    }
    if hop.min.x > hop.max.x {
        return Vec::new();
    }
    let (lo, hi) = (hop.min - Vec3::splat(le), hop.max + Vec3::splat(le));
    let trong = |p: Vec3| p.cmpge(lo).all() && p.cmple(hi).all();
    (0..tam.len() as u32).filter(|&k| tam[k as usize].iter().any(|&v| trong(x[v as usize]))).collect()
}

/// Đỉnh `v` và tam giác `t` "khác mảng": lúc nghỉ mọi đỉnh của t cách v hơn √xa2.
pub(super) fn xa_dinh(nghi: &[Vec3], v: usize, t: &[u32; 3], xa2: f32) -> bool {
    t.iter().all(|&u| nghi[u as usize].distance_squared(nghi[v]) > xa2)
}

/// (đỉnh đầu, pháp tuyến đơn vị) của tam giác `t` trên lưới `x`.
pub(super) fn mat(x: &[Vec3], t: &[u32; 3]) -> (Vec3, Vec3) {
    let p = t.map(|i| x[i as usize]);
    (p[0], (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero())
}

/// Các cặp tam giác ứng viên (chỉ số toàn lưới, sắp từ điển theo BVH) cắt nhau, không chung đỉnh, có ≥ 1 đỉnh động,
/// và "khác mảng" (lúc nghỉ mọi cặp đỉnh của hai tam giác cách nhau hơn √xa2 — loại nếp gấp tự gần).
pub(super) fn cap_xuyen(vl: &VungLam, x: &[Vec3], nghi: &[Vec3], tam: &[[u32; 3]], m: &[f32], xa2: f32) -> Vec<(u32, u32)> {
    let g = |k: u32| tam[vl.chon[k as usize] as usize];
    let d = |t: [u32; 3]| t.map(|i| x[i as usize].as_dvec3());
    let dong = |t: &[u32; 3]| t.iter().any(|&v| m[v as usize] > 0.0);
    vl.bvh
        .cap_chong_loc(|i, j| {
            let (a, b) = (g(i), g(j));
            !a.iter().any(|v| b.contains(v))
                && (dong(&a) || dong(&b))
                && a.iter().all(|&v| xa_dinh(nghi, v as usize, &b, xa2))
                && hai_tam_cat(d(a), d(b))
        })
        .into_iter()
        .map(|(i, j)| (vl.chon[i as usize], vl.chon[j as usize]))
        .collect()
}

/// σ của mảng chứa `tp` so với mặt `tq`: +1 = phía đúng của tp là phía TRƯỚC tq. Hai mặt quay vào nhau
/// (n_p·n_q < 0 — như hai khối kín đang chạm) → +1; cùng hướng (tấm mở, hai lớp) → phía của tp so với tq LÚC NGHỈ.
pub(super) fn dau(x: &[Vec3], nghi: &[Vec3], tp: &[u32; 3], tq: &[u32; 3]) -> f32 {
    let (np, nq) = (mat(x, tp).1, mat(x, tq).1);
    if np.dot(nq) < 0.0 {
        return 1.0;
    }
    let (q0, n0) = mat(nghi, tq);
    let c = tp.iter().map(|&i| nghi[i as usize]).sum::<Vec3>() / 3.0;
    if n0.dot(c - q0) < 0.0 { -1.0 } else { 1.0 }
}

/// `kin` = lưới là khối kín hướng ra ngoài (`la_khoi_kin`): khi đó phía đúng luôn là phía TRƯỚC (σ = +1).
/// Hạt giống: với mỗi cạnh của tam giác này xuyên tam giác kia (hai chiều), ghi cạnh cắt (min, max) và đầu mút nằm
/// SAI phía (σ·n·(p − q0) nhỏ hơn) kèm σ và tam giác bị xuyên. Trả (hạt sắp theo đỉnh, mỗi đỉnh một lần; cạnh cắt sắp, không trùng).
pub(super) fn hat_giong(cap: &[(u32, u32)], x: &[Vec3], nghi: &[Vec3], tam: &[[u32; 3]], kin: bool) -> (Vec<(u32, f32, u32)>, Vec<(u32, u32)>) {
    let (mut hat, mut cat) = (Vec::new(), Vec::new());
    for &(a, b) in cap {
        for (p, q) in [(a, b), (b, a)] {
            let (tp, tq) = (tam[p as usize], tam[q as usize]);
            let s = if kin { 1.0 } else { dau(x, nghi, &tp, &tq) };
            let (q0, n) = mat(x, &tq);
            let t64 = tq.map(|i| x[i as usize].as_dvec3());
            for k in 0..3 {
                let (u, v) = (tp[k], tp[(k + 1) % 3]);
                if doan_cat_tam_f64(x[u as usize].as_dvec3(), x[v as usize].as_dvec3(), t64) {
                    cat.push((u.min(v), u.max(v)));
                    let phia = |w: u32| s * n.dot(x[w as usize] - q0);
                    hat.push((if phia(u) < phia(v) { u } else { v }, s, q));
                }
            }
        }
    }
    hat.sort_by_key(|h| h.0);
    hat.dedup_by_key(|h| h.0);
    cat.sort_unstable();
    cat.dedup();
    (hat, cat)
}

/// Lưới là khối kín pháp tuyến hướng ra ngoài: thể tích kín (`the_tich_kin`) lúc nghỉ > 1 % thể tích hộp bao. Khi đó
/// luật "phía lúc nghỉ" (cho tấm mở) KHÔNG dùng: với khối kín, đỉnh của khối này luôn nằm trước nhiều mặt của khối kia
/// nên luật đó làm loang tràn.
pub(super) fn la_khoi_kin(nghi: &[Vec3], tam: &[[u32; 3]]) -> bool {
    let (lo, hi) = nghi.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
    let hop = (hi - lo).max(Vec3::ZERO);
    xuong_do_da::the_tich::the_tich_kin(nghi, tam) > 0.01 * (hop.x * hop.y * hop.z) as f64
}
