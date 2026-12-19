// Chọn tập giữ + khớp lại trọng số cho MỘT hàng (m > k xương). Mỗi nguồn chuyển động g cho sai lệch LBS bậc hai
// E_g(x) = (x − w)ᵀ Q_g (x − w) (`mau.rs`). Cực tiểu max_g E_g (không để nguồn nào lệch lớn) với x ≥ 0, Σx = 1,
// ≤ k xương khác 0, bằng lặp trọng số nhân (`VONG` vòng): Q = Σ λ_g Q_g, λ_g ← λ_g·E_g/Σλ_hE_h; giữ x có max_g
// E_g nhỏ nhất qua các vòng. Q tổ hợp cộng `CHINH_QUY`·tr(Q)/m·I (nghiêng nhẹ về trọng số cũ, giải được khi hai
// xương chuyển động trùng nhau).
// Mỗi vòng giải ĐÚNG bài toán bậc hai trên đơn hình với giá ≤ k: duyệt mọi tập con T (1 ≤ |T| ≤ k), giải KKT có
// ràng buộc Σ = 1 trên T; nghiệm không âm là điểm hợp lệ; nghiệm tốt nhất trên mọi T = nghiệm tối ưu (nó có giá T
// nào đó, và trên giá đó là nghiệm KKT đẳng thức). Hoà → tập đứng trước (thứ tự duyệt cố định) → tất định.

/// Hệ số chính quy (tỉ lệ vết Q).
const CHINH_QUY: f64 = 1e-6;
/// Số vòng lặp trọng số nhân.
const VONG: usize = 40;

/// E(x) = (x − w)ᵀ Q (x − w).
fn sai(q: &[Vec<f64>], x: &[f64], ws: &[f64]) -> f64 {
    let d: Vec<f64> = x.iter().zip(ws).map(|(a, b)| a - b).collect();
    (0..d.len()).map(|i| d[i] * (0..d.len()).map(|j| q[i][j] * d[j]).sum::<f64>()).sum()
}

/// Nghiệm minimax (xem đầu file): (trọng số mới theo vị trí trong hàng, max_g E_g). `qs` rỗng → giữ k nặng nhất.
pub(crate) fn minimax(qs: &[Vec<Vec<f64>>], ws: &[f64], k: usize, duoc: &[usize]) -> (Vec<f64>, f64) {
    let m = ws.len();
    let mut lam = vec![1.0f64; qs.len()];
    let mut tot: (Vec<f64>, f64) = ((0..m).map(|t| if t < k { ws[t] } else { 0.0 }).collect(), f64::INFINITY);
    for _ in 0..VONG {
        let mut q = vec![vec![0.0f64; m]; m];
        for (l, qg) in lam.iter().zip(qs) {
            for i in 0..m {
                for j in 0..m {
                    q[i][j] += l * qg[i][j];
                }
            }
        }
        let vet = (0..m).map(|i| q[i][i]).sum::<f64>() / m.max(1) as f64;
        for (i, r) in q.iter_mut().enumerate() {
            r[i] += CHINH_QUY * vet + 1e-12;
        }
        let (x, gia) = giai_hang(&q, ws, k, duoc);
        if !gia.is_finite() {
            break;
        }
        let e: Vec<f64> = qs.iter().map(|qg| sai(qg, &x, ws).max(0.0)).collect();
        let lon = e.iter().cloned().fold(0.0, f64::max);
        if lon < tot.1 {
            tot = (x, lon);
        }
        let tong: f64 = lam.iter().zip(&e).map(|(l, v)| l * v).sum();
        if tong <= 0.0 {
            break;
        }
        for (l, v) in lam.iter_mut().zip(&e) {
            *l = (*l * v / tong).max(1e-9);
        }
    }
    tot
}

/// Nghiệm tốt nhất: (trọng số mới theo vị trí trong hàng, chi phí). Chỉ xét tập con có toàn chỉ số ∈ `duoc`
/// (vị trí được phép giữ); `duoc` rỗng → mọi vị trí.
pub(crate) fn giai_hang(q: &[Vec<f64>], ws: &[f64], k: usize, duoc: &[usize]) -> (Vec<f64>, f64) {
    let m = ws.len();
    let qw: Vec<f64> = (0..m).map(|i| (0..m).map(|j| q[i][j] * ws[j]).sum()).collect();
    let wqw: f64 = (0..m).map(|i| ws[i] * qw[i]).sum();
    let cho: Vec<usize> = if duoc.is_empty() { (0..m).collect() } else { duoc.to_vec() };
    let mut tot: (Vec<f64>, f64) = (Vec::new(), f64::INFINITY);
    for t in 1..=k.min(cho.len()) {
        let mut c: Vec<usize> = (0..t).collect();
        loop {
            let tap: Vec<usize> = c.iter().map(|&i| cho[i]).collect();
            if let Some((x, gia)) = giai_tap(q, &qw, wqw, &tap) {
                if gia < tot.1 {
                    let mut day = vec![0.0; m];
                    for (&i, &v) in tap.iter().zip(&x) {
                        day[i] = v;
                    }
                    tot = (day, gia);
                }
            }
            if !to_hop_tiep(&mut c, cho.len()) {
                break;
            }
        }
    }
    tot
}

/// KKT trên tập `tap`: min xᵀQx − 2xᵀ(Qw) + wᵀQw, Σx = 1. None nếu suy biến hoặc có x < 0.
fn giai_tap(q: &[Vec<f64>], qw: &[f64], wqw: f64, tap: &[usize]) -> Option<(Vec<f64>, f64)> {
    let t = tap.len();
    let mut a = vec![vec![0.0; t + 1]; t + 1];
    let mut b = vec![0.0; t + 1];
    for (r, &i) in tap.iter().enumerate() {
        for (s, &j) in tap.iter().enumerate() {
            a[r][s] = q[i][j];
        }
        a[r][t] = 0.5;
        a[t][r] = 1.0;
        b[r] = qw[i];
    }
    b[t] = 1.0;
    let x = giai(a, b)?;
    let x = &x[..t];
    if x.iter().any(|&v| v < 0.0 || !v.is_finite()) {
        return None;
    }
    let mut gia = wqw;
    for (r, &i) in tap.iter().enumerate() {
        gia -= 2.0 * x[r] * qw[i];
        for (s, &j) in tap.iter().enumerate() {
            gia += x[r] * q[i][j] * x[s];
        }
    }
    Some((x.to_vec(), gia))
}

/// Gauss chọn trụ; None nếu suy biến.
fn giai(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    let thang: f64 = a.iter().flatten().fold(0.0, |s: f64, v| s.max(v.abs()));
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() <= 1e-14 * thang {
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

/// Tổ hợp kế tiếp theo thứ tự từ điển; false nếu hết.
pub(crate) fn to_hop_tiep(c: &mut [usize], m: usize) -> bool {
    let k = c.len();
    for i in (0..k).rev() {
        if c[i] < m - k + i {
            c[i] += 1;
            for j in i + 1..k {
                c[j] = c[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

/// Σ_{t=1..k} C(m, t) (bão hoà).
pub(crate) fn so_tap(m: usize, k: usize) -> usize {
    (1..=k.min(m)).fold(0usize, |s, t| s.saturating_add((0..t).fold(1usize, |c, i| c.saturating_mul(m - i) / (i + 1))))
}
