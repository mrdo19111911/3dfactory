//! Chia cụm: thành phần liên thông + k-means seed cố định — mục TOC-3.3.
//!
//! Thuật toán (mọi bước tất định, cộng dồn f64 theo thứ tự chỉ số cố định, hoà phá bằng chỉ số):
//! 1. Hợp-tìm trên cạnh tam giác → thành phần, đánh số theo đỉnh nhỏ nhất. `so_cum = 0` hoặc bằng số
//!    thành phần → trả luôn.
//! 2. Nhiều thành phần hơn `so_cum` → GỘP: mỗi thành phần là một điểm 6 chiều [chân trung bình, hướng dải ×
//!    độ dài TB] (hướng = trọng tâm dải − chân, chuẩn hoá); k-means (k-means++ bằng xorshift từ `seed`,
//!    Lloyd ≤ 100 vòng, cụm rỗng nhận điểm xa tâm nhất) → mỗi dải nằm trọn trong một cụm.
//! 3. Ít thành phần hơn `so_cum` → TÁCH: chia số cụm cho thành phần theo tham lam (ưu tiên số đỉnh/cụm
//!    lớn nhất, không vượt số đỉnh chân); thành phần cần tách: k-means trên toạ độ đỉnh chân, rồi lan nhãn
//!    theo độ sâu tăng dần: mỗi đỉnh lấy nhãn của láng giềng nông hơn có `sâu(u) + |uv|` nhỏ nhất (cha
//!    trên cây đường ngắn nhất) → cụm đi trọn dọc sợi, không cắt ngang. O(n log n + vòng·điểm·k).
//! "Đỉnh chân" của thành phần = các đỉnh có độ sâu hữu hạn nhỏ nhất (thường 0); thành phần không đỉnh nào
//! hữu hạn thì mọi đỉnh là chân. Cuối cùng đánh số lại cụm 0..k−1 theo đỉnh nhỏ nhất.

use crate::cum_kmeans::{k_means, Diem};
use crate::cum_tach::tach;
use crate::kieu::{CumToc, LuoiToc};

/// Nhãn thành phần liên thông (qua cạnh tam giác) mỗi đỉnh; thành phần đánh số 0, 1, … theo đỉnh NHỎ NHẤT
/// của nó (tất định). Đỉnh lẻ (không thuộc tam giác nào) là một thành phần riêng.
pub fn thanh_phan(t: &LuoiToc) -> Vec<u32> {
    let n = t.dinh.len();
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
                cha[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let nhan: Vec<u32> = (0..n as u32).map(|i| goc(&mut cha, i)).collect();
    danh_lai(&nhan)
}

/// Nhãn cụm mỗi đỉnh. `so_cum = 0` → đúng theo thành phần liên thông; `so_cum > 0` → tách thành phần lớn /
/// gộp thành phần nhỏ bằng k-means (đặc trưng vị trí chân + hướng, seed `seed`). Cụm đánh số 0..k theo
/// đỉnh nhỏ nhất. Đỉnh độ sâu vô hạn vẫn được gán cụm của thành phần.
/// HỢP ĐỒNG số cụm: nhiều thành phần hơn `so_cum` → đúng `so_cum`. Ít hơn → mỗi thành phần c tách được tối
/// đa max(1, số đỉnh chân của c) cụm (cụm không bao giờ cắt ngang sợi nên mỗi cụm cần ≥ 1 đỉnh chân riêng),
/// nên số cụm trả về = min(so_cum, Σ_c max(1, chân_c)) — có thể ÍT hơn `so_cum`, không bao giờ nhiều hơn
/// (đỉnh chân trùng vị trí có thể làm ít hơn nữa). Nơi gọi đọc số cụm thật từ `tom_cum(..).len()`.
/// Lặp lại bit; 50k đỉnh < 200 ms (release).
pub fn chia_cum(t: &LuoiToc, do_sau: &[f32], so_cum: u32, seed: u64) -> Vec<u32> {
    let n = t.dinh.len();
    assert_eq!(do_sau.len(), n, "do_sau phải cùng độ dài số đỉnh");
    let tp = thanh_phan(t);
    let m = tp.iter().map(|&c| c as usize + 1).max().unwrap_or(0);
    let k = so_cum as usize;
    if k == 0 || k == m || n == 0 {
        return tp;
    }
    let mut ds: Vec<Vec<u32>> = vec![Vec::new(); m];
    for (i, &c) in tp.iter().enumerate() {
        ds[c as usize].push(i as u32);
    }
    let chan: Vec<Vec<u32>> = ds.iter().map(|d| chan_cua(d, do_sau)).collect();
    let nhan = if m > k { gop(t, do_sau, &tp, &ds, &chan, k, seed) } else { tach(t, do_sau, &ds, &chan, k, seed) };
    danh_lai(&nhan)
}

/// Gom mỗi nhãn thành một `CumToc` (chỉ số cụm = nhãn; trả `max(nhan)+1` cụm, cụm không đỉnh thì rỗng):
/// đỉnh tăng dần, đỉnh chân (`chan[i]`) tăng dần, `do_sau_max` = độ sâu hữu hạn lớn nhất.
pub fn tom_cum(nhan: &[u32], do_sau: &[f32], chan: &[bool]) -> Vec<CumToc> {
    let k = nhan.iter().map(|&c| c as usize + 1).max().unwrap_or(0);
    let mut kq = vec![CumToc::default(); k];
    for (i, &c) in nhan.iter().enumerate() {
        let cum = &mut kq[c as usize];
        cum.dinh.push(i as u32);
        if chan.get(i).copied().unwrap_or(false) {
            cum.chan.push(i as u32);
        }
        if let Some(&s) = do_sau.get(i) {
            if s.is_finite() && s > cum.do_sau_max {
                cum.do_sau_max = s;
            }
        }
    }
    kq
}

/// Đánh số lại nhãn bất kỳ thành 0..k−1 theo thứ tự xuất hiện đầu tiên (đỉnh nhỏ nhất).
fn danh_lai(nhan: &[u32]) -> Vec<u32> {
    let mut moi = vec![u32::MAX; nhan.iter().map(|&c| c as usize + 1).max().unwrap_or(0)];
    let mut dem = 0u32;
    nhan.iter()
        .map(|&c| {
            if moi[c as usize] == u32::MAX {
                moi[c as usize] = dem;
                dem += 1;
            }
            moi[c as usize]
        })
        .collect()
}

/// Đỉnh chân của một thành phần: độ sâu hữu hạn nhỏ nhất (min chính xác, không phụ thuộc thứ tự).
fn chan_cua(d: &[u32], do_sau: &[f32]) -> Vec<u32> {
    let min = d.iter().map(|&i| do_sau[i as usize]).filter(|s| s.is_finite()).fold(f32::INFINITY, f32::min);
    if !min.is_finite() {
        return d.to_vec();
    }
    d.iter().copied().filter(|&i| do_sau[i as usize] == min).collect()
}

/// Trung bình vị trí (f64, cộng theo thứ tự danh sách).
fn trung_binh(t: &LuoiToc, ds: &[u32]) -> [f64; 3] {
    let mut s = [0.0f64; 3];
    for &i in ds {
        let p = t.dinh[i as usize].as_dvec3();
        s = [s[0] + p.x, s[1] + p.y, s[2] + p.z];
    }
    let n = ds.len().max(1) as f64;
    s.map(|x| x / n)
}

/// Bước 2: gộp thành phần (m > k) bằng k-means trên [chân TB, hướng × độ dài TB].
fn gop(t: &LuoiToc, sau: &[f32], tp: &[u32], ds: &[Vec<u32>], chan: &[Vec<u32>], k: usize, seed: u64) -> Vec<u32> {
    let mut dac: Vec<Diem> = Vec::with_capacity(ds.len());
    let mut tong_dai = 0.0f64;
    for (d, c) in ds.iter().zip(chan) {
        let (r, a) = (trung_binh(t, c), trung_binh(t, d));
        let h = [a[0] - r[0], a[1] - r[1], a[2] - r[2]];
        let l = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
        let h = if l > 1e-12 { h.map(|x| x / l) } else { [0.0; 3] };
        let dai = d.iter().map(|&i| sau[i as usize]).filter(|s| s.is_finite()).fold(0.0f32, f32::max);
        tong_dai += dai as f64;
        dac.push([r[0], r[1], r[2], h[0], h[1], h[2]]);
    }
    let l = tong_dai / ds.len() as f64;
    for p in &mut dac {
        (3..6).for_each(|j| p[j] *= l);
    }
    let gan = k_means(&dac, k, seed);
    tp.iter().map(|&c| gan[c as usize]).collect()
}
