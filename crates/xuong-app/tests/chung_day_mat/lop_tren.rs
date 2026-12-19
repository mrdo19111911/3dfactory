//! G-10 R6b "không vượt lớp trên" trong test. Hai phần TÁCH NHAU:
//! - `gap_vet` + `tran_lap_vet`: bản sao trần lớp R6b của src cho `bien_the3::chay3_r6b` (cùng biểu thức Möller–Trumbore, cùng công thức
//!   trần → phải trùng bit), duyệt vét cạn mọi tam giác có hộp bao chạm hộp mảnh nở thêm tầm tia (thay lưới băm của src);
//! - `thay_lop` (xác nhận lớp cho cổng b) và `kiem_g` (cổng g R6b): MÃ RIÊNG, giao tia bằng mặt phẳng + dấu tích có hướng, vét cạn.
#![allow(dead_code)]
use super::bien_the::{chia, mau};
use std::collections::{HashMap, HashSet};
use xuong_toc::day_mat::{KHE_LOP, LUOT_LOP, NANG_TRAN};
use xuong_toc::kieu::Vec3;

/// Tầm tia của luật (m).
const TAM: f32 = NANG_TRAN + KHE_LOP;
/// Dung sai cổng (g) (m).
const DUNG_SAI_G: f32 = 5e-5;

type Tg = (Vec3, Vec3, [Vec3; 3]);

fn bit(p: Vec3) -> [u32; 3] {
    p.to_array().map(f32::to_bits)
}

/// Tam giác có đỉnh hữu hạn, kèm hộp bao.
pub fn tam_giac(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Tg> {
    tam.iter().map(|t| t.map(|i| dinh[i as usize])).filter(|v| v.iter().all(|p| p.is_finite())).map(|v| (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]), v)).collect()
}

/// Các tam giác có hộp bao chạm hộp `[lo, hi]`.
fn loc(tg: &[Tg], lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
    tg.iter().filter(|(a, b, _)| a.cmple(hi).all() && b.cmpge(lo).all()).map(|x| x.2).collect()
}

/// Bản sao `day_mat_lop::cat` (Möller–Trumbore hai mặt, cùng biểu thức): (t, u, w).
fn cat_mt(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<(f32, f32, f32)> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = h.cross(e2);
    let det = e1.dot(p);
    if !(det.abs() > 1e-12) {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - v[0];
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let w = h.dot(q) * inv;
    if !(w >= 0.0 && u + w <= 1.0) {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t >= 0.0).then_some((t, u, w))
}

/// Bản sao `day_mat_lop::Gap`.
pub struct GapV {
    t: f32,
    y: [u32; 3],
    c: [f32; 3],
    dich: [u32; 3],
}

/// Như src `Tra::gan` + `ghi`: gần nhất trong tầm (bằng nhau: thứ tự tam giác nhỏ hơn), bỏ tam giác có đỉnh trong `bo`.
fn ghi_vet(ds: &[([u32; 3], [Vec3; 3])], o: Vec3, h: Vec3, bo: &[Vec3], dich: [u32; 3], n0: &[Vec3], ra: &mut Vec<GapV>) {
    if !(h.length_squared() > 0.0) || !h.is_finite() || !o.is_finite() {
        return;
    }
    let mut gan: Option<(f32, [u32; 3], f32, f32)> = None;
    for &(ti, v) in ds.iter().filter(|(_, v)| !v.iter().any(|p| bo.contains(p))) {
        if let Some((t, u, w)) = cat_mt(o, h, v).filter(|g| g.0 <= TAM) {
            if gan.is_none_or(|g| t < g.0) {
                gan = Some((t, ti, u, w));
            }
        }
    }
    if let Some((t, y, u, w)) = gan {
        let b = [1.0 - u - w, u, w];
        ra.push(GapV { t, y, c: [0, 1, 2].map(|k| b[k] * n0[y[k] as usize].dot(h)), dich });
    }
}

/// Bản sao R6b `do_lop` (tia dò một lần trên hình trước nâng) cho `chay3_r6b`.
pub fn gap_vet(dinh: &[Vec3], tam: &[[u32; 3]], vong: &[usize], n0: &[Vec3]) -> Vec<GapV> {
    let tg: Vec<(Vec3, Vec3, [Vec3; 3], [u32; 3])> = tam.iter().map(|t| (t.map(|i| dinh[i as usize]), *t)).filter(|(v, _)| v.iter().all(|p| p.is_finite())).map(|(v, t)| (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]), v, t)).collect();
    let mut xong = vec![false; dinh.len()];
    let mut ra = Vec::new();
    for &ti in vong {
        let t = tam[ti];
        let (v, n) = (t.map(|i| dinh[i as usize]), t.map(|i| n0[i as usize]));
        let (lo, hi) = (v[0].min(v[1]).min(v[2]) - Vec3::splat(TAM + 1e-4), v[0].max(v[1]).max(v[2]) + Vec3::splat(TAM + 1e-4));
        let ds: Vec<([u32; 3], [Vec3; 3])> = tg.iter().filter(|(a, b, ..)| a.cmple(hi).all() && b.cmpge(lo).all()).map(|x| (x.3, x.2)).collect();
        for k in 0..3 {
            if !std::mem::replace(&mut xong[t[k] as usize], true) {
                ghi_vet(&ds, v[k], n[k], &[v[k]], [t[k]; 3], n0, &mut ra);
            }
        }
        for (q, b) in mau(&v, chia(&v)) {
            ghi_vet(&ds, q, (n[0] * b[0] + n[1] * b[1] + n[2] * b[2]).normalize_or_zero(), &v, t, n0, &mut ra);
        }
    }
    ra
}

/// Bản sao `tran_tai` + đồng bộ nhóm (min).
fn tran_tai_vet(gap: &[GapV], y: &[f32], nhom: &HashMap<[u32; 3], Vec<usize>>) -> Vec<f32> {
    let mut tr = vec![NANG_TRAN; y.len()];
    for g in gap {
        let ny = g.c[0] * y[g.y[0] as usize] + g.c[1] * y[g.y[1] as usize] + g.c[2] * y[g.y[2] as usize];
        let x = (g.t + ny - KHE_LOP).max(0.0).min(NANG_TRAN);
        g.dich.iter().for_each(|&i| tr[i as usize] = tr[i as usize].min(x));
    }
    for g in nhom.values() {
        let m = g.iter().map(|&i| tr[i]).fold(f32::INFINITY, f32::min);
        g.iter().for_each(|&i| tr[i] = m);
    }
    tr
}

/// Bản sao `tran_lap`: (trần, số vòng).
pub fn tran_lap_vet(gap: &[GapV], nang: &[f32], tong: &[f32], song: &[bool], nhom: &HashMap<[u32; 3], Vec<usize>>) -> (Vec<f32>, usize) {
    if gap.is_empty() {
        return (vec![NANG_TRAN; tong.len()], 0);
    }
    let mut tr = tran_tai_vet(gap, tong, nhom);
    let mut vong = 1;
    while vong < LUOT_LOP {
        let y: Vec<f32> = (0..tong.len()).map(|i| {
            let d = nang[i].min(tr[i] - tong[i]);
            if d > 0.0 && song[i] { tong[i] + d } else { tong[i] }
        }).collect();
        let moi = tran_tai_vet(gap, &y, nhom);
        vong += 1;
        let doi = moi.iter().zip(&tr).any(|(a, b)| (a - b).abs() > 1e-6);
        tr = moi;
        if !doi {
            break;
        }
    }
    (tr, vong)
}

/// MÃ RIÊNG: giao tia `o + t·h` (h đơn vị) với tam giác qua mặt phẳng rồi kiểm điểm nằm trong bằng dấu tích có hướng (dung sai tương đối).
fn cat_rieng(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<f32> {
    let nm = (v[1] - v[0]).cross(v[2] - v[0]);
    let (dn, l2) = (nm.dot(h), nm.length_squared());
    if !(l2 > 0.0) || dn.abs() <= 1e-7 * l2.sqrt() {
        return None;
    }
    let t = nm.dot(v[0] - o) / dn;
    let p = o + h * t;
    let trong = (0..3).all(|k| (v[(k + 1) % 3] - v[k]).cross(p - v[k]).dot(nm) >= -1e-6 * l2);
    (t >= 0.0 && trong).then_some(t)
}

/// Gần nhất (m) theo tia riêng trong tầm `tam`, bỏ tam giác có đỉnh TRÙNG VỊ TRÍ từng bit với một điểm trong `bo`.
fn gan_rieng(ds: &[[Vec3; 3]], o: Vec3, h: Vec3, tam: f32, bo: &[Vec3]) -> Option<f32> {
    let bo: Vec<[u32; 3]> = bo.iter().map(|&p| bit(p)).collect();
    ds.iter().filter(|v| !v.iter().any(|&p| bo.contains(&bit(p)))).filter_map(|&v| cat_rieng(o, h, v)).filter(|&t| t <= tam).min_by(f32::total_cmp)
}

/// Cổng (b), xác nhận lớp: đỉnh nào (theo vị trí, cả bản sao) của mảnh võng `vg` (chỉ số, pháp tuyến ba đỉnh, phân loại riêng) thấy lớp
/// tóc trong tầm `NANG_TRAN + KHE_LOP` trên hình trước nâng — tia riêng từ chính đỉnh, hoặc từ một điểm mẫu của mảnh (đánh dấu cả ba đỉnh).
pub fn thay_lop(v0: &[Vec3], tam: &[[u32; 3]], vg: &[(usize, [Vec3; 3])]) -> Vec<bool> {
    let tg = tam_giac(v0, tam);
    let mut co: HashSet<[u32; 3]> = HashSet::new();
    for &(ti, n) in vg {
        let v = tam[ti].map(|i| v0[i as usize]);
        let ds = loc(&tg, v[0].min(v[1]).min(v[2]) - Vec3::splat(TAM + 1e-4), v[0].max(v[1]).max(v[2]) + Vec3::splat(TAM + 1e-4));
        (0..3).filter(|&k| gan_rieng(&ds, v[k], n[k].normalize_or_zero(), TAM, &[v[k]]).is_some()).for_each(|k| drop(co.insert(bit(v[k]))));
        if mau(&v, chia(&v)).into_iter().any(|(q, b)| gan_rieng(&ds, q, (n[0] * b[0] + n[1] * b[1] + n[2] * b[2]).normalize_or_zero(), TAM, &v).is_some()) {
            v.iter().for_each(|&p| drop(co.insert(bit(p))));
        }
    }
    v0.iter().map(|&p| co.contains(&bit(p))).collect()
}

/// Cổng (g) R6b: với mỗi mảnh võng `vg` và mỗi đỉnh / điểm mẫu của nó được nâng (|D| > 0,05 mm; D = hình sau − hình trước, điểm mẫu = cùng
/// toạ độ trọng tâm), tia riêng từ vị trí trước theo D/|D| qua tóc HÌNH TRƯỚC (bỏ tam giác chung vị trí đỉnh với chính nhóm), MỌI lần gặp
/// trong tầm `NANG_TRAN + KHE_LOP` là một lớp trên Y. Ở hình SAU: s = khoảng từ điểm sau theo D/|D| tới mặt phẳng của Y sau nâng.
/// Đảo thứ tự ⇔ s < −0,05 mm. Trả (số đảo, số s < KHE_LOP − 0,05 mm (bản chặt), s nhỏ nhất (m), số cặp điểm–lớp đã xét).
pub fn kiem_g(v0: &[Vec3], sau: &[Vec3], tam: &[[u32; 3]], vg: &[(usize, [Vec3; 3])]) -> (usize, usize, f32, usize) {
    let tg: Vec<(Vec3, Vec3, [u32; 3])> = tam.iter().filter(|t| t.iter().all(|&i| v0[i as usize].is_finite() && sau[i as usize].is_finite())).map(|t| {
        let v = t.map(|i| v0[i as usize]);
        (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]), *t)
    }).collect();
    let (mut dao, mut chat, mut s_min, mut so) = (0, 0, f32::MAX, 0);
    for &(ti, _) in vg {
        let t = tam[ti];
        let (v, w) = (t.map(|i| v0[i as usize]), t.map(|i| sau[i as usize]));
        let (lo, hi) = (v[0].min(v[1]).min(v[2]) - Vec3::splat(TAM + 1e-4), v[0].max(v[1]).max(v[2]) + Vec3::splat(TAM + 1e-4));
        let ds: Vec<[u32; 3]> = tg.iter().filter(|(a, b, _)| a.cmple(hi).all() && b.cmpge(lo).all()).map(|x| x.2).collect();
        let mut diem: Vec<(Vec3, Vec3, Vec<[u32; 3]>)> = (0..3).map(|k| (v[k], w[k], vec![bit(v[k])])).collect();
        diem.extend(mau(&v, chia(&v)).into_iter().map(|(q, b)| (q, w[0] * b[0] + w[1] * b[1] + w[2] * b[2], v.map(bit).to_vec())));
        for (a, c, bo) in diem {
            let l = a.distance(c);
            if !(l > DUNG_SAI_G) {
                continue;
            }
            let h = (c - a) / l;
            for y in ds.iter().filter(|y| !y.iter().any(|&i| bo.contains(&bit(v0[i as usize])))) {
                if cat_rieng(a, h, y.map(|i| v0[i as usize])).is_none_or(|tt| tt > TAM) {
                    continue;
                }
                let ys = y.map(|i| sau[i as usize]);
                let nm = (ys[1] - ys[0]).cross(ys[2] - ys[0]);
                let dn = nm.dot(h);
                if !(dn.abs() > 1e-7 * nm.length()) {
                    continue;
                }
                let s = nm.dot(ys[0] - c) / dn;
                so += 1;
                s_min = s_min.min(s);
                dao += usize::from(s < -DUNG_SAI_G);
                chat += usize::from(s < KHE_LOP - DUNG_SAI_G);
            }
        }
    }
    (dao, chat, s_min, so)
}
