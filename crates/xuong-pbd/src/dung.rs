//! Dựng vải từ lưới tam giác (VAI-1.1): cạnh → ràng buộc kéo, cặp tam giác kề → ràng buộc uốn,
//! khối lượng mỗi đỉnh = 1/3 diện tích các tam giác chứa nó × mật độ.
//!
//! Thứ tự XÁC ĐỊNH (bắt buộc, để lặp lại bit):
//! - Cạnh: mỗi cạnh (min, max) một lần, sắp tăng dần theo (min, max); `RangBuocKeo { a: min, b: max }`.
//! - Cặp kề: theo cùng thứ tự cạnh; chỉ cạnh có ĐÚNG 2 tam giác (cạnh biên/không đa tạp bỏ qua);
//!   tam giác có chỉ số nhỏ hơn là tam giác 1; `p` theo quy ước ở `kieu.rs`.
//! - `mem` của ràng buộc sinh ra = 0; `goc0` = góc nhị diện CÓ DẤU lúc dựng (`uon::goc_nhi_dien`, phẳng = 0).
//! - Vai: x = dinh, v = 0, w = 1/m (đỉnh không thuộc tam giác dùng được nào → w = 0).
//!
//! Tam giác BỊ BỎ (`tam_giac_bo`, quyết định của gói sửa sau VAI-1.1): chỉ số lặp, chỉ số ngoài mảng,
//! TRÙNG tập đỉnh với một tam giác đứng trước, hoặc diện tích ≈ 0 (chiều cao < 1e-6 × cạnh dài nhất, hay
//! không hữu hạn). Tam giác bị bỏ KHÔNG góp khối lượng và KHÔNG tham gia cặp kề (không sinh uốn c = d, không
//! cộng đôi khối lượng); cạnh của nó (nếu hai đầu khác nhau) vẫn sinh ràng buộc kéo. Số tam giác bị bỏ
//! trả qua `dung_dem`. Đỉnh có khối lượng 0 → w = 0 (coi như cố định, tránh 1/0 = ∞).

use crate::kieu::{RangBuocKeo, RangBuocUon, Vai, Vec3};
use crate::uon::goc_nhi_dien;

/// Tỉ lệ (2·diện tích)/(cạnh dài nhất)² dưới đó coi tam giác diện tích 0.
const MONG_MIN: f64 = 1e-6;

/// Dựng vải + ràng buộc. `mat_do_kg_m2` > 0.
pub fn dung(dinh: &[Vec3], tam: &[[u32; 3]], mat_do_kg_m2: f32) -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>) {
    let (v, k, u, _) = dung_dem(dinh, tam, mat_do_kg_m2);
    (v, k, u)
}

/// Như `dung`, kèm số tam giác bị bỏ (xem đầu file).
pub fn dung_dem(dinh: &[Vec3], tam: &[[u32; 3]], mat_do_kg_m2: f32) -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>, u32) {
    let n = dinh.len();
    let bo = tam_giac_bo(dinh, tam);
    let loc: Vec<[u32; 3]> = tam.iter().zip(&bo).filter(|(_, &b)| !b).map(|(t, _)| *t).collect();
    let m = khoi_luong(dinh, tam, mat_do_kg_m2);
    let w = m.iter().map(|&mi| if mi > 0.0 && mi.is_finite() { 1.0 / mi } else { 0.0 }).collect();
    let keo = canh(tam)
        .into_iter()
        .filter(|&(a, b)| (a as usize) < n && (b as usize) < n)
        .map(|(a, b)| RangBuocKeo { a, b, l0: do_dai(dinh[a as usize], dinh[b as usize]), mem: 0.0 })
        .collect();
    let uon = cap_ke(&loc)
        .into_iter()
        .map(|p| RangBuocUon { p, goc0: goc_nhi_dien(dinh, p), mem: 0.0 })
        .collect();
    let so_bo = bo.iter().filter(|&&b| b).count() as u32;
    (Vai { x: dinh.to_vec(), v: vec![Vec3::ZERO; n], w }, keo, uon, so_bo)
}

/// Độ dài |a − b| tính f64 rồi ép f32.
fn do_dai(a: Vec3, b: Vec3) -> f32 {
    let (dx, dy, dz) = (a.x as f64 - b.x as f64, a.y as f64 - b.y as f64, a.z as f64 - b.z as f64);
    (dx * dx + dy * dy + dz * dz).sqrt() as f32
}

/// Tam giác có ba chỉ số khác nhau.
fn hop_le(t: &[u32; 3]) -> bool {
    t[0] != t[1] && t[1] != t[2] && t[0] != t[2]
}

/// Cờ "trùng tập đỉnh với tam giác đứng trước" (sắp xếp xác định, không HashMap).
fn trung_lap(tam: &[[u32; 3]]) -> Vec<bool> {
    let mut ds: Vec<([u32; 3], usize)> = tam
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let mut s = *t;
            s.sort_unstable();
            (s, i)
        })
        .collect();
    ds.sort_unstable();
    let mut kq = vec![false; tam.len()];
    for k in 1..ds.len() {
        if ds[k].0 == ds[k - 1].0 {
            kq[ds[k].1] = true;
        }
    }
    kq
}

/// 2·diện tích và bình phương cạnh dài nhất (f64).
fn hai_dien_tich(a: Vec3, b: Vec3, c: Vec3) -> (f64, f64) {
    let d = |p: Vec3, q: Vec3| [p.x as f64 - q.x as f64, p.y as f64 - q.y as f64, p.z as f64 - q.z as f64];
    let (e1, e2, e3) = (d(b, a), d(c, a), d(c, b));
    let cx = e1[1] * e2[2] - e1[2] * e2[1];
    let cy = e1[2] * e2[0] - e1[0] * e2[2];
    let cz = e1[0] * e2[1] - e1[1] * e2[0];
    let bp = |e: [f64; 3]| e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
    ((cx * cx + cy * cy + cz * cz).sqrt(), bp(e1).max(bp(e2)).max(bp(e3)))
}

/// Cờ bỏ cho từng tam giác (xem đầu file).
pub fn tam_giac_bo(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let trung = trung_lap(tam);
    tam.iter()
        .zip(trung)
        .map(|(t, tr)| {
            if tr || !hop_le(t) || t.iter().any(|&i| i as usize >= dinh.len()) {
                return true;
            }
            let (a2, l2) = hai_dien_tich(dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
            !(a2.is_finite() && l2.is_finite() && a2 > MONG_MIN * l2)
        })
        .collect()
}

/// Mọi nửa cạnh (min, max, chỉ số tam giác), đã sắp tăng dần — nền chung cho `canh` và `cap_ke`.
/// `chi_hop_le`: bỏ tam giác có chỉ số lặp hoặc trùng tập đỉnh với tam giác trước (dùng khi đếm cặp kề).
fn nua_canh(tam: &[[u32; 3]], chi_hop_le: bool) -> Vec<(u32, u32, u32)> {
    let trung = if chi_hop_le { trung_lap(tam) } else { vec![false; tam.len()] };
    let mut ds = Vec::with_capacity(tam.len() * 3);
    for (ti, t) in tam.iter().enumerate() {
        if chi_hop_le && (!hop_le(t) || trung[ti]) {
            continue;
        }
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if a != b {
                ds.push((a.min(b), a.max(b), ti as u32));
            }
        }
    }
    ds.sort_unstable();
    ds.dedup();
    ds
}

/// Danh sách cạnh (min, max), mỗi cạnh một lần, sắp tăng dần.
pub fn canh(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut ds: Vec<(u32, u32)> = nua_canh(tam, false).into_iter().map(|(a, b, _)| (a, b)).collect();
    ds.dedup();
    ds
}

/// Các bộ [a, b, c, d] của cặp tam giác kề (quy ước `kieu.rs`), theo thứ tự cạnh của `canh`.
/// Bỏ tam giác chỉ số lặp/trùng lặp (không cần toạ độ); lọc diện tích 0 do `dung_dem` làm trước.
pub fn cap_ke(tam: &[[u32; 3]]) -> Vec<[u32; 4]> {
    let ds = nua_canh(tam, true);
    let mut kq = Vec::new();
    let mut i = 0;
    while i < ds.len() {
        let mut j = i + 1;
        while j < ds.len() && ds[j].0 == ds[i].0 && ds[j].1 == ds[i].1 {
            j += 1;
        }
        if j - i == 2 {
            let (t1, t2) = (&tam[ds[i].2 as usize], &tam[ds[i + 1].2 as usize]);
            let p = bo_bon(t1, t2, ds[i].0, ds[i].1);
            if p[2] != p[3] {
                kq.push(p);
            }
        }
        i = j;
    }
    kq
}

/// Bộ [a, b, c, d]: a→b theo chiều quấn của t1, c = đỉnh còn lại của t1, d = đỉnh còn lại của t2.
fn bo_bon(t1: &[u32; 3], t2: &[u32; 3], u: u32, v: u32) -> [u32; 4] {
    let mut p = [u, v, 0, 0];
    for k in 0..3 {
        let (x, y) = (t1[k], t1[(k + 1) % 3]);
        if (x == u && y == v) || (x == v && y == u) {
            p = [x, y, t1[(k + 2) % 3], 0];
        }
    }
    p[3] = *t2.iter().find(|&&q| q != u && q != v).unwrap_or(&t2[0]);
    p
}

/// Khối lượng mỗi đỉnh (kg) = Σ (diện tích tam giác KHÔNG bị bỏ chứa đỉnh / 3) × mật độ; tính f64 rồi ép f32.
pub fn khoi_luong(dinh: &[Vec3], tam: &[[u32; 3]], mat_do_kg_m2: f32) -> Vec<f32> {
    let mut m = vec![0.0f64; dinh.len()];
    let rho = mat_do_kg_m2 as f64;
    for (t, bo) in tam.iter().zip(tam_giac_bo(dinh, tam)) {
        if bo {
            continue;
        }
        let (a2, _) = hai_dien_tich(dinh[t[0] as usize], dinh[t[1] as usize], dinh[t[2] as usize]);
        for &i in t {
            m[i as usize] += 0.5 * a2 * rho / 3.0;
        }
    }
    m.into_iter().map(|x| x as f32).collect()
}
