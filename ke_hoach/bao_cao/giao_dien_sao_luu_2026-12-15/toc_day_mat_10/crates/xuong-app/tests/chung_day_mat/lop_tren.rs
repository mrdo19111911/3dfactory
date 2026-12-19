//! G-10 R6 "không vượt lớp trên" trong test. Hai phần TÁCH NHAU:
//! - `tran_vet`: bản sao trần lớp của src cho `bien_the3::chay3` (cùng biểu thức Möller–Trumbore → phải trùng bit), duyệt vét cạn
//!   mọi tam giác có hộp bao chạm hộp mảnh nở thêm tầm tia (thay lưới băm của src);
//! - `thay_lop` (xác nhận lớp cho cổng b) và `kiem_g` (cổng g): MÃ RIÊNG, giao tia bằng mặt phẳng + dấu tích có hướng, vét cạn.
#![allow(dead_code)]
use super::bien_the::{chia, mau};
use std::collections::HashSet;
use xuong_toc::day_mat::{KHE_LOP, NANG_TRAN};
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

/// Bản sao `day_mat_lop::cat` (Möller–Trumbore hai mặt, cùng biểu thức).
fn cat_mt(o: Vec3, h: Vec3, v: [Vec3; 3]) -> Option<f32> {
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
    (t >= 0.0).then_some(t)
}

/// Trần một tia như src: gần nhất trong tầm, bỏ tam giác có đỉnh trong `bo`.
fn tran_tia(ds: &[[Vec3; 3]], o: Vec3, h: Vec3, bo: &[Vec3]) -> f32 {
    if !(h.length_squared() > 0.0) || !h.is_finite() || !o.is_finite() {
        return NANG_TRAN;
    }
    let gan = ds.iter().filter(|v| !v.iter().any(|p| bo.contains(p))).filter_map(|&v| cat_mt(o, h, v)).filter(|&t| t <= TAM).fold(f32::INFINITY, f32::min);
    if gan.is_finite() { (gan - KHE_LOP).max(0.0) } else { NANG_TRAN }
}

/// Bản sao R6 cho `chay3`: trần tổng nâng từng đỉnh (đỉnh ngoài mảnh võng: `NANG_TRAN`); chưa đồng bộ nhóm bản sao.
pub fn tran_vet(dinh: &[Vec3], tam: &[[u32; 3]], vong: &[usize], n0: &[Vec3]) -> Vec<f32> {
    let tg = tam_giac(dinh, tam);
    let mut tran = vec![NANG_TRAN; dinh.len()];
    for &ti in vong {
        let t = tam[ti];
        let (v, n) = (t.map(|i| dinh[i as usize]), t.map(|i| n0[i as usize]));
        let ds = loc(&tg, v[0].min(v[1]).min(v[2]) - Vec3::splat(TAM + 1e-4), v[0].max(v[1]).max(v[2]) + Vec3::splat(TAM + 1e-4));
        for k in 0..3 {
            let i = t[k] as usize;
            tran[i] = tran[i].min(tran_tia(&ds, v[k], n[k], &[v[k]]));
        }
        let m = mau(&v, chia(&v)).into_iter().map(|(q, b)| tran_tia(&ds, q, (n[0] * b[0] + n[1] * b[1] + n[2] * b[2]).normalize_or_zero(), &v)).fold(NANG_TRAN, f32::min);
        t.iter().for_each(|&i| tran[i as usize] = tran[i as usize].min(m));
    }
    tran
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

/// Cổng (g): với mỗi mảnh võng `vg` và mỗi đỉnh / điểm mẫu của nó, dịch chuyển THẬT D (hình sau − hình trước; điểm mẫu = cùng toạ độ trọng tâm);
/// tia riêng từ vị trí trước theo D/|D| qua tóc HÌNH TRƯỚC (bỏ tam giác chung vị trí đỉnh với chính nhóm) gặp ở t.
/// Trả (vi phạm |D| > t + 0,05 mm, bản chặt |D| > t − KHE_LOP + 0,05 mm, lớn nhất |D| − t (m)).
pub fn kiem_g(v0: &[Vec3], sau: &[Vec3], tam: &[[u32; 3]], vg: &[(usize, [Vec3; 3])]) -> (usize, usize, f32) {
    let tg = tam_giac(v0, tam);
    let (mut vp, mut chat, mut vuot) = (0, 0, f32::MIN);
    for &(ti, _) in vg {
        let t = tam[ti];
        let (v, w) = (t.map(|i| v0[i as usize]), t.map(|i| sau[i as usize]));
        let lo = v[0].min(v[1]).min(v[2]).min(w[0].min(w[1]).min(w[2])) - Vec3::splat(1e-4);
        let hi = v[0].max(v[1]).max(v[2]).max(w[0].max(w[1]).max(w[2])) + Vec3::splat(1e-4);
        let ds = loc(&tg, lo, hi);
        let mut diem: Vec<(Vec3, Vec3, Vec<Vec3>)> = (0..3).map(|k| (v[k], w[k], vec![v[k]])).collect();
        diem.extend(mau(&v, chia(&v)).into_iter().map(|(q, b)| (q, w[0] * b[0] + w[1] * b[1] + w[2] * b[2], v.to_vec())));
        for (a, c, bo) in diem {
            let l = a.distance(c);
            if !(l > DUNG_SAI_G) {
                continue;
            }
            if let Some(tt) = gan_rieng(&ds, a, (c - a) / l, l + KHE_LOP, &bo) {
                vuot = vuot.max(l - tt);
                vp += usize::from(l > tt + DUNG_SAI_G);
                chat += usize::from(l > tt - KHE_LOP + DUNG_SAI_G);
            }
        }
    }
    (vp, chat, vuot)
}
