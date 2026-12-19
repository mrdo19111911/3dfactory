//! Phép đo ĐỘC LẬP cho test mí / nhãn cầu (không gọi mã dựng vùng): khoảng cách có dấu tới mặt nhãn cầu
//! thật (lưới cầu mắt sau khi quay), khe mắt theo cột hẹp nhìn thẳng (−z), góc quay cứng tốt nhất (Horn).
#![allow(dead_code, unused_imports)] // module đo dùng chung qua #[path]/mod: mỗi test chỉ dùng một phần

use glam::{DMat4, DVec3, DVec4};
use xuong_kieu::kieu::Vec3;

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
pub struct MatDo {
    tg: Vec<Tg>,
    c: Vec3,
}

impl MatDo {
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> MatDo {
        let tg: Vec<Tg> = tam.iter().map(|t| t.map(|i| dinh[i as usize])).collect();
        let c = tg.iter().map(|t| t[0] + t[1] + t[2]).sum::<Vec3>() / (3 * tg.len()) as f32;
        MatDo { tg, c }
    }

    /// Khoảng cách có dấu (m), dương = ngoài: |p − gần nhất|, âm khi p gần tâm hơn điểm trúng xa nhất trên tia
    /// tâm → p.
    pub fn kc(&self, p: Vec3) -> f32 {
        let d = self.tg.iter().map(|t| gan_nhat(p, *t).distance_squared(p)).fold(f32::MAX, f32::min).sqrt();
        let h = (p - self.c).normalize_or_zero();
        let xa = self.tg.iter().filter_map(|t| tia(self.c, h, *t)).fold(0.0f32, f32::max);
        if p.distance(self.c) < xa { -d } else { d }
    }
}

/// Nhìn thẳng (−z) tại (x, y): độ sâu z của mặt gần người nhìn nhất trong `tg` (tam giác lọc trước).
fn z_dau(tg: &[&Tg], x: f32, y: f32) -> f32 {
    let mut z = f32::MIN;
    for [a, b, c] in tg.iter().map(|t| **t) {
        let det = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if det.abs() < 1e-14 {
            continue;
        }
        let u = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / det;
        let v = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / det;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            z = z.max(a.z + u * (b.z - a.z) + v * (c.z - a.z));
        }
    }
    z
}

/// Khe mắt ở cột [x, x + rong]: trên 3 đường x trong cột, độ dài y (m) mà nhìn thẳng thấy nhãn cầu trước da
/// (bước `buoc` trong [y0, y1]); trả giá trị lớn nhất theo đường.
pub fn khe_cot(da: &[Tg], mat: &[Tg], x: f32, rong: f32, (y0, y1): (f32, f32), buoc: f32) -> f32 {
    let mut lon = 0.0f32;
    for k in 0..3 {
        let xx = x + rong * (k as f32 + 0.5) / 3.0;
        let qua = |t: &&Tg| t.iter().map(|p| p.x).fold(f32::MAX, f32::min) <= xx && t.iter().map(|p| p.x).fold(f32::MIN, f32::max) >= xx;
        let (d, m): (Vec<&Tg>, Vec<&Tg>) = (da.iter().filter(qua).collect(), mat.iter().filter(qua).collect());
        let so = ((y1 - y0) / buoc) as usize;
        let thay = (0..so).filter(|&j| {
            let y = y0 + buoc * (j as f32 + 0.5);
            let zm = z_dau(&m, xx, y);
            zm > f32::MIN && zm > z_dau(&d, xx, y)
        }).count();
        lon = lon.max(thay as f32 * buoc);
    }
    lon
}

/// Góc (độ) của phép quay cứng tốt nhất đưa `a` sang `b` (Horn, quaternion đơn vị: véc-tơ riêng lớn nhất).
pub fn goc_quay(a: &[Vec3], b: &[Vec3]) -> f64 {
    let n = a.len() as f64;
    let (ca, cb) = (a.iter().map(|v| v.as_dvec3()).sum::<DVec3>() / n, b.iter().map(|v| v.as_dvec3()).sum::<DVec3>() / n);
    let mut s = [[0.0f64; 3]; 3];
    for (p, q) in a.iter().zip(b) {
        let (p, q) = (p.as_dvec3() - ca, q.as_dvec3() - cb);
        for (i, pi) in p.to_array().iter().enumerate() {
            for (j, qj) in q.to_array().iter().enumerate() {
                s[i][j] += pi * qj;
            }
        }
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    let m = DMat4::from_cols(
        DVec4::new(xx + yy + zz, yz - zy, zx - xz, xy - yx),
        DVec4::new(yz - zy, xx - yy - zz, xy + yx, zx + xz),
        DVec4::new(zx - xz, xy + yx, yy - xx - zz, yz + zy),
        DVec4::new(xy - yx, zx + xz, yz + zy, zz - xx - yy),
    );
    let dich = DMat4::from_diagonal(DVec4::splat(m.to_cols_array().iter().map(|v| v.abs()).sum::<f64>()));
    let mut v = DVec4::new(1.0, 0.0, 0.0, 0.0);
    for _ in 0..5000 {
        v = ((m + dich) * v).normalize();
    }
    2.0 * v.x.abs().min(1.0).acos().to_degrees()
}
