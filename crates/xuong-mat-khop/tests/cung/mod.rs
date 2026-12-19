//! Đo "lưới cứng vẫn cứng" cho test MAT-6.1, ĐỘC LẬP với bộ giải và hàm trọng số: thành phần liên thông của từng
//! mảnh răng (tam giác có cả ba đỉnh cùng mảnh), rồi lệch khỏi chuyển động cứng tốt nhất (Kabsch, cách Horn:
//! quaternion = vectơ riêng lớn nhất của ma trận 4×4 đối xứng, Jacobi f64).

use glam::{DQuat, DVec3};

/// Thành phần liên thông (≥ 4 đỉnh) của các đỉnh thuộc mảnh `m`, nối bằng tam giác có cả ba đỉnh thuộc mảnh `m`.
pub fn thanh_phan(manh: &[u32], tam: &[[u32; 3]], m: u32) -> Vec<Vec<usize>> {
    let n = manh.len();
    let mut cha: Vec<usize> = (0..n).collect();
    fn goc(cha: &mut [usize], mut i: usize) -> usize {
        while cha[i] != i {
            cha[i] = cha[cha[i]];
            i = cha[i];
        }
        i
    }
    let mut co = vec![false; n];
    for t in tam.iter().filter(|t| t.iter().all(|&i| manh[i as usize] == m)) {
        for k in 0..3 {
            let (a, b) = (goc(&mut cha, t[k] as usize), goc(&mut cha, t[(k + 1) % 3] as usize));
            cha[a.max(b)] = a.min(b);
            co[t[k] as usize] = true;
        }
    }
    let mut nhom: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for i in (0..n).filter(|&i| co[i]) {
        let g = goc(&mut cha, i);
        nhom.entry(g).or_default().push(i);
    }
    nhom.into_values().filter(|v| v.len() >= 4).collect()
}

/// Lệch lớn nhất (mm) của `sau[i]` khỏi biến đổi cứng tốt nhất đưa `truoc[i]` → `sau[i]` trên tập `ds`.
pub fn lech_cung(truoc: &[DVec3], sau: &[DVec3], ds: &[usize]) -> f64 {
    let k = ds.len() as f64;
    let pc = ds.iter().map(|&i| truoc[i]).sum::<DVec3>() / k;
    let qc = ds.iter().map(|&i| sau[i]).sum::<DVec3>() / k;
    let mut s = [[0.0f64; 3]; 3];
    for &i in ds {
        let (p, q) = (truoc[i] - pc, sau[i] - qc);
        let (p, q) = (p.to_array(), q.to_array());
        for a in 0..3 {
            for b in 0..3 {
                s[a][b] += p[a] * q[b];
            }
        }
    }
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
    let mut n = [
        [xx + yy + zz, yz - zy, zx - xz, xy - yx],
        [yz - zy, xx - yy - zz, xy + yx, zx + xz],
        [zx - xz, xy + yx, -xx + yy - zz, yz + zy],
        [xy - yx, zx + xz, yz + zy, -xx - yy + zz],
    ];
    let q = vec_rieng_lon(&mut n);
    let r = DQuat::from_xyzw(q[1], q[2], q[3], q[0]).normalize();
    ds.iter().map(|&i| (r * (truoc[i] - pc) + qc - sau[i]).length()).fold(0.0, f64::max) * 1e3
}

/// Vectơ riêng ứng trị riêng lớn nhất của ma trận đối xứng 4×4 (Jacobi vòng, hội tụ bậc hai).
fn vec_rieng_lon(a: &mut [[f64; 4]; 4]) -> [f64; 4] {
    let mut v = [[0.0f64; 4]; 4];
    (0..4).for_each(|i| v[i][i] = 1.0);
    for _ in 0..60 {
        let lech: f64 = (0..4).flat_map(|p| (p + 1..4).map(move |q| (p, q))).map(|(p, q)| a[p][q] * a[p][q]).sum();
        if lech < 1e-30 {
            break;
        }
        for p in 0..4 {
            for q in p + 1..4 {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                // signum(±0) = ±1 nên θ = 0 cho t = ±1 (xoay 45°), đúng.
                let t = th.signum() / (th.abs() + (th * th + 1.0).sqrt());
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
    let j = (0..4).max_by(|&x, &y| a[x][x].total_cmp(&a[y][y])).unwrap_or(0);
    [v[0][j], v[1][j], v[2][j], v[3][j]]
}

/// Tự kiểm phép đo: xoay + dời cứng → lệch ≈ 0; kéo giãn một trục → lệch > 0.
pub fn tu_kiem() {
    let p: Vec<DVec3> = (0..50).map(|i| DVec3::new((i as f64 * 0.37).sin(), (i as f64 * 0.11).cos(), i as f64 * 0.01) * 0.03).collect();
    let r = DQuat::from_axis_angle(DVec3::new(0.3, -0.5, 0.8).normalize(), 0.4);
    let q: Vec<DVec3> = p.iter().map(|&x| r * x + DVec3::new(0.01, -0.002, 0.005)).collect();
    let ds: Vec<usize> = (0..p.len()).collect();
    assert!(lech_cung(&p, &q, &ds) < 1e-9, "Kabsch sai trên chuyển động cứng");
    let g: Vec<DVec3> = q.iter().map(|&x| x * DVec3::new(1.05, 1.0, 1.0)).collect();
    assert!(lech_cung(&p, &g, &ds) > 0.05, "Kabsch không thấy biến dạng");
}
