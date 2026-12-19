//! Phần giải KKT trên từng tập con của `qp` (dời nguyên văn): bộ đệm `Bo`, `giai_hang` và bộ giải Gauss.

use super::to_hop_tiep;

/// Bộ đệm dùng lại cho mọi tập con của một hàng (không cấp phát trong vòng duyệt).
pub(crate) struct Bo {
    a: Vec<f64>,
    b: Vec<f64>,
    x: Vec<f64>,
    c: Vec<usize>,
    tap: Vec<usize>,
}

impl Bo {
    pub(crate) fn moi(m: usize, k: usize) -> Bo {
        let t = k.min(m) + 1;
        Bo { a: vec![0.0; t * t], b: vec![0.0; t], x: vec![0.0; t], c: Vec::with_capacity(t), tap: Vec::with_capacity(t) }
    }
}

/// Nghiệm tốt nhất: (trọng số mới theo vị trí trong hàng, chi phí). Chỉ xét tập con có toàn chỉ số ∈ `duoc`
/// (vị trí được phép giữ); `duoc` rỗng → mọi vị trí. `q` phẳng m × m.
pub(crate) fn giai_hang(q: &[f64], ws: &[f64], k: usize, duoc: &[usize], bo: &mut Bo) -> (Vec<f64>, f64) {
    let m = ws.len();
    let qw: Vec<f64> = (0..m).map(|i| (0..m).map(|j| q[i * m + j] * ws[j]).sum()).collect();
    let wqw: f64 = (0..m).map(|i| ws[i] * qw[i]).sum();
    let cho: Vec<usize> = if duoc.is_empty() { (0..m).collect() } else { duoc.to_vec() };
    let mut tot: (Vec<f64>, f64) = (Vec::new(), f64::INFINITY);
    for t in 1..=k.min(cho.len()) {
        bo.c.clear();
        bo.c.extend(0..t);
        loop {
            bo.tap.clear();
            bo.tap.extend(bo.c.iter().map(|&i| cho[i]));
            if let Some(gia) = giai_tap_chon(q, m, &qw, wqw, bo) {
                if gia < tot.1 {
                    let mut day = vec![0.0; m];
                    for (&i, &v) in bo.tap.iter().zip(&bo.x) {
                        day[i] = v;
                    }
                    tot = (day, gia);
                }
            }
            if !to_hop_tiep(&mut bo.c, cho.len()) {
                break;
            }
        }
    }
    tot
}

/// Chọn bản cỡ cố định (ngăn xếp, mở vòng lặp được) cho |T| = t ≤ 12; lớn hơn dùng bản phẳng `giai_tap`.
/// Cùng thứ tự phép tính → cùng bit.
fn giai_tap_chon(q: &[f64], m: usize, qw: &[f64], wqw: f64, bo: &mut Bo) -> Option<f64> {
    match bo.tap.len() {
        1 => giai_tap_n::<2>(q, m, qw, wqw, bo),
        2 => giai_tap_n::<3>(q, m, qw, wqw, bo),
        3 => giai_tap_n::<4>(q, m, qw, wqw, bo),
        4 => giai_tap_n::<5>(q, m, qw, wqw, bo),
        5 => giai_tap_n::<6>(q, m, qw, wqw, bo),
        6 => giai_tap_n::<7>(q, m, qw, wqw, bo),
        7 => giai_tap_n::<8>(q, m, qw, wqw, bo),
        8 => giai_tap_n::<9>(q, m, qw, wqw, bo),
        _ => giai_tap(q, m, qw, wqw, bo),
    }
}

/// Như `giai_tap` với ma trận N × N (N = t + 1) trên ngăn xếp.
fn giai_tap_n<const N: usize>(q: &[f64], m: usize, qw: &[f64], wqw: f64, bo: &mut Bo) -> Option<f64> {
    let t = N - 1;
    let tap = &bo.tap[..t];
    let mut a = [[0.0f64; N]; N];
    let mut b = [0.0f64; N];
    for (r, &i) in tap.iter().enumerate() {
        for (s, &j) in tap.iter().enumerate() {
            a[r][s] = q[i * m + j];
        }
        a[r][t] = 0.5;
        a[t][r] = 1.0;
        b[r] = qw[i];
    }
    b[t] = 1.0;
    let thang: f64 = a.iter().flatten().fold(0.0, |s: f64, v| s.max(v.abs()));
    for c in 0..N {
        let p = (c..N).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() <= 1e-14 * thang {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        let hc = a[c];
        for r in c + 1..N {
            let f = a[r][c] / hc[c];
            for k in c..N {
                a[r][k] -= f * hc[k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0f64; N];
    for c in (0..N).rev() {
        x[c] = (b[c] - (c + 1..N).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    if x[..t].iter().any(|&v| v < 0.0 || !v.is_finite()) {
        return None;
    }
    let mut gia = wqw;
    for (r, &i) in tap.iter().enumerate() {
        gia -= 2.0 * x[r] * qw[i];
        for (s, &j) in tap.iter().enumerate() {
            gia += x[r] * q[i * m + j] * x[s];
        }
    }
    bo.x[..t].copy_from_slice(&x[..t]);
    Some(gia)
}

/// KKT trên tập `bo.tap`: min xᵀQx − 2xᵀ(Qw) + wᵀQw, Σx = 1. None nếu suy biến hoặc có x < 0; ngược lại trả chi
/// phí, nghiệm ở `bo.x[..t]`.
fn giai_tap(q: &[f64], m: usize, qw: &[f64], wqw: f64, bo: &mut Bo) -> Option<f64> {
    let tap = &bo.tap[..];
    let t = tap.len();
    let n = t + 1;
    let a = &mut bo.a[..n * n];
    let b = &mut bo.b[..n];
    for (r, &i) in tap.iter().enumerate() {
        for (s, &j) in tap.iter().enumerate() {
            a[r * n + s] = q[i * m + j];
        }
        a[r * n + t] = 0.5;
        a[t * n + r] = 1.0;
        b[r] = qw[i];
    }
    a[t * n + t] = 0.0;
    b[t] = 1.0;
    giai(a, b, n, &mut bo.x)?;
    let x = &bo.x[..t];
    if x.iter().any(|&v| v < 0.0 || !v.is_finite()) {
        return None;
    }
    let mut gia = wqw;
    for (r, &i) in tap.iter().enumerate() {
        gia -= 2.0 * x[r] * qw[i];
        for (s, &j) in tap.iter().enumerate() {
            gia += x[r] * q[i * m + j] * x[s];
        }
    }
    Some(gia)
}

/// Gauss chọn trụ trên ma trận phẳng n × n (bị ghi đè); nghiệm vào `x[..n]`; None nếu suy biến.
fn giai(a: &mut [f64], b: &mut [f64], n: usize, x: &mut [f64]) -> Option<()> {
    let thang: f64 = a.iter().fold(0.0, |s: f64, v| s.max(v.abs()));
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i * n + c].abs().total_cmp(&a[j * n + c].abs()))?;
        if a[p * n + c].abs() <= 1e-14 * thang {
            return None;
        }
        if p != c {
            for k in 0..n {
                a.swap(c * n + k, p * n + k);
            }
            b.swap(c, p);
        }
        let (tren, duoi) = a.split_at_mut((c + 1) * n);
        let hc = &tren[c * n..];
        for r in c + 1..n {
            let hr = &mut duoi[(r - c - 1) * n..(r - c) * n];
            let f = hr[c] / hc[c];
            for k in c..n {
                hr[k] -= f * hc[k];
            }
            b[r] -= f * b[c];
        }
    }
    for c in (0..n).rev() {
        x[c] = (b[c] - (c + 1..n).map(|k| a[c * n + k] * x[k]).sum::<f64>()) / a[c * n + c];
    }
    Some(())
}
