//! R7 bước 3 NÂNG (G-10): nâng từng NHÓM VỊ TRÍ (đỉnh trùng từng bit, R1) có đỉnh thuộc tam giác đánh dấu, cũ lẫn mới.
//! muốn = clamp(khe − kc, 0, `NANG_TRAN`) theo pháp tuyến da n tại vị trí vào. Trần LỚP TRÊN: một tia từ vị trí vào theo n, dài
//! `NANG_TRAN + KHE_LOP`, vào lưới ĐÃ chia ở hình trước nâng (bỏ tam giác chứa chính nhóm ấy; bỏ giao điểm "cùng lớp": t < `KHE_LOP` và
//! |n_mặt·h| > `COS_CUNG_LOP`); lần gặp đầu (t nhỏ nhất, bằng nhau thì tam giác chỉ số nhỏ): tam giác Y, toạ độ trọng tâm b,
//! c_k = b_k·(n_k·h). Lặp Jacobi từ y = muốn: y = min(muốn, clamp(t + Σ c_k·y_k − `KHE_LOP`, 0, `NANG_TRAN`)) tới khi đổi < 1e-9 hoặc
//! `LUOT_LOP` vòng. Đối chiếu: `ngoai/_cong_cu_toc/chia_nho/nang.py::tran_lop`. Tra tia bằng lưới băm `xuong_va_cham::luoi_bam::LuoiBam`.
use crate::day_mat::{DoMat, KHE_LOP, NANG_TRAN};
use crate::kieu::{TruongKc, Vec3};
use xuong_va_cham::luoi_bam::LuoiBam;

/// Số vòng lặp trần lớp tối đa.
pub const LUOT_LOP: usize = 8;
/// Hai mặt cách nhau < `KHE_LOP` mà |cos| giữa pháp tuyến mặt và hướng tia > ngưỡng này là MỘT lớp (không chặn nhau).
pub const COS_CUNG_LOP: f32 = 0.9;
/// Tầm tia (m).
const TAM: f32 = NANG_TRAN + KHE_LOP;
/// Nhóm có y < muốn − ngưỡng này (m) tính là "bị lớp trên chặn".
const CHAN: f32 = 5e-5;

/// Giao tia `o + t·h` với tam giác `v` (hai mặt, Möller–Trumbore): (t, u, w) với 0 < t < `TAM`, điểm gặp = (1−u−w)·v0 + u·v1 + w·v2.
pub fn cat(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<(f32, f32, f32)> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if !(det.abs() > 1e-14) {
        return None;
    }
    let (inv, s) = (1.0 / det, o - v[0]);
    let u = s.dot(p) * inv;
    let q = s.cross(e1);
    let w = h.dot(q) * inv;
    let t = e2.dot(q) * inv;
    (u >= 0.0 && w >= 0.0 && u + w <= 1.0 && t > 0.0 && t < TAM).then_some((t, u, w))
}

/// Lần gặp lớp trên của nhóm `dich`: khoảng `t`, nhóm ba đỉnh tam giác chặn `y`, hệ số `c`.
struct Gap {
    t: f32,
    y: [u32; 3],
    c: [f32; 3],
    dich: u32,
}

/// Lần gặp đầu của tia (o, h) của nhóm `g` trên lưới `tam` (trong lưới băm `luoi`): (t, tam giác, u, w).
fn gan(o: Vec3, h: Vec3, g: u32, dinh: &[Vec3], tam: &[[u32; 3]], nhom: &[u32], luoi: &LuoiBam, dau: &mut [u32], lan: u32) -> Option<(f32, usize, f32, f32)> {
    let e = o + h * TAM;
    let (a, b) = (luoi.o_cua(o.min(e)), luoi.o_cua(o.max(e)));
    let mut tot: Option<(f32, usize, f32, f32)> = None;
    for z in a[2]..=b[2] {
        for y in a[1]..=b[1] {
            for x in a[0]..=b[0] {
                for &ti in luoi.tam_trong_o([x, y, z]) {
                    if std::mem::replace(&mut dau[ti as usize], lan) == lan || tam[ti as usize].iter().any(|&i| nhom[i as usize] == g) {
                        continue;
                    }
                    let v = tam[ti as usize].map(|i| dinh[i as usize]);
                    let Some((t, u, w)) = cat(o, h, v) else { continue };
                    if t < KHE_LOP && (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero().dot(h).abs() > COS_CUNG_LOP {
                        continue;
                    }
                    if tot.is_none_or(|q| t < q.0 || (t == q.0 && (ti as usize) < q.1)) {
                        tot = Some((t, ti as usize, u, w));
                    }
                }
            }
        }
    }
    tot
}

/// Dò tia MỘT lần cho các nhóm có muốn > 0 (theo thứ tự nhóm).
fn do_lop(dinh: &[Vec3], tam: &[[u32; 3]], nhom: &[u32], p: &[Vec3], n: &[Vec3], muon: &[f32]) -> Vec<Gap> {
    let luoi = LuoiBam::dung(dinh, tam, 0.0);
    let mut dau = vec![0u32; tam.len()];
    let mut ra = Vec::new();
    for g in (0..muon.len()).filter(|&g| muon[g] > 0.0) {
        if let Some((t, ti, u, w)) = gan(p[g], n[g], g as u32, dinh, tam, nhom, &luoi, &mut dau, g as u32 + 1) {
            let y = tam[ti].map(|i| nhom[i as usize]);
            let b = [1.0 - u - w, u, w];
            ra.push(Gap { t, y, c: [0, 1, 2].map(|k| b[k] * n[y[k] as usize].dot(n[g])), dich: g as u32 });
        }
    }
    ra
}

/// Lặp Jacobi trần lớp: trả (y, số vòng).
fn lap(gap: &[Gap], muon: &[f32]) -> (Vec<f32>, usize) {
    if gap.is_empty() {
        return (muon.to_vec(), 0);
    }
    // lặp TỪ DƯỚI (y = 0): dãy không giảm nên mỗi lượt đều thoả y ≤ t + Σc·y − KHE_LOP với chính y cuối, dù chưa hội tụ trong
    // `LUOT_LOP` lượt (lặp từ `muon` xuống thì lượt cuối có thể vượt trần lớp: cổng (g))
    let mut y = vec![0.0; muon.len()];
    for vong in 1..=LUOT_LOP {
        let mut moi = muon.to_vec();
        for q in gap {
            let ny: f32 = (0..3).map(|k| q.c[k] * y[q.y[k] as usize]).sum();
            let d = q.dich as usize;
            moi[d] = muon[d].min((q.t + ny - KHE_LOP).clamp(0.0, NANG_TRAN));
        }
        let doi = moi.iter().zip(&y).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        y = moi;
        if doi < 1e-9 {
            return (y, vong);
        }
    }
    (y, LUOT_LOP)
}

/// Nâng nhóm vị trí có đỉnh thuộc tam giác đánh dấu `dd` của lưới đã chia (`tam`, nhóm `nhom` theo đỉnh); ghi số đo bước 3 vào `do_`.
pub(crate) fn nang(dinh: &mut [Vec3], tam: &[[u32; 3]], dd: &[bool], nhom: &[u32], da: &dyn TruongKc, khe: f32, do_: &mut DoMat) {
    let so_nhom = nhom.iter().max().map_or(0, |&x| x as usize + 1);
    let mut ung = vec![false; so_nhom];
    tam.iter().zip(dd).filter(|x| *x.1).for_each(|(t, _)| t.iter().for_each(|&i| ung[nhom[i as usize] as usize] = true));
    let mut p = vec![Vec3::ZERO; so_nhom];
    nhom.iter().zip(dinh.iter()).for_each(|(&g, &q)| p[g as usize] = q);
    let (mut n, mut can) = (vec![Vec3::ZERO; so_nhom], vec![0.0f32; so_nhom]);
    for g in (0..so_nhom).filter(|&g| ung[g]) {
        let (d, h) = da.kc(p[g]);
        if d.is_finite() && h.is_finite() && h != Vec3::ZERO {
            (n[g], can[g]) = (h, (khe - d).max(0.0));
        }
    }
    let muon: Vec<f32> = can.iter().map(|&c| c.min(NANG_TRAN)).collect();
    let gap = do_lop(dinh, tam, nhom, &p, &n, &muon);
    let (y, vong) = lap(&gap, &muon);
    do_.so_luot = vong;
    let moi: Vec<Vec3> = (0..so_nhom).map(|g| p[g] + n[g] * y[g]).collect();
    for (q, &g) in dinh.iter_mut().zip(nhom).filter(|x| y[*x.1 as usize] > 0.0) {
        // đếm đỉnh DỜI thật (y rất nhỏ có thể không đổi bit nào của toạ độ f32)
        do_.so_dinh_nang += usize::from(*q != moi[g as usize]);
        *q = moi[g as usize];
    }
    do_.nang_max = y.iter().copied().fold(0.0, f32::max);
    let chan: Vec<bool> = (0..so_nhom).map(|g| y[g] < muon[g] - CHAN).collect();
    let vuot: Vec<bool> = can.iter().map(|&c| c > NANG_TRAN).collect();
    do_.so_dinh_lop_chan = chan.iter().filter(|&&x| x).count();
    let co = |f: &[bool]| tam.iter().filter(|t| t.iter().any(|&i| f[nhom[i as usize] as usize])).count();
    (do_.so_tam_lop_chan, do_.so_tam_vuot) = (co(&chan), co(&vuot));
    for g in (0..so_nhom).filter(|&g| y[g] > 0.0 && !chan[g] && !vuot[g]) {
        do_.thieu_con = do_.thieu_con.max(khe - da.kc(moi[g]).0);
    }
}
