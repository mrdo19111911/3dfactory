//! Giải giá trị khoá của MỘT kênh (MAT-8.4): mỗi âm vị một khung khoá, đích `v`, ưu tiên `w`; tìm `u` sao cho
//! |u[i+1] − u[i]| ≤ s · (k[i+1] − k[i]) (giới hạn tốc độ) và, trong từng CỤM xung đột, max w_i·|u_i − v_i| nhỏ nhất
//! (minimax có trọng số theo cụm: một xung đột ở chỗ khác không nới sai số ở đây).
//!
//! Cách giải: u = v; cụm = dãy khoá liền nhau nối bởi các cặp vượt tốc độ. Mỗi cụm: với ε cho trước, khoảng cho phép
//! I_i = [v_i − ε/w_i, v_i + ε/w_i] ∩ [0, 1]; lượt xuôi tính tập khả thi F_i = I_i ∩ (F_{i−1} ± s·Δk), chia đôi ε;
//! lượt ngược chọn u_i gần đích nhất trong F_i ∩ (u_{i+1} ± s·Δk). Cụm giải xong mà vướng khoá ngoài biên → nới cụm
//! thêm một khoá, gộp cụm chồng nhau, giải lại. Không xung đột (thường gặp) → O(khoá); có → O(cỡ cụm · 22).

/// Bộ đệm dùng lại giữa các kênh (không cấp phát mỗi kênh).
#[derive(Default)]
pub struct BoDem {
    lo: Vec<f32>,
    hi: Vec<f32>,
    tam: Vec<f32>,
}

/// Số lượt chia đôi ε (độ chính xác max(w) / 2^22).
const SO_LUOT: usize = 22;
/// Dung sai so sánh số thực.
const DUNG_SAI: f32 = 1e-6;

/// Lượt xuôi: tập khả thi [lo_i, hi_i] với ε; false nếu rỗng ở đâu đó.
fn kha_thi(v: &[f32], w: &[f32], k: &[usize], s: f32, eps: f32, d: &mut BoDem) -> bool {
    d.lo.clear();
    d.hi.clear();
    for i in 0..v.len() {
        let r = eps / w[i];
        let (mut a, mut b) = ((v[i] - r).max(0.0), (v[i] + r).min(1.0));
        if i > 0 {
            let g = s * (k[i] - k[i - 1]) as f32;
            a = a.max(d.lo[i - 1] - g);
            b = b.min(d.hi[i - 1] + g);
        }
        if a > b + DUNG_SAI {
            return false;
        }
        d.lo.push(a);
        d.hi.push(b.max(a));
    }
    true
}

/// Lượt ngược: chọn u gần đích nhất trong tập khả thi đã tính.
fn chon(v: &[f32], k: &[usize], s: f32, d: &BoDem, u: &mut Vec<f32>) {
    let n = v.len();
    u.clear();
    u.resize(n, 0.0);
    for i in (0..n).rev() {
        let (mut a, mut b) = (d.lo[i], d.hi[i]);
        if i + 1 < n {
            let g = s * (k[i + 1] - k[i]) as f32;
            a = a.max(u[i + 1] - g);
            b = b.min(u[i + 1] + g);
        }
        u[i] = v[i].max(a).min(b.max(a));
    }
}

/// Minimax một cụm (lát con); ghi vào `ra`, trả ε.
fn giai_cum(v: &[f32], w: &[f32], k: &[usize], s: f32, ra: &mut Vec<f32>, d: &mut BoDem) -> f32 {
    let (mut thap, mut cao) = (0.0f32, w.iter().copied().fold(0.0, f32::max));
    if kha_thi(v, w, k, s, 0.0, d) {
        cao = 0.0;
    } else {
        for _ in 0..SO_LUOT {
            let giua = 0.5 * (thap + cao);
            if kha_thi(v, w, k, s, giua, d) {
                cao = giua;
            } else {
                thap = giua;
            }
        }
        // ε = cao luôn khả thi (ε = max w phủ cả [0, 1]); tính lại tập của chính ε đó.
        let _ = kha_thi(v, w, k, s, cao, d);
    }
    chon(v, k, s, d, ra);
    cao
}

fn vuot(u: &[f32], k: &[usize], s: f32, i: usize) -> bool {
    (u[i + 1] - u[i]).abs() > s * (k[i + 1] - k[i]) as f32 + DUNG_SAI
}

/// Bước tối đa mỗi khung hợp lệ: NaN hoặc âm → 0 (đứng yên), không panic.
pub(crate) fn buoc_an_toan(s: f32) -> f32 {
    if s >= 0.0 { s } else { 0.0 }
}

/// Ghi `u` (cùng độ dài `v`) và trả ε lớn nhất trong các cụm (0 = mọi khoá đúng đích).
/// `k` tăng ngặt, `w` > 0, `s` = bước tối đa mỗi khung.
pub fn giai_khoa(v: &[f32], w: &[f32], k: &[usize], s: f32, u: &mut Vec<f32>, d: &mut BoDem) -> f32 {
    let s = buoc_an_toan(s);
    u.clear();
    u.extend_from_slice(v);
    // Cụm ban đầu: các cặp vượt, gộp cặp liền nhau.
    let mut cum: Vec<(usize, usize)> = Vec::new();
    for i in 0..v.len().saturating_sub(1) {
        if vuot(v, k, s, i) {
            match cum.last_mut() {
                Some(c) if c.1 >= i => c.1 = i + 1,
                _ => cum.push((i, i + 1)),
            }
        }
    }
    let mut eps = 0.0f32;
    let mut tam = std::mem::take(&mut d.tam);
    while !cum.is_empty() {
        eps = 0.0;
        for &(a, b) in &cum {
            eps = eps.max(giai_cum(&v[a..=b], &w[a..=b], &k[a..=b], s, &mut tam, d));
            u[a..=b].copy_from_slice(&tam);
        }
        // Nới cụm vướng biên; gộp cụm chồng/kề.
        let mut doi = false;
        for c in cum.iter_mut() {
            if c.0 > 0 && vuot(u, k, s, c.0 - 1) {
                c.0 -= 1;
                doi = true;
            }
            if c.1 + 1 < v.len() && vuot(u, k, s, c.1) {
                c.1 += 1;
                doi = true;
            }
        }
        if !doi {
            break;
        }
        let mut gop: Vec<(usize, usize)> = Vec::with_capacity(cum.len());
        for c in cum {
            match gop.last_mut() {
                Some(g) if g.1 >= c.0 => g.1 = g.1.max(c.1),
                _ => gop.push(c),
            }
        }
        cum = gop;
    }
    d.tam = tam;
    eps
}

#[cfg(test)]
mod thu {
    use super::*;

    fn dung_toc(u: &[f32], k: &[usize], s: f32) -> bool {
        u.windows(2).zip(k.windows(2)).all(|(a, b)| (a[1] - a[0]).abs() <= s * (b[1] - b[0]) as f32 + 1e-5)
    }

    #[test]
    fn buoc_xau_khong_panic() {
        let (v, w, k) = ([0.0, 1.0, 0.0], [1.0; 3], [0, 2, 4]);
        for s in [-1.0, f32::NAN, 0.0] {
            let (mut u, mut d) = (Vec::new(), BoDem::default());
            giai_khoa(&v, &w, &k, s, &mut u, &mut d);
            assert!(u.iter().all(|x| (0.0..=1.0).contains(x)), "{s}: {u:?}");
        }
    }

    #[test]
    fn khong_xung_dot_giu_dung_dich() {
        let (v, w, k) = ([0.0, 1.0, 0.0, 0.6], [1.0; 4], [0, 3, 6, 9]);
        let (mut u, mut d) = (Vec::new(), BoDem::default());
        assert_eq!(giai_khoa(&v, &w, &k, 0.4, &mut u, &mut d), 0.0);
        assert_eq!(u, v);
    }

    /// Xung đột: 1 ↔ 0 cách 2 khung, bước 0,4 → thiếu 0,2; ưu tiên 4 : 1 → khoá ưu tiên lệch 0,04, khoá kia 0,16.
    #[test]
    fn xung_dot_chia_theo_uu_tien() {
        let (v, w, k) = ([0.0, 1.0, 0.0], [1.0, 4.0, 1.0], [0, 2, 4]);
        let (mut u, mut d) = (Vec::new(), BoDem::default());
        let e = giai_khoa(&v, &w, &k, 0.4, &mut u, &mut d);
        assert!((e - 0.16).abs() < 1e-4, "{e}");
        assert!((u[1] - 0.96).abs() < 1e-4 && (u[0] - 0.16).abs() < 1e-4 && (u[2] - 0.16).abs() < 1e-4, "{u:?}");
        assert!(dung_toc(&u, &k, 0.4));
    }

    #[test]
    fn ngau_nhien_luon_dung_toc() {
        let mut s = 0x2545_f491u32;
        let mut r = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s >> 8) as f32 / (1u32 << 24) as f32 };
        for _ in 0..200 {
            let n = 1 + (r() * 30.0) as usize;
            let mut kk = 0;
            let k: Vec<usize> = (0..n).map(|_| { kk += 1 + (r() * 3.0) as usize; kk }).collect();
            let v: Vec<f32> = (0..n).map(|_| if r() < 0.5 { 0.0 } else { r() }).collect();
            let w: Vec<f32> = (0..n).map(|_| 1.0 + 3.0 * r()).collect();
            let (mut u, mut d) = (Vec::new(), BoDem::default());
            giai_khoa(&v, &w, &k, 0.3, &mut u, &mut d);
            assert!(dung_toc(&u, &k, 0.3), "{v:?} {k:?} {u:?}");
            assert!(u.iter().all(|x| (0.0..=1.0).contains(x)));
        }
    }
}
