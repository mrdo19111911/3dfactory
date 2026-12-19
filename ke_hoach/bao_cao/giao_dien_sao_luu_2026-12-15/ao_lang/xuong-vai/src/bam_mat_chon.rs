//! Chọn tam giác thân để bám cho từng đỉnh áo (`bam_mat`), LIÊN TỤC giữa các đỉnh kề:
//! 1. Pháp tuyến áo định hướng theo từng thành phần liên thông (bỏ phiếu với pháp tuyến tam giác thân gần nhất → lớp
//!    lót mặt quay vào trong vẫn đúng hướng).
//! 2. Tam giác gần nhất CÓ LỌC hướng (cos(pháp tuyến tam giác, pháp tuyến áo) ≥ `cos_huong`): bỏ phần thân đối diện
//!    (đùi bên kia, thân ↔ cánh tay) — `ThanBam::gan_nhat_loc`, O(log m).
//! 3. Lan theo cạnh áo, đỉnh gần thân trước (sắp (kc, chỉ số)): đỉnh có đỉnh kề đã chọn thì ĐI BỘ trên lưới thân từ
//!    tam giác của đỉnh kề tới cực tiểu cục bộ; nhận nếu không xa hơn tam giác riêng quá dung sai → hai đỉnh kề bám
//!    vùng thân kề nhau. Đỉnh trùng vị trí (< `GOP_TRUNG`) dùng chung đại diện (đỉnh có chỉ số nhỏ nhất).
//! Xác định: mọi vòng theo thứ tự cố định.

use crate::bam_mat::ThamSoBamMat;
pub use crate::bam_mat_than::ThanBam;
use crate::ke_tam::ds_canh;
use crate::kieu::Vec3;
use std::collections::HashMap;
use xuong_kieu::lbs::phap_tuyen;

/// Đỉnh áo cách nhau dưới mức này (m) coi là trùng.
pub const GOP_TRUNG: f32 = 1e-4;

/// Kết quả chọn: (tam giác, kc nghỉ) mỗi đỉnh (None = không có thân trong `kc_mo`); đại diện đỉnh trùng.
pub struct ChonTam {
    pub tam: Vec<Option<(u32, f32)>>,
    pub dai_dien: Vec<u32>,
}

/// Chọn tam giác bám cho mọi đỉnh áo.
pub fn chon_tam(ao: &[Vec3], ao_tam: &[[u32; 3]], tb: &ThanBam, ts: &ThamSoBamMat) -> ChonTam {
    let n = ao.len();
    let dai = dai_dien(ao);
    let canh: Vec<(u32, u32)> =
        ds_canh(ao_tam).into_iter().map(|(a, b)| (dai[a as usize], dai[b as usize])).filter(|e| e.0 != e.1).collect();
    let pa = huong_ao(ao, ao_tam, &dai, tb, ts.kc_bam);
    let (r, pa, cos) = (ts.kc_mo, &pa, ts.cos_huong);
    let nhan = |i: usize| move |t: u32| pa[i] == Vec3::ZERO || tb.mat[t as usize].n.dot(pa[i]) >= cos;
    let rieng: Vec<Option<(f32, u32)>> =
        (0..n).map(|i| if dai[i] as usize == i { tb.gan_nhat_loc(ao[i], r, nhan(i)) } else { None }).collect();
    let (ct, ke) = csr(n, &canh);
    let mut thu_tu: Vec<usize> = (0..n).filter(|&i| dai[i] as usize == i).collect();
    let kc = |i: usize| rieng[i].map_or(f32::INFINITY, |x| x.0);
    thu_tu.sort_by(|&a, &b| kc(a).total_cmp(&kc(b)).then(a.cmp(&b)));
    let mut chon: Vec<Option<(f32, u32)>> = vec![None; n];
    for i in thu_tu {
        let mut di: Option<(f32, u32)> = None;
        for &j in &ke[ct[i] as usize..ct[i + 1] as usize] {
            if let Some((_, tj)) = chon[j as usize] {
                let x = tb.di_bo(ao[i], tj, nhan(i));
                if di.is_none_or(|y| x < y) {
                    di = Some(x);
                }
            }
        }
        chon[i] = match (rieng[i], di) {
            (Some(o), Some(w)) => {
                let (dr, dw) = (o.0.sqrt(), w.0.sqrt());
                if dw <= dr * (1.0 + ts.dung_sai_ti) + ts.dung_sai_kc { Some(w) } else { Some(o) }
            }
            (None, Some(w)) if w.0 <= r * r => Some(w),
            (o, _) => o,
        };
    }
    let tam = (0..n).map(|i| chon[dai[i] as usize].map(|(d2, t)| (t, d2.sqrt()))).collect();
    ChonTam { tam, dai_dien: dai }
}

/// Đại diện đỉnh trùng: đỉnh chỉ số nhỏ nhất trong `GOP_TRUNG` (lưới ô; kết quả không phụ thuộc thứ tự băm).
fn dai_dien(ao: &[Vec3]) -> Vec<u32> {
    let mut dai: Vec<u32> = (0..ao.len() as u32).collect();
    let o = |p: Vec3| (p / GOP_TRUNG).floor().to_array().map(|x| x as i32);
    let mut luoi: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (i, &p) in ao.iter().enumerate() {
        if !p.is_finite() {
            continue;
        }
        let c = o(p);
        let mut tot = u32::MAX;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &r in luoi.get(&[c[0] + dx, c[1] + dy, c[2] + dz]).into_iter().flatten() {
                        if ao[r as usize].distance(p) < GOP_TRUNG {
                            tot = tot.min(r);
                        }
                    }
                }
            }
        }
        if tot == u32::MAX {
            luoi.entry(c).or_default().push(i as u32);
        } else {
            dai[i] = tot;
        }
    }
    dai
}

/// Danh sách kề CSR (láng giềng tăng dần) từ cạnh (đã ánh xạ đại diện).
fn csr(n: usize, canh: &[(u32, u32)]) -> (Vec<u32>, Vec<u32>) {
    let mut c: Vec<(u32, u32)> = canh.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
    c.sort_unstable();
    c.dedup();
    let mut ct = vec![0u32; n + 1];
    c.iter().for_each(|&(a, _)| ct[a as usize + 1] += 1);
    (0..n).for_each(|i| ct[i + 1] += ct[i]);
    (ct, c.into_iter().map(|e| e.1).collect())
}

/// Gốc union-find (nén đường).
fn tim(g: &mut [u32], mut x: u32) -> u32 {
    while g[x as usize] != x {
        g[x as usize] = g[g[x as usize] as usize];
        x = g[x as usize];
    }
    x
}

/// Pháp tuyến áo (đơn vị) đã định hướng theo thành phần liên thông qua cạnh tam giác (bỏ phiếu với tam giác thân
/// gần nhất trong `r`, trọng số 1/(kc + 1 mm)). Đỉnh trùng KHÔNG nối thành phần (hai mặt của đường may có thể
/// ngược hướng).
fn huong_ao(ao: &[Vec3], ao_tam: &[[u32; 3]], dai: &[u32], tb: &ThanBam, r: f32) -> Vec<Vec3> {
    let mut pa = Vec::new();
    phap_tuyen(ao, ao_tam, &mut pa);
    pa.iter_mut().for_each(|v| *v = v.normalize_or_zero());
    let mut goc: Vec<u32> = (0..ao.len() as u32).collect();
    for t in ao_tam {
        for k in 0..3 {
            let (a, b) = (tim(&mut goc, t[k]), tim(&mut goc, t[(k + 1) % 3]));
            if a != b {
                goc[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let mut phieu = vec![0.0f64; ao.len()];
    for (i, &p) in ao.iter().enumerate() {
        if pa[i] == Vec3::ZERO || dai[i] as usize != i {
            continue;
        }
        if let Some((d2, t)) = tb.gan_nhat_loc(p, r, |_| true) {
            let w = 1.0 / (d2.sqrt() as f64 + 1e-3);
            phieu[tim(&mut goc, i as u32) as usize] += w * tb.mat[t as usize].n.dot(pa[i]) as f64;
        }
    }
    for i in 0..ao.len() {
        if phieu[tim(&mut goc, i as u32) as usize] < 0.0 {
            pa[i] = -pa[i];
        }
    }
    pa
}
