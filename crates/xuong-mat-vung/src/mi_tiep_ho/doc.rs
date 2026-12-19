//! Hệ số dốc qua mốc (MAT-5.2): nghịch đảo ma trận cơ sở và tổ hợp delta — tách từ `mi_tiep_ho`.

use crate::kieu::Vec3;

/// Hệ số DỐC qua mốc: hàm cơ sở g_a(x) = clamp(x / moc_a, 0, 1)^h — đúng kích hoạt của hình kích bằng (núm, moc_a)
/// lặp h lần (`tron::kich_hoat` là tích các dốc). Trả H[a][i]: hệ số của g_a = Σ_i H[a][i] · giá trị ở mốc i.
/// h = 1: hàm ghép là nội suy TUYẾN TÍNH TỪNG ĐOẠN qua (0, 0) và các mốc (giữa hai mốc kề = tổ hợp lồi của hai giá
/// trị mốc: không vọt, hệ số cỡ hiệu hai mốc). h = 2 (núm nhìn chéo, hai núm cùng mức) với hai mốc: vẫn là tổ hợp
/// lồi theo tham số đổi biến đơn điệu.
pub(super) fn he_doc(moc: &[f32], h: i32) -> Vec<Vec<f32>> {
    let n = moc.len();
    nghich((0..n).map(|i| (0..n).map(|a| f64::from((moc[i] / moc[a]).min(1.0)).powi(h)).collect()).collect())
}

/// Tổ hợp Σ_i he[i] · d[i].
pub(super) fn to_hop(he: &[f32], d: &[Vec<Vec3>]) -> Vec<Vec3> {
    let n = d.first().map_or(0, Vec::len);
    (0..n).map(|v| he.iter().zip(d).map(|(k, x)| x[v] * *k).sum()).collect()
}

/// Nghịch đảo ma trận vuông nhỏ (Gauss–Jordan f64 chọn trụ): kết quả [a][i] với m[i][a].
pub(super) fn nghich(g: Vec<Vec<f64>>) -> Vec<Vec<f32>> {
    let n = g.len();
    let mut m: Vec<Vec<f64>> = g.into_iter().enumerate().map(|(i, r)| r.into_iter().chain((0..n).map(|k| f64::from(u8::from(k == i)))).collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap_or(c);
        m.swap(c, p);
        let t = m[c][c];
        m[c].iter_mut().for_each(|v| *v /= t);
        for r in (0..n).filter(|&r| r != c) {
            let k = m[r][c];
            let hang = m[c].clone();
            m[r].iter_mut().zip(hang).for_each(|(v, h)| *v -= k * h);
        }
    }
    (0..n).map(|a| (0..n).map(|i| m[a][n + i] as f32).collect()).collect()
}
