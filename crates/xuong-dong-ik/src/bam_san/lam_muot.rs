//! Làm mượt phần sửa của bám sàn: độ dời ngang chỉ đặt ở khung chạm; khung còn lại nối bằng spline Hermite
//! bậc 3 khớp CẢ giá trị lẫn vận tốc ở biên khoảng chạm (C1 — không gãy vận tốc nên không gai gia tốc), hoặc tắt
//! dần về 0 (vận tốc 0) trong `b` khung. Độ nâng chống chìm được "giãn" bằng max có trọng số nên không khung nào
//! bị nâng ÍT hơn mức cần.

use crate::kieu::V3;

/// Trọng số tắt dần ở khoảng cách `d` khung (d = 0 → 1, d ≥ b + 1 → 0), mượt bậc 3.
pub(crate) fn tat_dan(d: usize, b: usize) -> f64 {
    let s = (1.0 - d as f64 / (b + 1) as f64).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// Lấy ô `j` (vòng nếu lặp; ngoài clip → None).
fn o(v: &[Option<V3>], j: isize, lap: bool) -> Option<V3> {
    let n = v.len() as isize;
    if lap {
        v[j.rem_euclid(n) as usize]
    } else if (0..n).contains(&j) {
        v[j as usize]
    } else {
        None
    }
}

/// Biên khoảng chạm gần nhất về phía `buoc` (±1): (khoảng cách, giá trị, vận tốc theo chiều khung tăng —
/// sai phân một phía bên trong khoảng chạm, 0 nếu khoảng chỉ 1 khung).
fn bien(v: &[Option<V3>], i: usize, buoc: isize, lap: bool) -> Option<(usize, V3, V3)> {
    let n = v.len() as isize;
    for d in 1..n {
        let j = i as isize + buoc * d;
        if !lap && !(0..n).contains(&j) {
            return None;
        }
        if let Some(x) = o(v, j, lap) {
            let trong = o(v, j + buoc, lap).map_or(V3::ZERO, |y| (y - x) * buoc as f64);
            return Some((d as usize, x, trong));
        }
    }
    None
}

/// Hermite bậc 3 trên [0, 1]: giá trị p0, p1 và vận tốc (theo t) m0, m1.
fn hermite(p0: V3, m0: V3, p1: V3, m1: V3, t: f64) -> V3 {
    let (t2, t3) = (t * t, t * t * t);
    p0 * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + p1 * (-2.0 * t3 + 3.0 * t2) + m1 * (t3 - t2)
}

/// Điền độ dời cho khung không chạm: hai khoảng chạm cách nhau ≤ max(`noi`, 2(b+1)) khung (vd. pha bay của một
/// bước) → Hermite suốt khoảng trống; còn lại → Hermite về 0 (vận tốc 0) trong `b` + 1 khung từ mỗi biên.
/// Không khung nào có giá trị → toàn 0.
pub(crate) fn dien_khoang_trong(v: &[Option<V3>], lap: bool, b: usize, noi: usize) -> Vec<V3> {
    let mo = (b + 1) as f64;
    (0..v.len())
        .map(|i| {
            if let Some(x) = v[i] {
                return x;
            }
            match (bien(v, i, -1, lap), bien(v, i, 1, lap)) {
                (Some((da, xa, ma)), Some((dc, xc, mc))) if da + dc <= noi.max(2 * (b + 1)) => {
                    let g = (da + dc) as f64;
                    hermite(xa, ma * g, xc, mc * g, da as f64 / g)
                }
                (a, c) => {
                    let truoc = a.filter(|x| x.0 <= b).map_or(V3::ZERO, |(d, x, m)| hermite(x, m * mo, V3::ZERO, V3::ZERO, d as f64 / mo));
                    let sau = c.filter(|x| x.0 <= b).map_or(V3::ZERO, |(d, x, m)| hermite(x, -m * mo, V3::ZERO, V3::ZERO, d as f64 / mo));
                    truoc + sau
                }
            }
        })
        .collect()
}

/// Giãn độ nâng: out[i] = max_j l[j] · tat_dan(|i − j|) (vòng nếu lặp) ⇒ out ≥ l, mượt quanh chỗ cần nâng.
pub(crate) fn gian_nang(l: &[f64], lap: bool, b: usize) -> Vec<f64> {
    let n = l.len() as isize;
    (0..n)
        .map(|i| {
            let mut m = 0.0f64;
            for d in -(b as isize)..=(b as isize) {
                let j = i + d;
                let j = if lap { j.rem_euclid(n) } else if j < 0 || j >= n { continue } else { j };
                m = m.max(l[j as usize] * tat_dan(d.unsigned_abs(), b));
            }
            m
        })
        .collect()
}
