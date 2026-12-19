//! Kiểm DA-1.7 (cắt k) của người kiểm: đo lại lệch LBS, vị trí các đỉnh > 1 mm và cận dưới "k = 4 xương tự do".
//! Dùng bộ nạp golden `chung_cor` của crate test cha.

use crate::chung_cor::*;
use xuong_da::cat_k::cat_k_chi_tiet;
use xuong_da::kieu::*;
use xuong_kieu::kieu::DVec3;

/// LBS các tư thế với da `d`.
fn lbs_ca(a: &AntoniaPhu, d: &Da) -> Vec<Vec<Vec3>> {
    a.ma_tran_da.iter().map(|m| {
        let mut r = vec![Vec3::ZERO; a.nv.dinh.len()];
        lbs_csr(d, m, &a.nv.dinh, &mut r);
        r
    }).collect()
}

/// (C1) Cắt k trên Antonia + phụ 174 xương, k = 4, 5, 6, 8: Σw, ≤ k, lệch LBS 17 tư thế, so cách cắt thường.
#[test]
fn c1_cat_k_do_lai() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    let goc = lbs_ca(&a, da);
    for k in [4usize, 5, 6, 8] {
        let (d, tk) = cat_k_chi_tiet(da, &a.nv.khung, k);
        for i in 0..d.so_dinh() {
            let (xs, ws) = d.hang(i);
            let s: f64 = ws.iter().map(|&w| w as f64).sum();
            assert!(xs.len() <= k && (s - 1.0).abs() <= 1e-5, "k={k} đỉnh {i}: {} xương Σ={s}", xs.len());
        }
        let (thuong, w_thuong) = da.cat_k(k);
        let (rl, rt) = (lbs_ca(&a, &d), lbs_ca(&a, &thuong));
        let max = |r: &[Vec<Vec3>]| r.iter().zip(&a.tu_the).map(|(p, t)| (lech(p, &goc[a.tu_the.iter().position(|x| x == t).unwrap()]), t.clone())).fold((0f32, String::new()), |b, x| if x.0 > b.0 { x } else { b });
        let (l, lt) = (max(&rl), max(&rt));
        let so18 = |r: &[Vec<Vec3>]| (0..a.nv.dinh.len()).filter(|&i| r.iter().zip(&goc).any(|(p, g)| (p[i] - g[i]).length() > 1e-3)).count();
        println!("k={k}: LUẬT lệch {:.3} mm ({}) w mất {:.4} dồn {:.4} bỏ {:.4}; #đỉnh>1mm {}  |  THƯỜNG lệch {:.3} mm ({}) w cắt {w_thuong:.4}; #đỉnh>1mm {}", l.0 * 1e3, l.1, tk.mat_max, tk.don_max, tk.bo_max, so18(&rl), lt.0 * 1e3, lt.1, so18(&rt));
    }
}

/// Giải hệ nhỏ n×n (Gauss, chọn trụ); None nếu suy biến.
fn giai(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-14 {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        x[c] = (b[c] - (c + 1..n).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    Some(x)
}

/// Với tập xương `s`: trọng số Σ=1 (tự do dấu) cực tiểu hoá lệch tối đa theo tư thế (IRLS); trả lệch tối đa (m).
fn lech_tot_nhat(a: &AntoniaPhu, v: Vec3, s: &[u32], dich: &[Vec3]) -> f64 {
    let n = s.len();
    let p: Vec<Vec<DVec3>> = s.iter().map(|&x| a.ma_tran_da.iter().map(|m| m[x as usize].as_dmat4().transform_point3(v.as_dvec3())).collect()).collect();
    let (nt, mut tp) = (a.ma_tran_da.len(), vec![1.0f64; a.ma_tran_da.len()]);
    let mut tot = f64::INFINITY;
    for _ in 0..40 {
        // biến w_0..w_{n-2}, w_{n-1} = 1 − Σ.
        let m = n - 1;
        let (mut ata, mut atb) = (vec![vec![0.0; m]; m], vec![0.0; m]);
        for t in 0..nt {
            let y = dich[t].as_dvec3() - p[n - 1][t];
            for i in 0..m {
                let ai = p[i][t] - p[n - 1][t];
                atb[i] += tp[t] * ai.dot(y);
                for j in 0..m {
                    ata[i][j] += tp[t] * ai.dot(p[j][t] - p[n - 1][t]);
                }
            }
        }
        for (i, r) in ata.iter_mut().enumerate() {
            r[i] += 1e-12;
        }
        let Some(w) = giai(ata, atb) else { return f64::INFINITY };
        let wl = 1.0 - w.iter().sum::<f64>();
        let err: Vec<f64> = (0..nt).map(|t| ((0..m).map(|i| p[i][t] * w[i]).sum::<DVec3>() + p[m][t] * wl - dich[t].as_dvec3()).length()).collect();
        let mx = err.iter().cloned().fold(0.0, f64::max);
        tot = tot.min(mx);
        for t in 0..nt {
            tp[t] *= (err[t] / mx.max(1e-12)).max(0.05);
        }
    }
    tot
}

/// (C2) 18-ish đỉnh > 1 mm: vị trí (xương trội, tư thế) + KIỂM "k=4 không thể < 1 mm": thử MỌI tập 4 xương với trọng số
/// tối ưu theo 17 tư thế (cận dưới thiên về có lợi cho k=4). Không phải tiêu chuẩn của luật — chỉ để xét nhận định.
#[test]
fn c2_dinh_vuot_1mm_va_can_duoi() {
    let Some(a) = antonia_phu() else { return };
    let da = a.nv.da.as_ref().unwrap();
    let goc = lbs_ca(&a, da);
    let (d, _) = cat_k_chi_tiet(da, &a.nv.khung, 4);
    let rc = lbs_ca(&a, &d);
    let (mut xau, mut tot_het) = (0, 0.0f64);
    let mut dem_tt = std::collections::BTreeMap::new();
    for i in 0..a.nv.dinh.len() {
        let (mx, tt) = (0..goc.len()).map(|t| ((rc[t][i] - goc[t][i]).length(), t)).fold((0f32, 0), |b, x| if x.0 > b.0 { x } else { b });
        if mx <= 1e-3 {
            continue;
        }
        xau += 1;
        *dem_tt.entry(a.tu_the[tt].clone()).or_insert(0) += 1;
        let (xs, ws) = da.hang(i);
        let troi = xs.iter().zip(ws).fold((0u32, 0f32), |b, (&x, &w)| if w > b.1 { (x, w) } else { b }).0;
        // tập xương: cắt luật (≥ 4) → xét mọi tập 4 trong hàng gốc.
        let m = xs.len();
        let mut tot = f64::INFINITY;
        for s0 in 0..m {
            for s1 in s0 + 1..m {
                for s2 in s1 + 1..m {
                    for s3 in s2 + 1..m {
                        let s = [xs[s0], xs[s1], xs[s2], xs[s3]];
                        let dich: Vec<Vec3> = (0..goc.len()).map(|t| goc[t][i]).collect();
                        tot = tot.min(lech_tot_nhat(&a, a.nv.dinh[i], &s, &dich));
                    }
                }
            }
        }
        tot_het = tot_het.max(tot);
        println!("đỉnh {i}: {m} xương, trội {}, y={:.3} x={:.3}, lệch luật {:.3} mm ({}), tốt nhất 4 xương tự do {:.3} mm", a.nv.khung.xuong[troi as usize].ten, a.nv.dinh[i].y, a.nv.dinh[i].x, mx * 1e3, a.tu_the[tt], tot * 1e3);
    }
    println!("TỔNG: {xau} đỉnh > 1 mm; theo tư thế tệ nhất: {dem_tt:?}; cận dưới 4-xương-tự-do lớn nhất {:.3} mm", tot_het * 1e3);
}
