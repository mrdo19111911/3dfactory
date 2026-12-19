//! Hình sửa phối hợp combo 20 trên mặt 9 nguồn — DỜI từ test (2026-12-15, `tests/tron_mat` `khuat` + `sinh_phoi`;
//! `MatDo` chép từ `xuong-mat-vung/tests/do_mat`), không đổi thuật toán: cách của `phoi_that` (combo có mouthClose
//! giữ các cặp chính combo đã khép), mặt nạ "lót khuất" = tam giác da lún sẵn trong nhãn cầu.

use crate::phoi_do::BoDoPhoi;
use crate::phoi_kieu::{ThamSoPhoiHop, VaoPhoiHop};
use crate::{cap_tu_dang, sinh_phoi_hop, sinh_phoi_hop_giu, MatGhep};
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::combo_20_chi_tiet;
use xuong_mat::kieu::{HinhSua, LoiMat, NutArkit};
use xuong_mat_hinh::{khung_dinh::khung_dinh, kieu::Ke};

type Tg = [Vec3; 3];

/// Điểm gần nhất trên tam giác (Ericson, "Real-Time Collision Detection" 5.1.5).
fn gan_nhat(p: Vec3, [a, b, c]: Tg) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let s = 1.0 / (va + vb + vc);
    a + ab * (vb * s) + ac * (vc * s)
}

/// Tham số tia p + t·d cắt tam giác (t > 0).
fn tia(p: Vec3, d: Vec3, [a, b, c]: Tg) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = p - a;
    let (u, q) = (s.dot(h) / det, s.cross(e1));
    let (v, t) = (d.dot(q) / det, e2.dot(q) / det);
    ((0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

/// Mặt kín nhãn cầu đã đặt dáng.
struct MatDo {
    tg: Vec<Tg>,
    c: Vec3,
}

impl MatDo {
    fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> MatDo {
        let tg: Vec<Tg> = tam.iter().map(|t| t.map(|i| dinh[i as usize])).collect();
        let c = tg.iter().map(|t| t[0] + t[1] + t[2]).sum::<Vec3>() / (3 * tg.len()) as f32;
        MatDo { tg, c }
    }

    /// Khoảng cách có dấu (m), dương = ngoài: |p − gần nhất|, âm khi p gần tâm hơn điểm trúng xa nhất trên tia
    /// tâm → p.
    fn kc(&self, p: Vec3) -> f32 {
        let d = self.tg.iter().map(|t| gan_nhat(p, *t).distance_squared(p)).fold(f32::MAX, f32::min).sqrt();
        let h = (p - self.c).normalize_or_zero();
        let xa = self.tg.iter().filter_map(|t| tia(self.c, h, *t)).fold(0.0f32, f32::max);
        if p.distance(self.c) < xa { -d } else { d }
    }
}

/// Mặt nạ "lót khuất" + cặp cắt như `phoi_that::chuan_bi` (đỉnh da lún sẵn trong nhãn cầu, trong 1,6 × bán kính).
fn khuat(nen: &[Vec3], cau_mat: &[Vec<[u32; 3]>; 2], tam: &[[u32; 3]], la_da: &[bool]) -> Vec<bool> {
    let cau = |t: &[[u32; 3]]| {
        let mut v: Vec<u32> = t.iter().flatten().copied().collect();
        v.sort_unstable();
        v.dedup();
        let c = v.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / v.len() as f32;
        (c, v.iter().map(|&i| nen[i as usize].distance(c)).fold(0.0, f32::max))
    };
    let md = [MatDo::moi(nen, &cau_mat[0]), MatDo::moi(nen, &cau_mat[1])];
    let cc = [cau(&cau_mat[0]), cau(&cau_mat[1])];
    let lun: Vec<bool> = (0..nen.len()).map(|i| la_da[i] && (0..2).any(|b| nen[i].distance(cc[b].0) < 1.6 * cc[b].1 && md[b].kc(nen[i]) < 0.0)).collect();
    tam.iter().map(|t| t.iter().all(|&i| lun[i as usize])).collect()
}

/// Hình sửa phối hợp combo 20 trên mặt `m` (cách của `phoi_that`). `tam_da` = tam giác da (đứng đầu `nv.tam` của
/// lưới vùng), `cau_mat` = tam giác cầu mắt [L, R].
pub fn sinh_phoi(m: &MatGhep, tam_da: &[[u32; 3]], cau_mat: &[Vec<[u32; 3]>; 2]) -> Result<Vec<HinhSua>, LoiMat> {
    if cau_mat.iter().any(|c| c.is_empty()) {
        return Err(LoiMat::ThieuDuLieu("tam giác cầu mắt L/R".into()));
    }
    let (nen, n) = (m.nen, m.nen.len());
    let mut la_da = vec![false; n];
    tam_da.iter().flatten().for_each(|&i| la_da[i as usize] = true);
    let kh = khuat(nen, cau_mat, tam_da, &la_da);
    let bd = BoDoPhoi::moi(&VaoPhoiHop { nen, tam: tam_da, bo_tam: &kh, dong: &la_da });
    let ke = Ke::tu_tam(tam_da, n);
    let ts = ThamSoPhoiHop::default();
    let mut ra = Vec::new();
    for c in combo_20_chi_tiet() {
        let h = if c.nut.iter().any(|x| x.0 == NutArkit::MouthClose) {
            let mo: Vec<(NutArkit, f32)> = c.nut.iter().copied().filter(|x| x.0 != NutArkit::MouthClose).collect();
            let (a, b) = (m.dang(&mo, &[]), m.dang(&c.nut, &[]));
            let cap = cap_tu_dang(&a, &b, &la_da, &khung_dinh(&a, tam_da, &ke))?;
            sinh_phoi_hop_giu(m, &bd, &la_da, &c.nut, &cap, &ts)
        } else {
            sinh_phoi_hop(m, &bd, &la_da, &c.nut, &[], &ts)
        };
        ra.extend(h);
    }
    Ok(ra)
}
