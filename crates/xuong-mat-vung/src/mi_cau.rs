//! Khoảng cách có dấu tới MẶT NHÃN CẦU THẬT (lưới tam giác, khung nghỉ) cho vùng mí (MAT-5.2). Bảng bán kính
//! `MatCau::ban_kinh` lấy max theo phương vị (bảo thủ) nên đỉnh da sát nhãn cầu (khoảng nghỉ 0–0,1 mm) có khoảng
//! mô hình ÂM và bị bỏ khỏi phép đẩy (`mi_day`) — chúng lún tới 0,3 mm khi mắt quay. Ở đây đo đúng lưới.
//! Tra nhanh: tam giác xếp vào ô hướng (vĩ × kinh quanh tâm mắt), mỗi tam giác vào mọi ô trong góc `VUNG` quanh
//! nó; điểm truy vấn chỉ xét tam giác trong ô hướng của nó. Gần mặt (≤ `VUNG` × r) thì đúng; xa hơn có thể ước
//! lớn — phép đẩy chỉ cần khoảng nhỏ (khe ≈ 0,3 mm).
//! Dấu: âm khi điểm gần tâm hơn điểm trúng xa nhất trên tia tâm → điểm (như `mi_khuat`).

use crate::kieu::Vec3;
use crate::nhan_cau_hinh::MatCau;
use std::f32::consts::PI;

/// Số ô vĩ (0..π) và kinh (−π..π).
const SO_VI: usize = 48;
const SO_KINH: usize = 96;
/// Góc nới (rad) quanh mỗi tam giác khi xếp ô.
const VUNG: f32 = 0.2;

/// Mặt nhãn cầu một bên, tra nhanh.
pub struct CauDo {
    c: Vec3,
    tg: Vec<[Vec3; 3]>,
    o: Vec<Vec<u32>>,
}

fn huong(u: Vec3) -> (f32, f32) {
    (u.y.clamp(-1.0, 1.0).acos(), u.x.atan2(u.z))
}

fn o_cua(vi: f32, kinh: f32) -> (usize, usize) {
    let a = ((vi / PI) * SO_VI as f32).floor().clamp(0.0, (SO_VI - 1) as f32) as usize;
    let b = (((kinh + PI) / (2.0 * PI)) * SO_KINH as f32).floor().rem_euclid(SO_KINH as f32) as usize;
    (a, b.min(SO_KINH - 1))
}

/// Điểm gần nhất trên tam giác (Ericson 5.1.5).
fn gan_nhat(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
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

/// Tham số tia gốc `o` hướng `d` cắt tam giác (t > 0).
fn tia(o: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = o - a;
    let (u, q) = (s.dot(h) / det, s.cross(e1));
    let (v, t) = (d.dot(q) / det, e2.dot(q) / det);
    ((0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

impl CauDo {
    /// Dựng từ lưới mắt `m` trên đỉnh nghỉ `dinh`.
    pub fn moi(m: &MatCau, dinh: &[Vec3]) -> CauDo {
        let c = m.tam;
        let tg: Vec<[Vec3; 3]> = m.tam_giac.iter().map(|t| t.map(|i| dinh[i as usize])).collect();
        // Tâm ô (đơn vị) và nửa đường chéo ô (rad).
        let tam_o: Vec<(Vec3, f32)> = (0..SO_VI * SO_KINH)
            .map(|k| {
                let (vi, kinh) = ((k / SO_KINH) as f32 + 0.5, (k % SO_KINH) as f32 + 0.5);
                let (vi, kinh) = (vi * PI / SO_VI as f32, kinh * 2.0 * PI / SO_KINH as f32 - PI);
                (Vec3::new(vi.sin() * kinh.sin(), vi.cos(), vi.sin() * kinh.cos()), 0.5 * (PI / SO_VI as f32).hypot(vi.sin() * 2.0 * PI / SO_KINH as f32))
            })
            .collect();
        let mut o = vec![Vec::new(); SO_VI * SO_KINH];
        for (k, t) in tg.iter().enumerate() {
            let g = ((t[0] + t[1] + t[2]) / 3.0 - c).normalize_or_zero();
            let ban = t.iter().map(|p| (*p - c).normalize_or_zero().angle_between(g)).fold(0.0f32, f32::max) + VUNG;
            let (a, _) = o_cua(huong(g).0, 0.0);
            let so_vi = (ban / (PI / SO_VI as f32)).ceil() as usize + 1;
            for i in a.saturating_sub(so_vi)..(a + so_vi + 1).min(SO_VI) {
                for j in 0..SO_KINH {
                    let (u, nua) = tam_o[i * SO_KINH + j];
                    if u.dot(g) >= (ban + nua).min(PI).cos() {
                        o[i * SO_KINH + j].push(k as u32);
                    }
                }
            }
        }
        CauDo { c, tg, o }
    }

    /// Tâm nhãn cầu (tâm quay).
    pub fn tam(&self) -> Vec3 {
        self.c
    }

    /// Khoảng cách có dấu (m) từ điểm `p` (khung nghỉ) tới mặt; dương = ngoài.
    pub fn kc(&self, p: Vec3) -> f32 {
        let v = p - self.c;
        let r = v.length();
        if r < 1e-9 {
            return -f32::MAX;
        }
        let u = v / r;
        let (vi, kinh) = huong(u);
        let (a, b) = o_cua(vi, kinh);
        let ung = &self.o[a * SO_KINH + b];
        let d = ung.iter().map(|&k| gan_nhat(p, self.tg[k as usize]).distance_squared(p)).fold(f32::MAX, f32::min).sqrt();
        let xa = ung.iter().filter_map(|&k| tia(self.c, u, self.tg[k as usize])).fold(0.0f32, f32::max);
        if r < xa { -d } else { d }
    }

    /// Như `kc` cho điểm tương đối tâm `v` của nhãn cầu đã quay `q` (đưa về khung nghỉ).
    pub fn kc_quay(&self, v: Vec3, q: glam::Quat) -> f32 {
        self.kc(self.c + q.inverse() * v)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn cau_don_vi_dung_khoang() {
        // Cầu lưới thô bán kính 12 mm: khoảng tới mặt ≈ r − 12 mm (sai số dây cung nhỏ), dấu đúng.
        let (n, r0) = (24usize, 0.012f32);
        let mut dinh = Vec::new();
        for i in 0..=n {
            for j in 0..2 * n {
                let (a, b) = (PI * i as f32 / n as f32, PI * j as f32 / n as f32);
                dinh.push(Vec3::new(a.sin() * b.sin(), a.cos(), a.sin() * b.cos()) * r0);
            }
        }
        let mut tam = Vec::new();
        for i in 0..n {
            for j in 0..2 * n {
                let (k, l) = ((i * 2 * n + j) as u32, (i * 2 * n + (j + 1) % (2 * n)) as u32);
                tam.push([k, k + 2 * n as u32, l]);
                tam.push([l, k + 2 * n as u32, l + 2 * n as u32]);
            }
        }
        let k0 = xuong_kieu::kieu::KhopDinh::co_dinh(Vec3::ZERO);
        let m = MatCau { dau: k0.clone(), duoi: k0, tam: Vec3::ZERO, truc: Vec3::Z, dinh: vec![], tam_giac: tam, ban_kinh: vec![r0; 91] };
        let cd = CauDo::moi(&m, &dinh);
        for u in [Vec3::Z, Vec3::new(0.3, 0.5, 0.8).normalize(), -Vec3::X, Vec3::new(-0.2, -0.9, 0.1).normalize()] {
            for d in [-5e-4f32, 2e-4, 1e-3] {
                let k = cd.kc(u * (r0 + d));
                assert!((k - d).abs() < 1e-4, "{u} {d}: {k}");
            }
        }
    }
}
