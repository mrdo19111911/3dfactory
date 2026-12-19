//! Chuỗi xương lưỡi `luoi.0`–`luoi.{SO_DOT-1}` (MAT-3.3): trục chính của khối lưỡi (thành phần chính PCA,
//! hướng sao cho đầu lưỡi về +z = phía mặt glTF), chia đều thành các đốt; khớp k = trọng tâm các đỉnh quanh
//! mặt cắt k (tổ hợp đỉnh nên đi theo dáng). Da: mỗi đỉnh trộn tuyến tính giữa hai đốt kề theo vị trí trên trục.

use crate::kieu::{KhopDinh, Vec3};
use glam::{DMat3, DVec3};

/// Số đốt lưỡi.
pub const SO_DOT: usize = 5;

/// Kết quả: khớp 0..=SO_DOT (đầu đốt k = khớp k, đuôi = khớp k+1) và da từng đỉnh (đỉnh gốc, [(đốt, w)]).
pub struct ChuoiLuoi {
    pub khop: Vec<KhopDinh>,
    pub da: Vec<(u32, Vec<(usize, f32)>)>,
}

/// Trục chính (đơn vị) của tập điểm quanh trọng tâm `tb`, bằng lặp luỹ thừa trên ma trận hiệp phương sai.
fn truc_chinh(p: &[DVec3], tb: DVec3) -> DVec3 {
    let mut c = DMat3::ZERO;
    for &x in p {
        let d = x - tb;
        c += DMat3::from_cols(d * d.x, d * d.y, d * d.z);
    }
    let mut v = DVec3::new(0.0, 0.0, 1.0);
    for _ in 0..200 {
        let u = c * v;
        if u.length() < 1e-30 {
            break;
        }
        v = u.normalize();
    }
    if v.z < 0.0 {
        -v
    } else {
        v
    }
}

/// Dựng chuỗi lưỡi từ các đỉnh của mảnh lưỡi. Rỗng → None.
pub fn chuoi_luoi(dinh: &[Vec3], chi_so: &[u32]) -> Option<ChuoiLuoi> {
    if chi_so.is_empty() {
        return None;
    }
    let p: Vec<DVec3> = chi_so.iter().map(|&i| dinh[i as usize].as_dvec3()).collect();
    let tb = p.iter().sum::<DVec3>() / p.len() as f64;
    let truc = truc_chinh(&p, tb);
    let t: Vec<f64> = p.iter().map(|x| (*x - tb).dot(truc)).collect();
    let (t0, t1) = t.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    let h = ((t1 - t0) / SO_DOT as f64).max(1e-12);
    let khop = (0..=SO_DOT)
        .map(|k| {
            let tk = t0 + k as f64 * h;
            let mut gan: Vec<u32> = chi_so.iter().zip(&t).filter(|(_, &x)| (x - tk).abs() <= 0.5 * h).map(|(&i, _)| i).collect();
            if gan.is_empty() {
                let j = (0..t.len()).min_by(|&a, &b| (t[a] - tk).abs().total_cmp(&(t[b] - tk).abs())).unwrap_or(0);
                gan.push(chi_so[j]);
            }
            let w = vec![1.0 / gan.len() as f32; gan.len()];
            KhopDinh { chi_so: gan, trong_so: w, lech: Vec3::ZERO }
        })
        .collect();
    let da = chi_so
        .iter()
        .zip(&t)
        .map(|(&i, &x)| {
            // Tâm đốt k ở (k + 0,5)·h; trộn tuyến tính giữa hai tâm kề, ngoài hai đầu thì một đốt.
            let u = ((x - t0) / h - 0.5).clamp(0.0, (SO_DOT - 1) as f64);
            let k = (u.floor() as usize).min(SO_DOT - 1);
            let f = (u - k as f64) as f32;
            let mut hang = vec![(k, 1.0 - f)];
            if f > 0.0 && k + 1 < SO_DOT {
                hang.push((k + 1, f));
            }
            hang.retain(|x| x.1 > 0.0);
            hang.sort_by(|a, b| b.1.total_cmp(&a.1));
            (i, hang)
        })
        .collect();
    Some(ChuoiLuoi { khop, da })
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn hop_dai_theo_z() {
        let d: Vec<Vec3> = (0..60).map(|k| Vec3::new((k % 3) as f32 * 0.005, (k % 2) as f32 * 0.003, (k / 3) as f32 * 0.002)).collect();
        let cs: Vec<u32> = (0..60).collect();
        let c = chuoi_luoi(&d, &cs).unwrap();
        assert_eq!(c.khop.len(), SO_DOT + 1);
        let z: Vec<f32> = c.khop.iter().map(|k| k.vi_tri(&d).z).collect();
        assert!(z.windows(2).all(|w| w[1] > w[0]), "khớp tăng dần về +z: {z:?}");
        assert!(c.da.iter().all(|(_, h)| (h.iter().map(|x| x.1).sum::<f32>() - 1.0).abs() < 1e-6));
        assert!(chuoi_luoi(&d, &[]).is_none());
    }
}
