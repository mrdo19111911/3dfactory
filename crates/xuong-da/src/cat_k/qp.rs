//! Chọn tập giữ + khớp lại trọng số cho MỘT hàng (m > k xương). Mỗi nguồn chuyển động g cho sai lệch LBS bậc hai
//! E_g(x) = (x − w)ᵀ Q_g (x − w) (`mau.rs`). Cực tiểu max_g E_g (không để nguồn nào lệch lớn) với x ≥ 0, Σx = 1,
//! ≤ k xương khác 0, bằng lặp trọng số nhân (`VONG` vòng): Q = Σ λ_g Q_g, λ_g ← λ_g·E_g/Σλ_hE_h; giữ x có max_g
//! E_g nhỏ nhất qua các vòng. Q tổ hợp cộng `CHINH_QUY`·tr(Q)/m·I (nghiêng nhẹ về trọng số cũ, giải được khi hai
//! xương chuyển động trùng nhau).
//! Mỗi vòng giải ĐÚNG bài toán bậc hai trên đơn hình với giá ≤ k: duyệt mọi tập con T (1 ≤ |T| ≤ k), giải KKT có
//! ràng buộc Σ = 1 trên T; nghiệm không âm là điểm hợp lệ; nghiệm tốt nhất trên mọi T = nghiệm tối ưu (nó có giá T
//! nào đó, và trên giá đó là nghiệm KKT đẳng thức). Hoà → tập đứng trước (thứ tự duyệt cố định) → tất định.

mod tap;
use tap::{giai_hang, Bo};

/// Hệ số chính quy (tỉ lệ vết Q).
const CHINH_QUY: f64 = 1e-6;
/// Số vòng lặp trọng số nhân.
const VONG: usize = 40;

/// E(x) = (x − w)ᵀ Q (x − w); `q` phẳng m × m, `d` = bộ đệm m số.
fn sai(q: &[f64], x: &[f64], ws: &[f64], d: &mut [f64]) -> f64 {
    let m = d.len();
    for ((o, a), b) in d.iter_mut().zip(x).zip(ws) {
        *o = a - b;
    }
    (0..m).map(|i| d[i] * (0..m).map(|j| q[i * m + j] * d[j]).sum::<f64>()).sum()
}

/// Nghiệm minimax (xem đầu file): (trọng số mới theo vị trí trong hàng, max_g E_g). `qs` = các Q_g phẳng nối tiếp
/// (mỗi cái m × m, `so_q` cái); `so_q` = 0 → giữ k nặng nhất.
pub(crate) fn minimax(qs: &[f64], so_q: usize, ws: &[f64], k: usize, duoc: &[usize]) -> (Vec<f64>, f64) {
    let m = ws.len();
    let mm = m * m;
    let mut lam = vec![1.0f64; so_q];
    let mut tot: (Vec<f64>, f64) = ((0..m).map(|t| if t < k { ws[t] } else { 0.0 }).collect(), f64::INFINITY);
    let mut q = vec![0.0f64; mm];
    let mut dem = vec![0.0f64; m];
    let mut bo = Bo::moi(m, k);
    for _ in 0..VONG {
        q.iter_mut().for_each(|v| *v = 0.0);
        for (l, qg) in lam.iter().zip(qs.chunks_exact(mm.max(1))) {
            for (a, b) in q.iter_mut().zip(qg) {
                *a += l * b;
            }
        }
        let vet = (0..m).map(|i| q[i * m + i]).sum::<f64>() / m.max(1) as f64;
        for i in 0..m {
            q[i * m + i] += CHINH_QUY * vet + 1e-12;
        }
        let (x, gia) = giai_hang(&q, ws, k, duoc, &mut bo);
        if !gia.is_finite() {
            break;
        }
        let e: Vec<f64> = qs.chunks_exact(mm.max(1)).take(so_q).map(|qg| sai(qg, &x, ws, &mut dem).max(0.0)).collect();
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
