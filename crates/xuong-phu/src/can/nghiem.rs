//! Giải K của một ô bảng: đa thức bậc ba thể tích theo K, nghiệm thực gần 0 nhất (`_k_can` của Python).

use glam::DVec3;

/// K gần 0 nhất trong [−k_tran, k_tran] để tổng det trên `tam` (gốc ở tâm khớp) về lại `v_nghi`; không có nghiệm
/// trong khoảng → chạm trần theo phía cần (thừa → −k_tran, thiếu → +k_tran) (`_k_can`, một khung).
pub(super) fn k_can(x0: &[DVec3], u: &[DVec3], tam: &[[u32; 3]], tk: DVec3, v_nghi: f64, dau: f64, k_tran: f64) -> f64 {
    let mut h = [0.0f64; 4];
    for t in tam {
        let [a, b, c] = t.map(|i| x0[i as usize] - tk);
        let [da, db, dc] = t.map(|i| u[i as usize]);
        let d = |p: DVec3, q: DVec3, r: DVec3| p.dot(q.cross(r));
        h[0] += d(a, b, c);
        h[1] += d(da, b, c) + d(a, db, c) + d(a, b, dc);
        h[2] += d(da, db, c) + d(da, b, dc) + d(a, db, dc);
        h[3] += d(da, db, dc);
    }
    h[0] -= v_nghi;
    let h = h.map(|x| x * dau);
    nghiem_gan_0(h, k_tran).unwrap_or(if h[0] > 0.0 { -k_tran } else { k_tran })
}

/// Nghiệm thực gần 0 nhất của h0 + h1·x + h2·x² + h3·x³ trong [−l, l] (chia khúc đơn điệu rồi chia đôi).
pub fn nghiem_gan_0(h: [f64; 4], l: f64) -> Option<f64> {
    let [h0, h1, h2, h3] = h;
    if h1.abs() + h2.abs() + h3.abs() == 0.0 {
        return None;
    }
    let p = |x: f64| ((h3 * x + h2) * x + h1) * x + h0;
    let mut moc = vec![-l, l];
    if h3 != 0.0 {
        let disc = 4.0 * h2 * h2 - 12.0 * h3 * h1;
        if disc >= 0.0 {
            moc.extend([(-2.0 * h2 + disc.sqrt()) / (6.0 * h3), (-2.0 * h2 - disc.sqrt()) / (6.0 * h3)]);
        }
    } else if h2 != 0.0 {
        moc.push(-h1 / (2.0 * h2));
    }
    moc.retain(|x| x.abs() <= l);
    moc.sort_by(f64::total_cmp);
    let mut nghiem = Vec::new();
    for w in moc.windows(2) {
        let (mut lo, mut hi) = (w[0], w[1]);
        let (plo, phi) = (p(lo), p(hi));
        if plo == 0.0 {
            nghiem.push(lo);
        } else if phi != 0.0 && (plo < 0.0) != (phi < 0.0) {
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if (p(mid) < 0.0) == (plo < 0.0) { lo = mid } else { hi = mid }
            }
            nghiem.push(0.5 * (lo + hi));
        }
    }
    if p(l) == 0.0 {
        nghiem.push(l);
    }
    nghiem.into_iter().min_by(|a, b| a.abs().total_cmp(&b.abs()))
}
