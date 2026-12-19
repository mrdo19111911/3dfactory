//! Tách cạnh dài của proxy (VAI-3.2): gộp cạnh không bao giờ làm ngắn cạnh đã dài sẵn của lưới gốc (quạt nắp
//! ống: nan dài, vành ngắn; quạt Delaunay nên lật cạnh không giúp). Tách cạnh > `l_max` tại trung điểm (dài
//! trước, hoà → chỉ số), chia đôi 1–2 tam giác kề, trong ngân sách đỉnh còn lại; rồi `lam_deu` lật/làm trơn
//! thành tam giác đều. Đỉnh mới trên cạnh biên là đỉnh biên (không phải góc). Xác định từng bit.

use crate::ke_tam::ke_canh;
use crate::kieu::Vec3;

/// Tách tối đa `ngan_sach` cạnh dài hơn `l_max`, mỗi lượt mỗi tam giác bị tách tối đa một lần; lặp tới khi
/// không còn cạnh dài hoặc hết ngân sách. Trả số đỉnh đã thêm.
pub fn tach_canh_dai(p: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>, goc: &mut Vec<bool>, l_max: f32, ngan_sach: usize) -> usize {
    let mut them = 0;
    while them < ngan_sach {
        let ke = ke_canh(tam);
        // (độ dài giảm dần, tam giác, cạnh k) — mỗi cạnh trong lấy một lần (từ tam giác chỉ số nhỏ hơn).
        let mut ds: Vec<(u32, u32, u8)> = Vec::new();
        for (ti, t) in tam.iter().enumerate() {
            for k in 0..3 {
                let l = (p[t[(k + 1) % 3] as usize] - p[t[k] as usize]).length();
                let tk = ke[ti][k];
                if l > l_max && (tk == u32::MAX || tk as usize > ti) {
                    ds.push((u32::MAX - l.to_bits(), ti as u32, k as u8));
                }
            }
        }
        if ds.is_empty() {
            break;
        }
        ds.sort_unstable();
        let mut cham = vec![false; tam.len()];
        let so_cu = them;
        for &(_, t0, k) in &ds {
            let (t0, k) = (t0 as usize, k as usize);
            let t1 = ke[t0][k];
            if them >= ngan_sach || cham[t0] || (t1 != u32::MAX && cham[t1 as usize]) {
                continue;
            }
            let (a, b) = (tam[t0][k], tam[t0][(k + 1) % 3]);
            let m = p.len() as u32;
            p.push((p[a as usize] + p[b as usize]) * 0.5);
            goc.push(false);
            them += 1;
            for t in [Some(t0), (t1 != u32::MAX).then_some(t1 as usize)].into_iter().flatten() {
                let x = tam[t];
                // Cạnh (a, b) hay (b, a) trong t: thay đầu cạnh bằng m ở hai nửa, giữ hướng.
                let j = (0..3).find(|&j| (x[j] == a && x[(j + 1) % 3] == b) || (x[j] == b && x[(j + 1) % 3] == a)).unwrap();
                let (u, v, w) = (x[j], x[(j + 1) % 3], x[(j + 2) % 3]);
                tam[t] = [u, m, w];
                tam.push([m, v, w]);
                cham[t] = true;
            }
        }
        if them == so_cu {
            break;
        }
    }
    them
}
