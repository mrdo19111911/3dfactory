//! Biến đổi tương tự bình phương tối thiểu (phần trong của `nguon_toc`, TOC-3.1): phương pháp quaternion
//! của Horn (1987) — trị riêng lớn nhất của ma trận đối xứng 4×4, giải bằng Jacobi vòng (tất định, f64).
//! Tương đương Umeyama nhưng không cần SVD (glam không có).

use crate::kieu::{Mat4, Quat, Vec3};
use xuong_kieu::kieu::{DQuat, DVec3};

/// Xem `nguon_toc::bien_doi_tuong_tu`.
pub(crate) fn tuong_tu(nguon: &[Vec3], dich: &[Vec3]) -> Mat4 {
    let n = nguon.len().min(dich.len());
    if n == 0 {
        return Mat4::IDENTITY;
    }
    let a: Vec<DVec3> = nguon[..n].iter().map(|p| p.as_dvec3()).collect();
    let b: Vec<DVec3> = dich[..n].iter().map(|p| p.as_dvec3()).collect();
    let (ma, mb) = (a.iter().sum::<DVec3>() / n as f64, b.iter().sum::<DVec3>() / n as f64);
    if !khong_thang_hang(&a) {
        return Mat4::from_translation((mb - ma).as_vec3());
    }
    let mut s = [[0.0f64; 3]; 3];
    let mut chuan_a = 0.0f64;
    for (p, q) in a.iter().zip(&b) {
        let (p, q) = ((*p - ma).to_array(), (*q - mb).to_array());
        for i in 0..3 {
            for j in 0..3 {
                s[i][j] += p[i] * q[j];
            }
        }
        chuan_a += p.iter().map(|x| x * x).sum::<f64>();
    }
    let [[sxx, sxy, sxz], [syx, syy, syz], [szx, szy, szz]] = s;
    let nn = [
        [sxx + syy + szz, syz - szy, szx - sxz, sxy - syx],
        [syz - szy, sxx - syy - szz, sxy + syx, szx + sxz],
        [szx - sxz, sxy + syx, -sxx + syy - szz, syz + szy],
        [sxy - syx, szx + sxz, syz + szy, -sxx - syy + szz],
    ];
    let v = vec_rieng_lon_nhat(nn);
    let q = DQuat::from_xyzw(v[1], v[2], v[3], v[0]).normalize();
    let tu = a.iter().zip(&b).map(|(p, w)| (*w - mb).dot(q * (*p - ma))).sum::<f64>();
    let ti_le = if chuan_a > 0.0 { tu / chuan_a } else { 1.0 };
    let t = mb - q * ma * ti_le;
    let qf = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
    Mat4::from_scale_rotation_translation(Vec3::splat(ti_le as f32), qf, t.as_vec3())
}

/// Có ít nhất 3 điểm không thẳng hàng (diện tích tam giác lớn nhất > 1e-12 × cỡ²)?
fn khong_thang_hang(a: &[DVec3]) -> bool {
    if a.len() < 3 {
        return false;
    }
    let co = a.iter().fold(0.0f64, |m, p| m.max(p.distance(a[0])));
    let xa = a.iter().copied().max_by(|p, q| p.distance(a[0]).total_cmp(&q.distance(a[0]))).unwrap_or(a[0]);
    let d = xa - a[0];
    let dt = a.iter().fold(0.0f64, |m, p| m.max(d.cross(*p - a[0]).length()));
    dt > 1e-9 * co * co
}

/// Véc-tơ riêng ứng trị riêng lớn nhất của ma trận đối xứng 4×4 (Jacobi vòng, ≤ 50 lượt).
fn vec_rieng_lon_nhat(mut a: [[f64; 4]; 4]) -> [f64; 4] {
    let mut v = [[0.0f64; 4]; 4];
    (0..4).for_each(|i| v[i][i] = 1.0);
    for _ in 0..50 {
        let lech: f64 = (0..4).flat_map(|i| (0..4).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let tong: f64 = (0..4).map(|i| a[i][i] * a[i][i]).sum::<f64>() + lech;
        if lech <= 1e-30 * tong.max(f64::MIN_POSITIVE) {
            break;
        }
        for p in 0..3 {
            for q in p + 1..4 {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let (c, s) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
                for k in 0..4 {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..4 {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for k in 0..4 {
                    let (vkp, vkq) = (v[k][p], v[k][q]);
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let i = (0..4).fold(0, |b, i| if a[i][i] > a[b][b] { i } else { b });
    [v[0][i], v[1][i], v[2][i], v[3][i]]
}

/// Bước Levenberg–Marquardt của `can_dau`: giải (H + μ·diag H + ε) x = b (khử Gauss chọn trụ). Suy biến → None.
pub(crate) fn giai_lm(mut a: [[f64; 8]; 7], mu: f64) -> Option<[f64; 7]> {
    let vet = (0..7).map(|i| a[i][i]).sum::<f64>().max(1e-300);
    for i in 0..7 {
        a[i][i] += mu * a[i][i] + 1e-12 * vet;
    }
    for cot in 0..7 {
        let tru = (cot..7).max_by(|&i, &j| a[i][cot].abs().total_cmp(&a[j][cot].abs()))?;
        if !(a[tru][cot].abs() > 1e-300) {
            return None;
        }
        a.swap(cot, tru);
        for i in 0..7 {
            if i != cot {
                let f = a[i][cot] / a[cot][cot];
                (cot..8).for_each(|j| a[i][j] -= f * a[cot][j]);
            }
        }
    }
    let x: [f64; 7] = std::array::from_fn(|i| a[i][7] / a[i][i]);
    x.iter().all(|v| v.is_finite()).then_some(x)
}
