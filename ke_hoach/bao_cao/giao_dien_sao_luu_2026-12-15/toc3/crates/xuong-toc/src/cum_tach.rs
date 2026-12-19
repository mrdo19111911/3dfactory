//! Tách thành phần thành nhiều cụm (TOC-3.3 bước 3, phần trong của `cum_soi`).

use crate::cum_kmeans::{k_means, Diem};
use crate::kieu::LuoiToc;
use xuong_kieu::ke::ke_dinh;

/// Bước 3: tách thành phần (m < k) theo vị trí chân, lan nhãn dọc lưới theo độ sâu.
pub(crate) fn tach(t: &LuoiToc, sau: &[f32], ds: &[Vec<u32>], chan: &[Vec<u32>], k: usize, seed: u64) -> Vec<u32> {
    let m = ds.len();
    let mut kc = vec![1usize; m];
    for _ in m..k {
        // Thành phần có (số đỉnh / số cụm) lớn nhất còn tách được; so chéo số nguyên, hoà → chỉ số nhỏ.
        let ung = (0..m).filter(|&c| kc[c] < chan[c].len()).fold(None, |b: Option<usize>, c| match b {
            Some(b) if ds[b].len() * kc[c] >= ds[c].len() * kc[b] => Some(b),
            _ => Some(c),
        });
        match ung {
            Some(c) => kc[c] += 1,
            None => break,
        }
    }
    let (con_tro, ke) = ke_dinh(&t.tam, t.dinh.len());
    let mut nhan = vec![u32::MAX; t.dinh.len()];
    let mut lech = 0u32;
    for c in 0..m {
        if kc[c] == 1 {
            ds[c].iter().for_each(|&i| nhan[i as usize] = lech);
        } else {
            let diem: Vec<Diem> = chan[c].iter().map(|&i| {
                let p = t.dinh[i as usize].as_dvec3();
                [p.x, p.y, p.z, 0.0, 0.0, 0.0]
            }).collect();
            let gan = k_means(&diem, kc[c], seed ^ (c as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            for (&i, &g) in chan[c].iter().zip(&gan) {
                nhan[i as usize] = lech + g;
            }
            lan_nhan(t, sau, &ds[c], &chan[c], &con_tro, &ke, &mut nhan);
        }
        lech += kc[c] as u32;
    }
    nhan
}

/// Lan nhãn từ đỉnh chân: duyệt đỉnh theo (độ sâu, chỉ số) tăng dần; lấy nhãn láng giềng nông hơn đã có
/// nhãn có `sâu(u) + |uv|` nhỏ nhất. Không có láng giềng như vậy → nhãn của chân gần nhất theo Euclid.
fn lan_nhan(t: &LuoiToc, sau: &[f32], ds: &[u32], chan: &[u32], ct: &[u32], ke: &[u32], nhan: &mut [u32]) {
    let mut thu_tu: Vec<u32> = ds.iter().copied().filter(|&i| nhan[i as usize] == u32::MAX).collect();
    thu_tu.sort_unstable_by(|&a, &b| sau[a as usize].total_cmp(&sau[b as usize]).then(a.cmp(&b)));
    for v in thu_tu {
        let (vi, pv) = (v as usize, t.dinh[v as usize]);
        let mut tot: Option<(f32, u32)> = None;
        for &u in &ke[ct[vi] as usize..ct[vi + 1] as usize] {
            let ui = u as usize;
            if nhan[ui] == u32::MAX || !(sau[ui] < sau[vi]) {
                continue;
            }
            let d = sau[ui] + pv.distance(t.dinh[ui]);
            if tot.is_none_or(|(b, _)| d < b) {
                tot = Some((d, u));
            }
        }
        let u = tot.map(|x| x.1).unwrap_or_else(|| {
            let kc = |&i: &u32| pv.distance_squared(t.dinh[i as usize]);
            *chan.iter().min_by(|a, b| kc(a).total_cmp(&kc(b))).expect("thành phần có chân")
        });
        nhan[vi] = nhan[u as usize];
    }
}

