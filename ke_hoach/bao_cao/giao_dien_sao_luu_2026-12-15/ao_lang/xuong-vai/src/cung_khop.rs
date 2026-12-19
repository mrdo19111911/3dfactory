//! Khớp cứng BỀN cho `cung_theo`: Horn 1987 có trọng số (véc-tơ riêng lớn nhất của ma trận 4×4 đối xứng, Jacobi
//! quay vòng f64) + IRLS trọng số Cauchy vài vòng cố định. Neo nằm trên da đang gập (cổ chân, háng, gối) lệch xa
//! phép cứng của phần đông neo → trọng số nhỏ dần → phép cứng theo vùng da cứng nhất quanh khối, thay vì "trung
//! bình" hai đoạn xương (trung bình đặt mảnh vào trong thân rồi phải đẩy xa). Tất định: thứ tự chỉ số, số vòng cố
//! định, trung vị sắp bằng `total_cmp`.

use crate::kieu::Vec3;
use xuong_kieu::kieu::DVec3;

/// Số vòng IRLS và số lượt quét Jacobi.
const VONG_IRLS: usize = 8;
const LUOT_JACOBI: usize = 12;
/// Thang Cauchy = max(HE_THANG × trung vị phần dư, THANG_MIN) (m).
const HE_THANG: f64 = 1.5;
const THANG_MIN: f64 = 1e-3;

/// Phép cứng: quaternion đơn vị [w, x, y, z], tâm nguồn, tâm đích.
#[derive(Clone, Copy, Debug)]
pub struct PhepCung {
    pub q: [f64; 4],
    pub tam_p: DVec3,
    pub tam_q: DVec3,
}

impl PhepCung {
    /// Áp lên điểm x.
    pub fn ap(&self, x: Vec3) -> Vec3 {
        let [w, a, b, c] = self.q;
        let l = (w * w + a * a + b * b + c * c).sqrt();
        let (w, u) = (w / l, DVec3::new(a, b, c) / l);
        let v = x.as_dvec3() - self.tam_p;
        let t = 2.0 * u.cross(v);
        (v + w * t + u.cross(t) + self.tam_q).as_vec3()
    }
}

/// Véc-tơ riêng ứng trị riêng lớn nhất của ma trận đối xứng 4×4.
fn rieng_lon_nhat(mut a: [[f64; 4]; 4]) -> [f64; 4] {
    let mut v = [[0f64; 4]; 4];
    (0..4).for_each(|i| v[i][i] = 1.0);
    for _ in 0..LUOT_JACOBI {
        for p in 0..3 {
            for q in p + 1..4 {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if th == 0.0 { 1.0 } else { th.signum() / (th.abs() + (th * th + 1.0).sqrt()) };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..4 {
                    let (x, y) = (a[k][p], a[k][q]);
                    (a[k][p], a[k][q]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..4 {
                    let (x, y) = (a[p][k], a[q][k]);
                    (a[p][k], a[q][k]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..4 {
                    let (x, y) = (v[k][p], v[k][q]);
                    (v[k][p], v[k][q]) = (c * x - s * y, s * x + c * y);
                }
            }
        }
    }
    let m = (0..4).max_by(|&i, &j| a[i][i].total_cmp(&a[j][j]).then(j.cmp(&i))).unwrap_or(0);
    [v[0][m], v[1][m], v[2][m], v[3][m]]
}

/// Khớp cứng có trọng số `w` từ `p` → `q` (bình phương nhỏ nhất).
pub fn khop_trong_so(p: &[Vec3], q: &[Vec3], w: &[f64]) -> PhepCung {
    let tw = w.iter().sum::<f64>().max(1e-300);
    let tam = |x: &[Vec3]| x.iter().zip(w).fold(DVec3::ZERO, |s, (a, &k)| s + a.as_dvec3() * k) / tw;
    let (cp, cq) = (tam(p), tam(q));
    let mut s = [[0f64; 3]; 3];
    for ((a, b), &k) in p.iter().zip(q).zip(w) {
        let (a, b) = ((a.as_dvec3() - cp).to_array(), (b.as_dvec3() - cq).to_array());
        (0..9).for_each(|i| s[i / 3][i % 3] += k * a[i / 3] * b[i % 3]);
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    let nm = [
        [xx + yy + zz, yz - zy, zx - xz, xy - yx],
        [yz - zy, xx - yy - zz, xy + yx, zx + xz],
        [zx - xz, xy + yx, -xx + yy - zz, yz + zy],
        [xy - yx, zx + xz, yz + zy, -xx - yy + zz],
    ];
    PhepCung { q: rieng_lon_nhat(nm), tam_p: cp, tam_q: cq }
}

/// Khớp cứng bền (IRLS Cauchy). Trả (phép cứng, trung vị phần dư của khớp thường (vòng đầu), trung vị phần dư
/// cuối) — m; hai số để chẩn đoán neo trải qua da gập.
pub fn khop_ben(p: &[Vec3], q: &[Vec3]) -> (PhepCung, f32, f32) {
    let mut w = vec![1.0f64; p.len()];
    let mut k = khop_trong_so(p, q, &w);
    let tv0 = trung_vi(&du(&k, p, q));
    irls(p, q, &mut w, &mut k);
    (k, tv0 as f32, trung_vi(&du(&k, p, q)) as f32)
}

/// Phần dư |k(p) − q| từng neo.
fn du(k: &PhepCung, p: &[Vec3], q: &[Vec3]) -> Vec<f64> {
    p.iter().zip(q).map(|(a, b)| k.ap(*a).as_dvec3().distance(b.as_dvec3())).collect()
}

fn trung_vi(r: &[f64]) -> f64 {
    let mut s = r.to_vec();
    s.sort_by(f64::total_cmp);
    s.get(s.len() / 2).copied().unwrap_or(0.0)
}

/// `VONG_IRLS` vòng IRLS Cauchy từ phép `k` (thang = trung vị phần dư của neo đang có trọng số > 0).
fn irls(p: &[Vec3], q: &[Vec3], w: &mut [f64], k: &mut PhepCung) {
    for _ in 0..VONG_IRLS {
        let r = du(k, p, q);
        let tv = trung_vi(&r.iter().zip(w.iter()).filter(|(_, &w)| w > 0.0).map(|(r, _)| *r).collect::<Vec<_>>());
        let c = (HE_THANG * tv).max(THANG_MIN);
        w.iter_mut().zip(&r).for_each(|(w, r)| *w = 1.0 / (1.0 + (r / c) * (r / c)));
        *k = khop_trong_so(p, q, w);
    }
}

/// Các phép cứng ứng viên (thứ tự cố định): [khớp bền (mode chính), khớp bền trên neo NGOẠI LAI của mode chính
/// (mode thứ hai — vùng da kia của chỗ gập, nếu ≥ 3 neo và ≥ 10 % neo), khớp thường]. Người gọi chọn theo xuyên.
pub fn ung_vien(p: &[Vec3], q: &[Vec3]) -> Vec<PhepCung> {
    let mut w = vec![1.0f64; p.len()];
    let thuong = khop_trong_so(p, q, &w);
    let mut k = thuong;
    irls(p, q, &mut w, &mut k);
    let mut ra = vec![k];
    let r = du(&k, p, q);
    let c = (HE_THANG * trung_vi(&r)).max(THANG_MIN);
    let mut w2: Vec<f64> = r.iter().map(|&r| if r > 3.0 * c { 1.0 } else { 0.0 }).collect();
    let n2 = w2.iter().filter(|&&w| w > 0.0).count();
    if n2 >= 3 && n2 * 10 >= p.len() {
        let mut k2 = khop_trong_so(p, q, &w2);
        // IRLS mode hai chỉ trên neo ngoại lai của mode chính (neo inlier mode chính giữ w = 0).
        for _ in 0..VONG_IRLS {
            let r2 = du(&k2, p, q);
            let tv = trung_vi(&r2.iter().zip(&w2).filter(|(_, &w)| w > 0.0).map(|(r, _)| *r).collect::<Vec<_>>());
            let c2 = (HE_THANG * tv).max(THANG_MIN);
            w2.iter_mut().zip(&r2).zip(&r).for_each(|((w, r2), r1)| *w = if *r1 > 3.0 * c { 1.0 / (1.0 + (r2 / c2) * (r2 / c2)) } else { 0.0 });
            k2 = khop_trong_so(p, q, &w2);
        }
        ra.push(k2);
    }
    ra.push(thuong);
    ra
}
