//! Khoảng cách trắc địa lúc nghỉ tới ghim cứng gần nhất, có bước "nới qua mặt" kiểu fast-marching (gói sửa
//! VAI-3.5). Dijkstra thuần trên cạnh (`neo_xa::trac_dia`) đi đường ZIGZAG trên lưới không đều → khoảng cách
//! lớn hơn thật 5–15 % → neo tầm xa lỏng đúng chừng ấy và vải proxy võng/giãn tới 20 %+ dù lưới đều chỉ ~1 %.
//!
//! Thuật toán: Dijkstra như cũ (trọng số l0); khi đỉnh i chốt, với mỗi tam giác (i, j, m) có j đã chốt CÙNG
//! nguồn ghim và m chưa chốt: trải phẳng tam giác từ ba độ dài nghỉ (định lý cos), dựng NGUỒN ẢO cách i, j
//! đúng d_i, d_j (`cap_nhat_tam`) → khoảng cách thẳng trong mặt trải phẳng. Trên mặt khai triển được (váy nón,
//! ống, tấm) kết quả đúng (lệch so với dây cung < 0,1 %; nội suy tuyến tính kiểu fast-marching lệch 2–19 %
//! gần nguồn điểm). Luôn ≤ Dijkstra cạnh. Chỉ ghép hai đỉnh cùng nguồn → neo luôn đo tới ĐÚNG ghim của nó.
//! Tam giác lấy từ ràng buộc uốn (mỗi cặp kề cho hai tam giác) — tam giác không có cạnh trong nào bị bỏ qua
//! (chỉ mất phần nới qua mặt). Xác định: hàng đợi khoá (bit f64, chỉ số ghim, đỉnh) như `neo_xa`.

use crate::kieu::{Ghim, RangBuocKeo, RangBuocUon};
use crate::neo_xa::{csr, NeoXa};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Độ dài nghỉ cạnh a–b từ CSR kề (None nếu không có cạnh).
fn dai(dau: &[usize], ke: &[(u32, f64)], a: u32, b: u32) -> Option<f64> {
    ke[dau[a as usize]..dau[a as usize + 1]].iter().find(|e| e.0 == b).map(|e| e.1)
}

/// Khoảng cách tới m qua cạnh a–b theo NGUỒN ẢO (Novotni–Klein): trải phẳng a = (0, 0), b = (c, 0),
/// m = (x, h > 0) từ ba độ dài nghỉ; nguồn ảo S ở phía đối diện m, cách a đúng da và b đúng db; nếu đoạn S→m
/// cắt cạnh a–b thì ứng viên = |m − S| (đúng tuyệt đối trên mặt khai triển được — nón, trụ, tấm). Không thì
/// (hoặc số liệu mâu thuẫn) lùi về hai đường cạnh min(da + lam, db + lbm).
pub fn cap_nhat_tam(da: f64, db: f64, c: f64, lam: f64, lbm: f64) -> f64 {
    let ben = (da + lam).min(db + lbm);
    if !(c > 0.0) {
        return ben;
    }
    let x = (lam * lam - lbm * lbm + c * c) / (2.0 * c);
    let h = (lam * lam - x * x).max(0.0).sqrt();
    let sx = (da * da - db * db + c * c) / (2.0 * c);
    let sy2 = da * da - sx * sx;
    if !(sy2 >= 0.0) || !(h > 0.0) {
        return ben;
    }
    let sy = -sy2.sqrt();
    // Giao của S→m với trục y = 0.
    let t = sx + (x - sx) * (-sy) / (h - sy);
    if !(0.0..=c).contains(&t) {
        return ben;
    }
    (((x - sx) * (x - sx) + (h - sy) * (h - sy)).sqrt()).min(ben)
}

/// Tam giác theo đỉnh (CSR): offset + danh sách (hai đỉnh còn lại).
fn tam_theo_dinh(so_dinh: usize, u: &[RangBuocUon]) -> (Vec<usize>, Vec<[u32; 2]>) {
    let hop = |p: &[u32; 4]| p.iter().all(|&i| (i as usize) < so_dinh);
    let tam = || u.iter().filter(|r| hop(&r.p)).flat_map(|r| [[r.p[0], r.p[1], r.p[2]], [r.p[1], r.p[0], r.p[3]]]);
    let mut dau = vec![0usize; so_dinh + 1];
    tam().for_each(|t| t.iter().for_each(|&i| dau[i as usize + 1] += 1));
    (0..so_dinh).for_each(|i| dau[i + 1] += dau[i]);
    let mut ds = vec![[0u32; 2]; dau[so_dinh]];
    let mut con = dau.clone();
    for t in tam() {
        for k in 0..3 {
            let i = t[k] as usize;
            ds[con[i]] = [t[(k + 1) % 3], t[(k + 2) % 3]];
            con[i] += 1;
        }
    }
    (dau, ds)
}

type Hang = BinaryHeap<Reverse<(u64, u32, u32)>>;

/// Hạ khoảng cách của q về nd (nguồn j) nếu tốt hơn (hoà → ghim chỉ số nhỏ).
fn dat(kc: &mut [f64], nguon: &mut [u32], hang: &mut Hang, q: usize, nd: f64, j: u32) {
    if nd < kc[q] || (nd == kc[q] && j < nguon[q]) {
        (kc[q], nguon[q]) = (nd, j);
        hang.push(Reverse((nd.to_bits(), j, q as u32)));
    }
}

/// (khoảng cách, chỉ số ghim nguồn) của mỗi đỉnh tới ghim CỨNG gần nhất (xem đầu file). Đỉnh ghim: 0;
/// không nối tới ghim: ∞ / u32::MAX.
pub fn trac_dia_mat(so_dinh: usize, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim]) -> (Vec<f64>, Vec<u32>) {
    let (dau, ke) = csr(so_dinh, k);
    let (dt, tam) = tam_theo_dinh(so_dinh, u);
    let mut kc = vec![f64::INFINITY; so_dinh];
    let mut nguon = vec![u32::MAX; so_dinh];
    let mut xong = vec![false; so_dinh];
    let mut hang: Hang = BinaryHeap::new();
    for (j, r) in g.iter().enumerate().filter(|(_, r)| r.mem == 0.0) {
        let i = r.dinh as usize;
        if i < so_dinh && nguon[i] == u32::MAX {
            (kc[i], nguon[i]) = (0.0, j as u32);
            hang.push(Reverse((0f64.to_bits(), j as u32, i as u32)));
        }
    }
    while let Some(Reverse((kb, j, i))) = hang.pop() {
        let (d, i) = (f64::from_bits(kb), i as usize);
        if xong[i] || d > kc[i] || j != nguon[i] {
            continue;
        }
        xong[i] = true;
        for &(q, l) in &ke[dau[i]..dau[i + 1]] {
            if !xong[q as usize] {
                dat(&mut kc, &mut nguon, &mut hang, q as usize, d + l, j);
            }
        }
        for &[a, b] in &tam[dt[i]..dt[i + 1]] {
            for (p, m) in [(a, b), (b, a)] {
                let (p, m) = (p as usize, m as usize);
                if !xong[p] || xong[m] || nguon[p] != j {
                    continue;
                }
                let canh = (dai(&dau, &ke, i as u32, p as u32), dai(&dau, &ke, i as u32, m as u32), dai(&dau, &ke, p as u32, m as u32));
                if let (Some(c), Some(lim), Some(lpm)) = canh {
                    let nd = cap_nhat_tam(d, kc[p], c, lim, lpm);
                    dat(&mut kc, &mut nguon, &mut hang, m, nd, j);
                }
            }
        }
    }
    (kc, nguon)
}

/// Neo tầm xa như `neo_xa::dung_neo_xa` nhưng khoảng cách theo `trac_dia_mat`.
pub fn neo_tu_kc(kc: &[f64], nguon: &[u32]) -> Vec<NeoXa> {
    (0..kc.len())
        .filter(|&i| kc[i] > 0.0 && kc[i].is_finite())
        .map(|i| NeoXa { dinh: i as u32, ghim: nguon[i], d: kc[i] as f32 })
        .collect()
}
