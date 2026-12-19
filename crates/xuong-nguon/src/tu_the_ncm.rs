//! NGUON-3.3 (phần tư thế) — bước 5–6 của nguồn: Rodrigues, FK quanh khớp đầu, LBS (hệ Python, f64).
//!
//! Đáp án Python: `newcharmorph/_may_numpy_hinh.py` (`xoay_nhieu`, `TuTheNumpy.fk`, `.lbs`, `.dat`).
//! Công thức:
//! - Rodrigues: a = |g|; a < NGUONG_GOC → I; k = g/a; R = I + sin a·[k]× + (1 − cos a)·[k]×² (viết tay như Python).
//! - FK: h_b = khớp[khop_dau[b]] (khop_dau = −1 → 0); T_b(p) = R_b·(p − h_b) + h_b, t_b = h_b − R_b·h_b;
//!   G_b = G_cha ∘ T_b (gốc: T_b), lặp theo thứ tự nguồn như Python. Python ngầm cần cha[b] < b (không thì đọc
//!   G chưa tính); Rust trả `LoiNguon::CayVong` khi cha[b] ≥ b.
//! - LBS: y_i = Σ_b w_ib·G_b(x_i) (trộn ma trận theo đỉnh trước rồi nhân một lần).
//!
//! Kiểm: golden `nguon/tu_the` (5 tư thế + chữ T `tham_so_makima_chu_T.json`) ≤ 1e-9 m; ≤ 25 ms.

use crate::kieu::{BoXuongNguon, LoiNguon};
use crate::khop::khop_tu_luoi;
use glam::{DAffine3, DMat3, DVec3};

/// |góc| nhỏ hơn ngưỡng → ma trận đơn vị (trùng kernel numba).
pub const NGUONG_GOC: f64 = 1e-12;

/// Rodrigues cho một vectơ trục-góc (công thức từng ô như `xoay_nhieu` Python).
pub fn xoay(g: DVec3) -> DMat3 {
    let a = (g.x * g.x + g.y * g.y + g.z * g.z).sqrt();
    if a < NGUONG_GOC {
        return DMat3::IDENTITY; // NaN không lọt vào đây: đi tiếp ra ma trận NaN như Python
    }
    let k = g / a;
    let (kx, ky, kz) = (k.x, k.y, k.z);
    let (s, q) = (a.sin(), 1.0 - a.cos());
    // Hàng i, cột j = R[i][j]; DMat3 lưu theo cột.
    DMat3::from_cols(
        DVec3::new(1.0 - q * (ky * ky + kz * kz), q * kx * ky + s * kz, q * kx * kz - s * ky),
        DVec3::new(q * kx * ky - s * kz, 1.0 - q * (kx * kx + kz * kz), q * ky * kz + s * kx),
        DVec3::new(q * kx * kz + s * ky, q * ky * kz - s * kx, 1.0 - q * (kx * kx + ky * ky)),
    )
}

/// Rodrigues cho B vectơ trục-góc.
pub fn xoay_nhieu(goc: &[DVec3]) -> Vec<DMat3> {
    goc.iter().map(|&g| xoay(g)).collect()
}

/// FK quanh khớp đầu: G (B,) từ khớp `c` (J,) và góc (B,).
/// Lỗi: `goc` sai độ dài, `khop_dau` trỏ ra ngoài `c` → `SaiCo`; cha[b] ≥ b → `CayVong`.
pub fn fk(x: &BoXuongNguon, c: &[DVec3], goc: &[DVec3]) -> Result<Vec<DAffine3>, LoiNguon> {
    let b_so = x.so_xuong();
    if goc.len() != b_so {
        return Err(LoiNguon::SaiCo { vat: "góc tư thế (B)".into(), can: b_so, co: goc.len() });
    }
    if x.cha.len() != b_so || x.khop_dau.len() != b_so {
        let co = x.cha.len().min(x.khop_dau.len());
        return Err(LoiNguon::SaiCo { vat: "cha/khop_dau của bộ xương".into(), can: b_so, co });
    }
    let mut g: Vec<DAffine3> = Vec::with_capacity(b_so);
    for (b, &gb) in goc.iter().enumerate() {
        let r = xoay(gb);
        let h = match x.khop_dau[b] {
            j if j < 0 => DVec3::ZERO,
            j => *c.get(j as usize).ok_or(LoiNguon::SaiCo { vat: "khớp (J)".into(), can: j as usize + 1, co: c.len() })?,
        };
        let t = h - r * h;
        let p = x.cha[b];
        let gb = if p < 0 {
            DAffine3::from_mat3_translation(r, t)
        } else {
            let p = p as usize;
            if p >= b {
                return Err(LoiNguon::CayVong);
            }
            let rc = g[p].matrix3;
            DAffine3::from_mat3_translation(rc * r, rc * t + g[p].translation)
        };
        g.push(gb);
    }
    Ok(g)
}

/// LBS nguồn: lưới nghỉ `dinh` (N,) + G (B,) → lưới đã đặt tư thế.
/// Hàng da rỗng → ma trận trộn 0 → (0,0,0), như ma trận trọng số dày của Python.
/// Tiền điều kiện: CSR da nhất quán (d_con_tro đủ N+1, tăng, ≤ nnz; d_xuong < B = `g.len()`) — `doc_ncm::nap`
/// đã kiểm khi nạp. Vi phạm → `debug_assert!` ở bản debug; release coi đỉnh thiếu hàng là (0,0,0), bỏ ô hỏng.
pub fn lbs(x: &BoXuongNguon, g: &[DAffine3], dinh: &[DVec3]) -> Vec<DVec3> {
    let ct = &x.d_con_tro;
    debug_assert!(
        ct.len() > dinh.len()
            && ct.windows(2).all(|c| c[0] <= c[1])
            && ct.last().is_none_or(|&e| e <= x.d_xuong.len() && e <= x.d_trong_so.len())
            && x.d_xuong.iter().all(|&b| (b as usize) < g.len()),
        "lbs: CSR da không nhất quán ({} đỉnh, {} xương)",
        dinh.len(),
        g.len()
    );
    dinh.iter()
        .enumerate()
        .map(|(i, &p)| {
            let (Some(&a), Some(&e)) = (ct.get(i), ct.get(i + 1)) else { return DVec3::ZERO };
            let (mut m, mut t) = (DMat3::ZERO, DVec3::ZERO);
            for o in a..e.min(x.d_xuong.len()).min(x.d_trong_so.len()) {
                if let Some(gb) = g.get(x.d_xuong[o] as usize) {
                    let w = x.d_trong_so[o];
                    m += gb.matrix3 * w;
                    t += gb.translation * w;
                }
            }
            // einsum "nij,nj->ni": Σ_j M_ij·x_j theo j = 0, 1, 2, rồi + t.
            let r = m.transpose();
            DVec3::new(r.x_axis.dot(p), r.y_axis.dot(p), r.z_axis.dot(p)) + t
        })
        .collect()
}

/// Cả bước 4–6: `lbs(fk(khop_tu_luoi(dinh), goc), dinh)`. `dinh` phải đủ N = `x.n_dinh()` đỉnh.
pub fn dat_tu_the(x: &BoXuongNguon, dinh: &[DVec3], goc: &[DVec3]) -> Result<Vec<DVec3>, LoiNguon> {
    if dinh.len() != x.n_dinh() {
        return Err(LoiNguon::SaiCo { vat: "lưới nghỉ (N) so với da bộ xương".into(), can: x.n_dinh(), co: dinh.len() });
    }
    let g = fk(x, &khop_tu_luoi(x, dinh), goc)?;
    Ok(lbs(x, &g, dinh))
}

#[cfg(test)]
#[path = "tu_the_ncm_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "tu_the_ncm_vang.rs"]
mod vang;
