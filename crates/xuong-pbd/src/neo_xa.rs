//! Neo tầm xa (Long Range Attachments — Kim, Chentanez, Müller 2012) cho đỉnh ghim CỨNG (gói sửa VAI-1.8).
//!
//! Vấn đề: vải treo vào vài đỉnh ghim dồn cả trọng lượng qua vài cạnh quanh đỉnh ghim; Gauss–Seidel với ít
//! vòng không truyền kịp lực → cạnh sát ghim giãn tới 50–100 % (đo: dải 20 cm treo 2 góc, 4 × 8: giãn max
//! 53 %, tb 1,1 %). Cách chuẩn: mỗi đỉnh tự do i có một ràng buộc MỘT PHÍA tới đỉnh ghim gần nhất p theo
//! khoảng cách TRẮC ĐỊA lúc nghỉ d (Dijkstra trên đồ thị cạnh kéo, trọng số l0 — luôn ≥ trắc địa thật nên
//! không giữ vải chặt hơn thật): nếu |x_i − đích_p| > d thì kéo x_i về mặt cầu bán kính d quanh đích_p.
//! Chỉ dời x_i (đỉnh ghim coi như khối lượng vô hạn); |x_i − đích_p| ≤ d không làm gì.
//!
//! Thứ tự XÁC ĐỊNH: hàng đợi ưu tiên khoá (khoảng cách f64, chỉ số đỉnh); hoà khoảng cách thì ghim có
//! chỉ số NHỎ hơn thắng; danh sách neo theo chỉ số đỉnh tăng dần.

use crate::kieu::{Ghim, RangBuocKeo, Vec3};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Một neo tầm xa: đỉnh `dinh` cách điểm đích của `ghim` (chỉ số trong mảng ghim) không quá `d` mét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeoXa {
    pub dinh: u32,
    pub ghim: u32,
    pub d: f32,
}

/// Dựng neo cho `so_dinh` đỉnh từ ràng buộc kéo `k` (đồ thị, trọng số l0) và các ghim CỨNG (mem = 0) trong `g`.
/// Đỉnh không nối được tới ghim nào, hoặc chính là đỉnh ghim cứng, không có neo.
pub fn dung_neo_xa(so_dinh: usize, k: &[RangBuocKeo], g: &[Ghim]) -> Vec<NeoXa> {
    let (kc, nguon) = trac_dia(so_dinh, k, g);
    (0..so_dinh)
        .filter(|&i| kc[i] > 0.0 && kc[i].is_finite())
        .map(|i| NeoXa { dinh: i as u32, ghim: nguon[i], d: kc[i] as f32 })
        .collect()
}

/// CSR kề của đồ thị cạnh kéo hợp lệ: (offset, (đỉnh kề, l0)); thứ tự theo k (xác định).
pub(crate) fn csr(so_dinh: usize, k: &[RangBuocKeo]) -> (Vec<usize>, Vec<(u32, f64)>) {
    let hop_le = |r: &RangBuocKeo| (r.a as usize) < so_dinh && (r.b as usize) < so_dinh && r.l0.is_finite() && r.l0 >= 0.0;
    let mut dau = vec![0usize; so_dinh + 1];
    for r in k.iter().filter(|r| hop_le(r)) {
        dau[r.a as usize + 1] += 1;
        dau[r.b as usize + 1] += 1;
    }
    for i in 0..so_dinh {
        dau[i + 1] += dau[i];
    }
    let mut ke = vec![(0u32, 0.0f64); dau[so_dinh]];
    let mut con = dau.clone();
    for r in k.iter().filter(|r| hop_le(r)) {
        ke[con[r.a as usize]] = (r.b, r.l0 as f64);
        con[r.a as usize] += 1;
        ke[con[r.b as usize]] = (r.a, r.l0 as f64);
        con[r.b as usize] += 1;
    }
    (dau, ke)
}

/// Khoảng cách trắc địa lúc nghỉ (Dijkstra, trọng số l0) từ mỗi đỉnh tới ghim CỨNG gần nhất và chỉ số ghim
/// đó. Đỉnh ghim cứng: 0; đỉnh không nối tới ghim nào: ∞, chỉ số u32::MAX.
pub fn trac_dia(so_dinh: usize, k: &[RangBuocKeo], g: &[Ghim]) -> (Vec<f64>, Vec<u32>) {
    let (dau, ke) = csr(so_dinh, k);
    let mut kc = vec![f64::INFINITY; so_dinh];
    let mut nguon = vec![u32::MAX; so_dinh];
    let mut ghim_cung = vec![false; so_dinh];
    let mut hang: BinaryHeap<Reverse<(u64, u32, u32)>> = BinaryHeap::new();
    for (j, r) in g.iter().enumerate().filter(|(_, r)| r.mem == 0.0) {
        let i = r.dinh as usize;
        if i < so_dinh && !ghim_cung[i] {
            ghim_cung[i] = true;
            kc[i] = 0.0;
            nguon[i] = j as u32;
            hang.push(Reverse((0f64.to_bits(), j as u32, i as u32)));
        }
    }
    // Khoá (bit của f64 ≥ 0 — đơn điệu, chỉ số ghim, đỉnh): hoà khoảng cách → ghim chỉ số nhỏ trước.
    while let Some(Reverse((kb, j, i))) = hang.pop() {
        let (d, i) = (f64::from_bits(kb), i as usize);
        if d > kc[i] || (d == kc[i] && j != nguon[i]) {
            continue;
        }
        for &(q, l) in &ke[dau[i]..dau[i + 1]] {
            let (q, nd) = (q as usize, d + l);
            if nd < kc[q] || (nd == kc[q] && j < nguon[q]) {
                kc[q] = nd;
                nguon[q] = j;
                hang.push(Reverse((nd.to_bits(), j, q as u32)));
            }
        }
    }
    (kc, nguon)
}

/// Giải một neo tại chỗ (một phía, chỉ dời đỉnh tự do w > 0). Trả `false` nếu chỉ số sai/không hữu hạn.
pub fn giai_neo_xa(x: &mut [Vec3], w: &[f32], n: &NeoXa, g: &[Ghim]) -> bool {
    let (i, j) = (n.dinh as usize, n.ghim as usize);
    let (Some(&wi), Some(r)) = (w.get(i), g.get(j)) else { return false };
    if i >= x.len() || !r.dich.is_finite() {
        return false;
    }
    if wi == 0.0 {
        return true;
    }
    let d = x[i] - r.dich;
    let l = d.length();
    if !l.is_finite() {
        return false;
    }
    if l > n.d {
        x[i] = r.dich + d * (n.d / l);
    }
    true
}
