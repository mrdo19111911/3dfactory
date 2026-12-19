//! Chân tóc + độ sâu DỌC SỢI — mục TOC-3.2.
//!
//! Định nghĩa: độ sâu của đỉnh = độ dài cung dọc "sợi" đi qua nó, tính từ đường chân (mọi đỉnh chân = 0).
//! Sợi = đường song song với hai mép bên của dải (trường hướng e). Chia đốt xương/trọng số da theo vị trí
//! dọc sợi: không phụ thuộc hướng đường chéo, chân xiên vẫn = 0, dải uốn trong mặt phẳng không bị "đi tắt".
//! Thuật toán (không giải hệ, O(n log n)):
//! 1. d0 = Dijkstra theo cạnh từ tập chân (chỉ để định hướng/thứ tự và làm giá trị dự phòng).
//! 2. Trường hướng e (`do_sau_soi`): tiếp tuyến cạnh biên KHÔNG phải chân nối hai LỚP BFS liền nhau tính
//!    từ chân (mép bên: lớp tăng 1; mép ngọn: cùng lớp → bỏ), hướng theo lớp tăng; lan vào trong bằng
//!    trung bình láng giềng (Jacobi). Lớp BFS là tô-pô nên không phụ thuộc hình học/đường chéo.
//! 3. Vận chuyển ngược dòng: từ đỉnh v bắn tia −e trong vòng tam giác quanh v, cắt cạnh đối [a, b] tại λ
//!    → d(v) = (1−λ)d(a) + λd(b) + |v − điểm cắt|; bắn lại theo hướng trung bình e(v), e(điểm cắt) (điểm
//!    giữa → bám sợi cong). Phụ thuộc là đồ thị tĩnh → giải theo thứ tự tô-pô (Kahn); chu trình → d0.
//! Tất định: không HashMap; hàng đợi khoá (bit f64, chỉ số). Không tới được → ∞; không bao giờ ra NaN.

use crate::kieu::LuoiToc;
use std::cmp::Reverse;
use crate::do_sau_soi::{truong_huong, van_chuyen};
use std::collections::{BinaryHeap, VecDeque};
use xuong_kieu::ke::ke_dinh;
use xuong_kieu::kieu::DVec3;


/// Đỉnh chân: `kc_da[i] ≤ nguong_chan`. Thành phần liên thông (theo cạnh tam giác) không có đỉnh nào đạt
/// ngưỡng → chân = mọi đỉnh có `kc_da ≤ min + 0,1 × cạnh trung bình của thành phần` (cả hàng gần da nhất,
/// không chỉ 1 đỉnh). Min không hữu hạn → các đỉnh bằng đúng min theo `total_cmp`. NaN không bao giờ là chân
/// (trừ thành phần toàn NaN).
pub fn tim_chan(t: &LuoiToc, kc_da: &[f32], nguong_chan: f32) -> Vec<bool> {
    let n = t.dinh.len();
    assert_eq!(kc_da.len(), n, "kc_da phải cùng độ dài số đỉnh");
    let mut chan: Vec<bool> = kc_da.iter().map(|&k| k <= nguong_chan).collect();
    let tp = thanh_phan(t, n);
    let so_tp = tp.iter().map(|&c| c as usize + 1).max().unwrap_or(0);
    let (mut co_chan, mut nho_nhat) = (vec![false; so_tp], vec![None::<f32>; so_tp]);
    let (mut tong_l, mut dem_l) = (vec![0f64; so_tp], vec![0u32; so_tp]);
    for i in 0..n {
        let c = tp[i] as usize;
        co_chan[c] |= chan[i];
        let k = kc_da[i];
        nho_nhat[c] = Some(match nho_nhat[c] {
            Some(m) if m.total_cmp(&k).is_le() => m,
            _ => k,
        });
    }
    for f in &t.tam {
        for k in 0..3 {
            let l = t.dinh[f[k] as usize].distance(t.dinh[f[(k + 1) % 3] as usize]) as f64;
            if l.is_finite() {
                tong_l[tp[f[k] as usize] as usize] += l;
                dem_l[tp[f[k] as usize] as usize] += 1;
            }
        }
    }
    for i in 0..n {
        let c = tp[i] as usize;
        if co_chan[c] {
            continue;
        }
        let dung_sai = if dem_l[c] > 0 { 0.1 * tong_l[c] / dem_l[c] as f64 } else { 0.0 };
        chan[i] = match nho_nhat[c] {
            Some(m) if m.is_finite() => (kc_da[i] as f64) <= m as f64 + dung_sai,
            Some(m) => m.total_cmp(&kc_da[i]).is_eq(),
            None => false,
        };
    }
    chan
}

/// Nhãn thành phần liên thông (0.., theo thứ tự đỉnh nhỏ nhất của thành phần) bằng hợp-tìm.
fn thanh_phan(t: &LuoiToc, n: usize) -> Vec<u32> {
    let mut cha: Vec<u32> = (0..n as u32).collect();
    fn goc(cha: &mut [u32], mut x: u32) -> u32 {
        while cha[x as usize] != x {
            let ong = cha[cha[x as usize] as usize];
            cha[x as usize] = ong;
            x = ong;
        }
        x
    }
    for f in &t.tam {
        for k in 1..3 {
            let (a, b) = (goc(&mut cha, f[0]), goc(&mut cha, f[k]));
            if a != b {
                let (nho, lon) = if a < b { (a, b) } else { (b, a) };
                cha[lon as usize] = nho;
            }
        }
    }
    let (mut nhan, mut dem, mut kq) = (vec![u32::MAX; n], 0u32, vec![0u32; n]);
    for i in 0..n {
        let r = goc(&mut cha, i as u32) as usize;
        if nhan[r] == u32::MAX {
            nhan[r] = dem;
            dem += 1;
        }
        kq[i] = nhan[r];
    }
    kq
}

/// Độ sâu dọc sợi (mét, f32) từ tập chân; chân = 0, không tới được = `f32::INFINITY`.
pub fn do_sau(t: &LuoiToc, chan: &[bool]) -> Vec<f32> {
    let n = t.dinh.len();
    assert_eq!(chan.len(), n, "chan phải cùng độ dài số đỉnh");
    let p: Vec<DVec3> = t.dinh.iter().map(|v| v.as_dvec3()).collect();
    let (ct, ke) = ke_dinh(&t.tam, n);
    let d0 = do_sau_canh(&p, &ct, &ke, chan);
    let e = truong_huong(&p, t, &ct, &ke, chan);
    let d = van_chuyen(&p, t, chan, &e, &d0);
    (0..n)
        .map(|i| if !d0[i].is_finite() { f32::INFINITY } else if d[i].is_finite() { d[i] as f32 } else { d0[i] as f32 })
        .collect()
}

/// Dijkstra đa nguồn theo cạnh (độ dài Euclid). Khoá (bit f64 không âm, đỉnh) = thứ tự toàn phần.
fn do_sau_canh(p: &[DVec3], ct: &[u32], ke: &[u32], chan: &[bool]) -> Vec<f64> {
    let mut kc = vec![f64::INFINITY; p.len()];
    let mut xong = vec![false; p.len()];
    let mut hang: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
    for (i, _) in chan.iter().enumerate().filter(|(_, &c)| c) {
        kc[i] = 0.0;
        hang.push(Reverse((0f64.to_bits(), i as u32)));
    }
    while let Some(Reverse((_, u))) = hang.pop() {
        let u = u as usize;
        if std::mem::replace(&mut xong[u], true) {
            continue;
        }
        for &v in &ke[ct[u] as usize..ct[u + 1] as usize] {
            let v = v as usize;
            let moi = kc[u] + p[u].distance(p[v]);
            if !xong[v] && moi < kc[v] {
                kc[v] = moi;
                hang.push(Reverse((moi.to_bits(), v as u32)));
            }
        }
    }
    kc
}

/// Lớp BFS (số cạnh) từ tập chân; không tới được = `u32::MAX`.
pub(crate) fn so_lop(ct: &[u32], ke: &[u32], chan: &[bool]) -> Vec<u32> {
    let mut h = vec![u32::MAX; chan.len()];
    let mut hang: VecDeque<usize> = (0..chan.len()).filter(|&i| chan[i]).collect();
    hang.iter().for_each(|&i| h[i] = 0);
    while let Some(u) = hang.pop_front() {
        for &v in &ke[ct[u] as usize..ct[u + 1] as usize] {
            if h[v as usize] == u32::MAX {
                h[v as usize] = h[u] + 1;
                hang.push_back(v as usize);
            }
        }
    }
    h
}

/// Đỉnh → tam giác chứa nó (CSR, chỉ số tam giác tăng dần).
pub(crate) fn tam_quanh(t: &LuoiToc, n: usize) -> (Vec<u32>, Vec<u32>) {
    let mut ct = vec![0u32; n + 1];
    t.tam.iter().flatten().for_each(|&i| ct[i as usize + 1] += 1);
    (0..n).for_each(|i| ct[i + 1] += ct[i]);
    let mut vt = ct.clone();
    let mut tv = vec![0u32; ct[n] as usize];
    for (j, f) in t.tam.iter().enumerate() {
        for &i in f {
            tv[vt[i as usize] as usize] = j as u32;
            vt[i as usize] += 1;
        }
    }
    (ct, tv)
}

/// Cạnh biên (thuộc đúng 1 tam giác), (nhỏ, lớn), sắp xếp.
pub(crate) fn canh_bien(t: &LuoiToc) -> Vec<(u32, u32)> {
    let mut c: Vec<(u32, u32)> = t.tam.iter()
        .flat_map(|f| (0..3).map(move |k| (f[k].min(f[(k + 1) % 3]), f[k].max(f[(k + 1) % 3]))))
        .filter(|(a, b)| a != b)
        .collect();
    c.sort_unstable();
    let mut kq = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let j = (i..c.len()).find(|&j| c[j] != c[i]).unwrap_or(c.len());
        if j - i == 1 {
            kq.push(c[i]);
        }
        i = j;
    }
    kq
}

/// Gộp hai bước: `(tim_chan, do_sau)`.
pub fn chan_va_do_sau(t: &LuoiToc, kc_da: &[f32], nguong_chan: f32) -> (Vec<bool>, Vec<f32>) {
    let chan = tim_chan(t, kc_da, nguong_chan);
    let sau = do_sau(t, &chan);
    (chan, sau)
}
