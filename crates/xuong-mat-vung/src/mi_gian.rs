//! Ràng buộc CHỐNG GIÃN CẠNH và CHỐNG LẬT tam giác trong bộ giải tiếp xúc của vùng mí (MAT-5.2). Hai nguồn giãn đo
//! được (Antonia): (1) xương dải quay mỗi đỉnh f × góc quanh tâm mắt, ở khoé mí trên và mí dưới quay NGƯỢC chiều
//! nhau trên khoảng ngắn → cạnh nối hai mí giãn tới 2,9× khi chỉ nhắm, 3,6× khi nhắm + nhìn xuống; (2) đẩy khép kín
//! `mi_kin` ở dáng nhắm × nhìn xuống kéo mép khoé nhiều mm rồi lan điều hoà tắt về 0 trong bán kính ngắn → 6,25× ở
//! nhìn 0,5. Luật chung trên da vùng dò (chỉ dời đỉnh dải mí):
//! - cạnh dài hơn `tran` × dài nghỉ → hai đầu kéo lại gần nhau phần vượt (chia đều; một đầu dời được thì đầu đó đi hết);
//! - tam giác có pháp tuyến ngược pháp tuyến nghỉ n0 → đỉnh đi theo gradient của (n · n0) (bước Gauss–Newton tới
//!   n · n0 = `LE_LAT` × |n0|²).
//!
//! Đẩy MỀM: bộ giải chỉ dùng khi dáng đã hết cắt da (cắt luôn ưu tiên).

use crate::go_cai_cap::Day;
use crate::kieu::Vec3;

/// Đích bỏ lật: n · n0 = LE_LAT × |n0|² (tam giác dựng lại tới 10 % diện tích nghỉ theo hướng đúng).
const LE_LAT: f32 = 0.1;
/// Dung sai tương đối trên trần giãn.
const DUNG: f32 = 1e-3;

/// Cạnh (a, b, dài nghỉ) và tam giác (đỉnh, pháp tuyến nghỉ chưa chuẩn hoá) da vùng dò từng bên; trần giãn.
pub struct ChongGian {
    canh: [Vec<(u32, u32, f32)>; 2],
    tam: [Vec<([u32; 3], Vec3)>; 2],
    /// Trần đích (kéo về) và ngưỡng BẬT (dáng chỉ bắt đầu nhận đẩy khi có cạnh giãn quá ngưỡng này hoặc tam giác
    /// lật — trễ: dáng giãn nhẹ không sinh thêm hình sửa).
    tran: f32,
    kich: f32,
}

fn phap(p: &[Vec3], t: [u32; 3]) -> Vec3 {
    (p[t[1] as usize] - p[t[0] as usize]).cross(p[t[2] as usize] - p[t[0] as usize])
}

impl ChongGian {
    /// Cạnh / tam giác của `tam` có ít nhất một đỉnh thuộc `dong`, mọi đỉnh cùng bên (`trai`).
    pub fn moi(nen: &[Vec3], tam: &[[u32; 3]], dong: &[bool], trai: &[bool], (tran, kich): (f32, f32)) -> ChongGian {
        let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
        e.sort_unstable();
        e.dedup();
        let mut canh = [Vec::new(), Vec::new()];
        for (a, b) in e {
            let (ia, ib) = (a as usize, b as usize);
            let l0 = nen[ia].distance(nen[ib]);
            if (dong[ia] || dong[ib]) && trai[ia] == trai[ib] && l0 > 1e-9 {
                canh[usize::from(!trai[ia])].push((a, b, l0));
            }
        }
        let mut tg = [Vec::new(), Vec::new()];
        for &t in tam {
            let ben = trai[t[0] as usize];
            let n0 = phap(nen, t);
            if t.iter().any(|&i| dong[i as usize]) && t.iter().all(|&i| trai[i as usize] == ben) && n0.length_squared() > 1e-24 {
                tg[usize::from(!ben)].push((t, n0));
            }
        }
        ChongGian { canh, tam: tg, tran, kich: kich.max(tran) }
    }

    /// Dáng `q` bên `ben` cần chống giãn / lật: có cạnh giãn quá ngưỡng bật hoặc tam giác lật.
    pub fn vuot(&self, q: &[Vec3], ben: usize) -> bool {
        self.canh[ben].iter().any(|&(a, b, l0)| q[a as usize].distance(q[b as usize]) > self.kich * l0)
            || self.tam[ben].iter().any(|&(t, n0)| phap(q, t).dot(n0) < 0.0)
    }

    /// Đẩy kéo ngắn cạnh giãn quá trần và dựng lại tam giác lật, bên `ben`, trên dáng `q` (chỉ đỉnh `dong`; chưa quy
    /// về bên trái).
    pub fn day(&self, q: &[Vec3], ben: usize, dong: &[bool]) -> Vec<Day> {
        let mut ra = Vec::new();
        for &(a, b, l0) in &self.canh[ben] {
            let v = q[b as usize] - q[a as usize];
            let l = v.length();
            // Chỉ cạnh vượt trần quá DUNG (dừng sớm, khỏi đuổi phần thừa nhỏ do lấy trung bình đẩy); kéo về đúng trần.
            let du = l - self.tran * l0;
            if du <= DUNG * self.tran * l0 {
                continue;
            }
            let u = v / l;
            let (da, db) = (dong[a as usize], dong[b as usize]);
            let k = if da && db { 0.5 } else { 1.0 };
            if da {
                ra.push((a, u, du * k));
            }
            if db {
                ra.push((b, -u, du * k));
            }
        }
        for &(t, n0) in &self.tam[ben] {
            let thieu = LE_LAT * n0.length_squared() - phap(q, t).dot(n0);
            if thieu <= 0.0 || phap(q, t).dot(n0) > 0.0 {
                continue;
            }
            // Gradient của (p1 − p0) × (p2 − p0) · n0 theo p_k: (p_{k+1} − p_{k+2}) × n0.
            let g: [Vec3; 3] = std::array::from_fn(|k| (q[t[(k + 1) % 3] as usize] - q[t[(k + 2) % 3] as usize]).cross(n0));
            let tong: f32 = (0..3).filter(|&k| dong[t[k] as usize]).map(|k| g[k].length_squared()).sum();
            if tong <= 1e-30 {
                continue;
            }
            for k in (0..3).filter(|&k| dong[t[k] as usize]) {
                let m = thieu / tong * g[k].length();
                if m > 0.0 {
                    ra.push((t[k], g[k].normalize_or_zero(), m));
                }
            }
        }
        ra
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn keo_canh_gian() {
        let nen = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let cg = ChongGian::moi(&nen, &[[0, 1, 2]], &[true, true, false], &[true; 3], (2.0, 2.5));
        assert!(cg.vuot(&[Vec3::ZERO, Vec3::X * 3.0, Vec3::Y], 0) && !cg.vuot(&[Vec3::ZERO, Vec3::X * 2.2, Vec3::Y], 0));
        let q = [Vec3::ZERO, Vec3::X * 2.5, Vec3::Y];
        let d = cg.day(&q, 0, &[true, true, false]);
        assert_eq!(d.len(), 2, "{d:?}");
        assert!((d[0].2 - 0.25).abs() < 1e-6 && d[0].1.x > 0.0 && d[1].1.x < 0.0);
        assert!(cg.day(&nen, 0, &[true, true, false]).is_empty());
    }

    #[test]
    fn dung_lai_tam_giac_lat() {
        let nen = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let cg = ChongGian::moi(&nen, &[[0, 1, 2]], &[false, false, true], &[true; 3], (10.0, 10.0));
        let mut q = [Vec3::ZERO, Vec3::X, -Vec3::Y * 0.5];
        let d = cg.day(&q, 0, &[false, false, true]);
        assert_eq!(d.len(), 1);
        q[2] += d[0].1 * d[0].2;
        assert!(phap(&q, [0, 1, 2]).z > 0.0, "{q:?}");
    }
}
