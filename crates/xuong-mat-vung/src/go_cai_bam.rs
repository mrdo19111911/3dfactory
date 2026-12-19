//! Băm không gian tam giác + dò cặp cạnh–tam giác cắt nhau (dùng cho gỡ cài / khép môi `go_cai`). Chỉ chạy lúc dựng.

use crate::kieu::Vec3;
use crate::moi_ep_cat::cat_canh;
use std::collections::HashMap;

/// Ô băm (m): lớn hơn cạnh môi điển hình (~1 mm) để mỗi truy vấn chỉ chạm vài ô.
const O_BAM: f32 = 0.002;

/// Cạnh không trùng của tập tam giác.
pub fn canh_cua(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut e: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |j| (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3])))).collect();
    e.sort_unstable();
    e.dedup();
    e
}

/// Băm tam giác theo hộp bao trên dáng `p`.
pub struct BamTam {
    bam: HashMap<(i32, i32, i32), Vec<u32>>,
}

fn o(v: Vec3) -> (i32, i32, i32) {
    let c = (v / O_BAM).floor();
    (c.x as i32, c.y as i32, c.z as i32)
}

/// Hộp bao của các đỉnh `ds` trên dáng `p`.
pub fn hop(p: &[Vec3], ds: &[u32]) -> (Vec3, Vec3) {
    ds.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &i| (lo.min(p[i as usize]), hi.max(p[i as usize])))
}

impl BamTam {
    pub fn dung(p: &[Vec3], tam: &[[u32; 3]]) -> Self {
        let mut bam: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        for (k, t) in tam.iter().enumerate() {
            let (lo, hi) = hop(p, t);
            let (a, b) = (o(lo), o(hi));
            for x in a.0..=b.0 {
                for y in a.1..=b.1 {
                    for z in a.2..=b.2 {
                        bam.entry((x, y, z)).or_default().push(k as u32);
                    }
                }
            }
        }
        BamTam { bam }
    }

    /// Chỉ số tam giác (không trùng) có ô chạm hộp [lo, hi]. `thay` dài bằng số tam giác, khởi đầu toàn `u32::MAX`
    /// (trả lại nguyên trạng sau mỗi lần gọi).
    pub fn quanh(&self, lo: Vec3, hi: Vec3, thay: &mut [u32], ra: &mut Vec<u32>) {
        ra.clear();
        let (a, b) = (o(lo), o(hi));
        for x in a.0..=b.0 {
            for y in a.1..=b.1 {
                for z in a.2..=b.2 {
                    for &k in self.bam.get(&(x, y, z)).map(|v| v.as_slice()).unwrap_or(&[]) {
                        if thay.get(k as usize).is_some_and(|&s| s != u32::MAX) {
                            continue;
                        }
                        thay[k as usize] = 0;
                        ra.push(k);
                    }
                }
            }
        }
        ra.iter().for_each(|&k| thay[k as usize] = u32::MAX);
    }
}

/// Mọi cặp (chỉ số cạnh, chỉ số tam giác, độ sâu) cạnh `canh` cắt tam giác `tam` (không chung đỉnh) trên dáng `p`.
pub fn cat_cap(p: &[Vec3], canh: &[(u32, u32)], tam: &[[u32; 3]]) -> Vec<(usize, usize, f32)> {
    let bam = BamTam::dung(p, tam);
    let (mut thay, mut ung) = (vec![u32::MAX; tam.len()], Vec::new());
    let mut ra = Vec::new();
    for (e, &(a, b)) in canh.iter().enumerate() {
        let (lo, hi) = hop(p, &[a, b]);
        bam.quanh(lo, hi, &mut thay, &mut ung);
        for &k in &ung {
            let t = tam[k as usize];
            if t.contains(&a) || t.contains(&b) {
                continue;
            }
            if let Some(d) = cat_canh(p[a as usize], p[b as usize], t.map(|i| p[i as usize])) {
                ra.push((e, k as usize, d));
            }
        }
    }
    ra
}
