//! Khoảng cách trắc địa xấp xỉ + mặt nạ Gauss (MAT-2.1).
//! Thuật toán: Dijkstra trên cạnh, cộng bước "nới qua mặt" kiểu fast-marching (`trac_dia_quat`): khi đỉnh i
//! chốt, đỉnh kề k được cập nhật từ nguồn ảo của cặp đỉnh đã chốt trong tam giác (i, m, k) đã mở phẳng; nếu
//! góc tại k tù thì mở thêm các tam giác quanh i (Kimmel–Sethian). Nhờ vậy đường đi cắt chéo qua tam giác
//! thay vì chạy dích dắc theo cạnh.
//! Đa nguồn: lan riêng từng nguồn rồi lấy nhỏ nhất (ghép mặt sóng của hai nguồn khác nhau thành một nguồn ảo
//! cho khoảng cách hụt; chỉ cấm ghép thì ranh giới hai vùng lại chạy theo cạnh và thừa). Lần lan của mỗi
//! nguồn chỉ đi quá vùng của nó một dải `DAI_CANH` cạnh nên tổng chi phí cỡ một lần lan toàn lưới cộng các dải.
//! Tam giác được suy ra từ kề CSR (k và m cùng kề i và kề nhau), nên chữ ký chỉ cần `Ke`.

use crate::kieu::{Ke, MatNa, Vec3};
use crate::trac_dia_quat::cap_nhat;
use crate::trac_dia_trang::TrangThai;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Dải giữ thêm ngoài vùng của mỗi nguồn, đo bằng độ dôi d − b (b = khoảng cách nhỏ nhất nguồn khác đã có)
/// theo số cạnh dài nhất quanh đỉnh. Đi thẳng ra xa ranh giới mỗi vòng đỉnh làm d − b tăng ~2 cạnh, nên 4 cạnh
/// ≈ 2 vòng: đủ chỗ cho điểm tựa mở phẳng (cặp đỉnh, quạt quanh i) của các đỉnh trong vùng và điểm tựa của
/// chính các điểm tựa đó. Đa nguồn KHÔNG trùng hẳn min các lần đơn nguồn: người kiểm MAT-2.1 vòng 3 đo trên
/// cube-sphere 15 002 đỉnh chéo cùng chiều |đa − min đơn|/min tới 1,9e-2 với 2 nguồn (3 nguồn 1,5e-2, 4 nguồn
/// 9,8e-3; ≥ 5 nguồn ≤ 5e-5, nhưng cube 9 602 đỉnh 5 nguồn 1,3e-2) — đa nguồn có thể LỚN hơn min đơn ~1–2 %,
/// vẫn trong sai số so cung lớn (≤ 1,43 %). Nguyên nhân: dải 4 cạnh đôi khi vẫn cắt lần lan quá sát. (Bản đo cũ
/// của tác giả, 3–8 nguồn × 120 lần, chỉ thấy ≤ 2e-6 nên đã ghi sai.) Dải 3 cạnh → ~1e-2 thường xuyên; vòng 2
/// cắt hẳn ở 1,5 cạnh → 3,6 %. Đo chuỗi cha liên tiếp ngoài vùng thì sai: chuỗi chạy dọc ranh giới dài ra mà
/// không hề rời xa ranh giới (thử tới 25 bước vẫn lệch 2,6 %).
pub const DAI_CANH: f64 = 4.0;
/// Phần dôi tương đối thêm cho sai số rời rạc (~1–2 %) của cả hai nguồn.
pub const DAI_TUONG_DOI: f64 = 0.01;

/// Khoảng cách từ tập `nguon` tới mọi đỉnh (mét); đỉnh xa hơn `gioi_han` (hoặc không tới được) = ∞.
/// Dừng sớm khi mặt sóng vượt `gioi_han` nên chi phí tỉ lệ với vùng thật sự được phủ.
pub fn khoang_cach(dinh: &[Vec3], ke: &Ke, nguon: &[u32], gioi_han: f32) -> Vec<f32> {
    let n = dinh.len().min(ke.so_dinh());
    let gh = gioi_han as f64;
    let mut tot = vec![f64::INFINITY; dinh.len()];
    let mut tt = TrangThai::moi(dinh.len());
    // Cận trên rẻ (Dijkstra theo cạnh, đa nguồn) để lần lan đầu đã biết vùng nào chắc chắn thuộc nguồn khác;
    // thiếu nó tổng chi phí ~ H(số nguồn) lần lan toàn lưới (30 nguồn: 42 ms thay vì ~15 ms).
    let nhieu = nguon.len() > 1;
    let chan = if nhieu { can_tren(dinh, ke, n, nguon, gh) } else { vec![(f64::INFINITY, u32::MAX); dinh.len()] };
    let dai: Vec<f64> = if nhieu { (0..dinh.len()).map(|i| if i < n { DAI_CANH * canh_dai_nhat(dinh, ke, n, i) } else { 0.0 }).collect() } else { Vec::new() };
    for &s in nguon {
        if (s as usize) < n && tot[s as usize] > 0.0 {
            lan(dinh, ke, n, s, gh, &mut tt, Ranh { tot: &mut tot, chan: &chan, dai: &dai });
        }
    }
    tot.iter().map(|&d| if d <= gh { d as f32 } else { f32::INFINITY }).collect()
}

/// Ranh giới giữa các nguồn: min đã có (`tot`), cận trên theo cạnh kèm nguồn (`chan`), dải giữ thêm (`dai`).
struct Ranh<'a> {
    tot: &'a mut [f64],
    chan: &'a [(f64, u32)],
    dai: &'a [f64],
}

impl Ranh<'_> {
    /// Đỉnh `i` ở khoảng cách `d` từ nguồn `s` đã nằm ngoài dải giữ thêm (nguồn khác gần hơn hẳn).
    fn ngoai(&self, s: u32, i: usize, d: f64) -> bool {
        let (cd, cs) = self.chan[i];
        let b = if cs != s { self.tot[i].min(cd) } else { self.tot[i] };
        d > b * (1.0 + DAI_TUONG_DOI) && d > b + self.dai.get(i).copied().unwrap_or(0.0)
    }
}

/// Lan từ một nguồn `s`, ghi min vào `r.tot`. `tt` được dọn lại (chỉ các đỉnh đã chạm) trước khi lan.
fn lan(dinh: &[Vec3], ke: &Ke, n: usize, s: u32, gh: f64, tt: &mut TrangThai, r: Ranh) {
    tt.don();
    tt.dat(s as usize, 0.0, Vec3::ZERO);
    // f64 không âm: so sánh bit u64 giữ đúng thứ tự.
    let mut dong = BinaryHeap::new();
    dong.push(Reverse((0u64, s)));
    while let Some(Reverse((bit, i))) = dong.pop() {
        let (d, iu) = (f64::from_bits(bit), i as usize);
        if tt.xong[iu] || d > tt.kc[iu] {
            continue;
        }
        if d > gh {
            break;
        }
        if r.ngoai(s, iu, d) {
            continue;
        }
        tt.xong[iu] = true;
        r.tot[iu] = r.tot[iu].min(d);
        for &k in ke.hang(iu) {
            let ku = k as usize;
            // k chốt sau i nên d_k ≥ d: nếu d đã ngoài dải ở k thì k chắc chắn bị bỏ, khỏi tính.
            if ku >= n || tt.xong[ku] || r.ngoai(s, ku, d) {
                continue;
            }
            let (nd, nh) = cap_nhat(dinh, ke, tt, n, iu, ku);
            if nd < tt.kc[ku] {
                tt.dat(ku, nd, nh);
                dong.push(Reverse((nd.to_bits(), k)));
            }
        }
    }
}

/// Dijkstra đa nguồn thuần theo cạnh (cận trên của trắc địa), dừng ở gh; ngoài = ∞.
fn can_tren(dinh: &[Vec3], ke: &Ke, n: usize, nguon: &[u32], gh: f64) -> Vec<(f64, u32)> {
    let mut kc = vec![(f64::INFINITY, u32::MAX); dinh.len()];
    let mut dong = BinaryHeap::new();
    for &s in nguon.iter().filter(|&&s| (s as usize) < n) {
        kc[s as usize] = (0.0, s);
        dong.push(Reverse((0u64, s)));
    }
    while let Some(Reverse((bit, i))) = dong.pop() {
        let (d, iu) = (f64::from_bits(bit), i as usize);
        if d > kc[iu].0 || d > gh {
            continue;
        }
        for &k in ke.hang(iu).iter().filter(|&&k| (k as usize) < n) {
            let nd = d + dinh[iu].distance(dinh[k as usize]) as f64;
            if nd < kc[k as usize].0 {
                kc[k as usize] = (nd, kc[iu].1);
                dong.push(Reverse((nd.to_bits(), k)));
            }
        }
    }
    kc
}

/// Cạnh dài nhất quanh đỉnh `i` (đơn vị của dải giữ thêm ngoài vùng).
fn canh_dai_nhat(dinh: &[Vec3], ke: &Ke, n: usize, i: usize) -> f64 {
    let p = dinh[i];
    ke.hang(i).iter().filter(|&&k| (k as usize) < n).map(|&k| p.distance(dinh[k as usize]) as f64).fold(0.0, f64::max)
}

/// Mặt nạ Gauss exp(−d²/2σ²) cho các đỉnh có d hữu hạn và trọng số ≥ `cat`; đỉnh ngoài mặt nạ = 0 đúng.
/// σ ≤ 0: chỉ các đỉnh nguồn (d = 0) có trọng số 1.
pub fn mat_na_gauss(kc: &[f32], sigma: f32, cat: f32) -> MatNa {
    let mut m = MatNa::default();
    for (i, &d) in kc.iter().enumerate() {
        if !d.is_finite() {
            continue;
        }
        let w = if sigma > 0.0 { (-d * d / (2.0 * sigma * sigma)).exp() } else if d == 0.0 { 1.0 } else { 0.0 };
        if w >= cat && w > 0.0 {
            m.chi_so.push(i as u32);
            m.trong_so.push(w);
        }
    }
    m
}

/// Bán kính nơi Gauss σ rơi xuống `cat` (∈ (0, 1)): σ·√(−2 ln cat). Dùng làm `gioi_han` để dừng sớm.
pub fn ban_kinh_cat(sigma: f32, cat: f32) -> f32 {
    if cat <= 0.0 {
        return f32::INFINITY;
    }
    sigma.max(0.0) * (-2.0 * cat.min(1.0).ln()).max(0.0).sqrt()
}

/// Gộp: trắc địa có dừng sớm đúng bán kính cắt + mặt nạ Gauss.
pub fn mat_na_trac_dia(dinh: &[Vec3], ke: &Ke, nguon: &[u32], sigma: f32, cat: f32) -> MatNa {
    let kc = khoang_cach(dinh, ke, nguon, ban_kinh_cat(sigma, cat) * 1.0001);
    mat_na_gauss(&kc, sigma, cat)
}

#[cfg(test)]
#[path = "trac_dia_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "trac_dia_thu_do.rs"]
mod thu_do;

#[cfg(test)]
#[path = "trac_dia_thu_da.rs"]
mod thu_da;
