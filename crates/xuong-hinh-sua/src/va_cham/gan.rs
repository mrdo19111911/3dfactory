//! Điểm gần nhất trên mảng KHÁC: duyệt BVH của vùng làm việc (sâu trước, cắt tỉa theo khoảng cách hộp), chỉ xét
//! tam giác "khác mảng" với đỉnh (lúc nghỉ cách xa, ở tư thế đã lại gần — `GAN_LAI`), trong bán kính `r_max`.

use super::tim::VungLam;
use crate::kieu::Vec3;
use xuong_do_da::bvh::Hop;

/// Tam giác chỉ là "mảng kia" của đỉnh nếu ở tư thế đã lại gần hẳn so với lúc nghỉ: |p − q| < GAN_LAI·(khoảng cách
/// nghỉ nhỏ nhất tới đỉnh của tam giác). Loại chính mặt cùng khối (vd mặt kia của đùi: cách nhau gần như lúc nghỉ,
/// mà vì khối lồi nên đỉnh luôn nằm "sau" mặt phẳng của nó ⇒ bị coi nhầm là lọt).
const GAN_LAI: f32 = 0.5;

/// Điểm gần nhất: tam giác (chỉ số toàn lưới), điểm q, toạ độ trọng tâm của q.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Gan {
    pub t: u32,
    pub q: Vec3,
    pub w: [f32; 3],
}

/// Điểm gần p nhất trên tam giác abc + toạ độ trọng tâm (Ericson, "Real-Time Collision Detection" §5.1.5).
pub(super) fn diem_gan_tam(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, [1.0 - v, v, 0.0]);
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, [0.0, 1.0 - w, w]);
    }
    let s = va + vb + vc;
    if s.is_nan() || s.abs() <= 1e-30 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let (v, w) = (vb / s, vc / s);
    (a + ab * v + ac * w, [1.0 - v - w, v, w])
}

fn hop_d2(h: &Hop, p: Vec3) -> f32 {
    (h.min - p).max(p - h.max).max(Vec3::ZERO).length_squared()
}

/// Bối cảnh truy điểm gần của một vòng: vùng làm việc, lưới hiện tại, lưới nghỉ, tam giác, (xa lúc nghỉ)², bán kính tìm.
pub(super) struct Truy<'a> {
    pub vl: &'a VungLam,
    pub x: &'a [Vec3],
    pub nghi: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    pub xa2: f32,
    pub r_max: f32,
}

impl Truy<'_> {
    /// Điểm gần đỉnh `v` nhất trên các tam giác khác mảng, trong bán kính `r_max` (None nếu không có).
    /// Tất định: duyệt cố định, chỉ nhận khi khoảng cách NHỎ HƠN hẳn. `ngan` = bộ đệm.
    pub fn gan_nhat(&self, v: usize, ngan: &mut Vec<u32>) -> Option<Gan> {
        let (bvh, x, tam) = (&self.vl.bvh, self.x, self.tam);
        if bvh.nut.is_empty() {
            return None;
        }
        let p = x[v];
        let (mut tot, mut kq) = (self.r_max * self.r_max, None);
        ngan.clear();
        ngan.push(0);
        while let Some(k) = ngan.pop() {
            let n = &bvh.nut[k as usize];
            if hop_d2(&n.hop, p) >= tot {
                continue;
            }
            if n.so == 0 {
                ngan.push(n.phai);
                ngan.push(n.trai);
                continue;
            }
            for &i in &bvh.thu_tu[n.dau as usize..(n.dau + n.so) as usize] {
                let tg = self.vl.chon[i as usize];
                let t = tam[tg as usize];
                let r2 = t.iter().map(|&u| self.nghi[u as usize].distance_squared(self.nghi[v])).fold(f32::INFINITY, f32::min);
                if t.contains(&(v as u32)) || r2 <= self.xa2 {
                    continue;
                }
                let (q, w) = diem_gan_tam(p, x[t[0] as usize], x[t[1] as usize], x[t[2] as usize]);
                let d = p.distance_squared(q);
                if d < tot && d < GAN_LAI * GAN_LAI * r2 {
                    tot = d;
                    kq = Some(Gan { t: tg, q, w });
                }
            }
        }
        kq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diem_gan_tam_dung_cac_mien() {
        let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Y);
        assert!((diem_gan_tam(Vec3::new(0.2, 0.2, 1.0), a, b, c).0 - Vec3::new(0.2, 0.2, 0.0)).length() < 1e-6);
        assert_eq!(diem_gan_tam(Vec3::new(-1.0, -1.0, 0.0), a, b, c).0, a);
        assert!((diem_gan_tam(Vec3::new(0.5, -1.0, 0.0), a, b, c).0 - Vec3::new(0.5, 0.0, 0.0)).length() < 1e-6);
        let (q, w) = diem_gan_tam(Vec3::new(1.0, 1.0, 0.0), a, b, c);
        assert!((q - Vec3::new(0.5, 0.5, 0.0)).length() < 1e-6 && (w[1] - 0.5).abs() < 1e-6);
    }
}
