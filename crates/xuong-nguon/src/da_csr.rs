//! NGUON-4.4 — CSR da nguồn → `Da` lõi: đổi chỉ số xương, giữ K lớn nhất (sắp ỔN ĐỊNH), chuẩn hoá, phần cắt.
//!
//! Đáp án Python: `bo_xuong/tu_ncm.py::da_tu_csr`. Công thức (mỗi đỉnh, ô theo thứ tự CSR nguồn):
//! - Xương mới = doi_chi_so[xương cũ] (nếu có). Sắp ô theo trọng số GIẢM, giữ thứ tự gốc khi bằng
//!   (= `np.argsort(-w, kind="stable")`; đỉnh có < rộng ô được đệm 0 ở cuối trước khi sắp).
//! - w /= Σw; cat[k] = max_đỉnh Σ_{j ≥ k} w_j với k ∈ {4, 8, K} (k ≥ rộng → 0).
//! - K = 0: không cắt (K = số ô lớn nhất), cat.k = 0. Giữ K ô đầu, chuẩn hoá lại; ô trọng số không dương BỎ khỏi
//!   CSR (Python đặt chỉ số 0 — ở CSR lõi thì không lưu ô đó; điều kiện giữ là w > 0, như `_sinh_loi_fk._csr`).
//! - Trọng số ép f32 SAU khi chuẩn hoá ở f64.
//!
//! Khác Python: đỉnh có Σw = 0 (Python ra NaN) → hàng rỗng (đỉnh đứng yên); CSR hỏng / chỉ số ngoài
//! `doi_chi_so` → `LoiNguon` thay vì lỗi numpy.
//!
//! Kiểm: golden `nguon/da` K ∈ {0, 4, 8}: chỉ số bằng tuyệt đối, trọng số ≤ 1e-6, cat_k4/cat_k8 ≤ 1e-9.

use crate::kieu::{CatDa, LoiNguon};
use std::cmp::Ordering;
use xuong_kieu::kieu::Da;

/// CSR theo đỉnh (`con_tro` N+1, `xuong`, `trong_so`) → (Da, phần cắt). `doi_chi_so[cũ] = mới` nếu xương đã sắp lại.
pub fn da_tu_csr(
    con_tro: &[usize],
    xuong: &[u32],
    trong_so: &[f64],
    k: usize,
    doi_chi_so: Option<&[usize]>,
) -> Result<(Da, CatDa), LoiNguon> {
    kiem_csr(con_tro, xuong, trong_so)?;
    let n = con_tro.len() - 1;
    let dem_max = con_tro.windows(2).map(|c| c[1] - c[0]).max().unwrap_or(0);
    let k_giu = if k == 0 { dem_max.max(1) } else { k };
    let rong = dem_max.max(k_giu);
    let mut cat = CatDa::default();
    let mut da = Da { con_tro: Vec::with_capacity(n + 1), xuong: Vec::new(), trong_so: Vec::new() };
    da.con_tro.push(0);
    let mut hang: Vec<(u32, f64)> = Vec::with_capacity(rong);
    for i in 0..n {
        hang.clear();
        for j in con_tro[i]..con_tro[i + 1] {
            hang.push((doi(xuong[j], doi_chi_so)?, trong_so[j]));
        }
        hang.resize(rong, (0, 0.0));
        // Sắp ổn định theo −w tăng dần (= w giảm, bằng nhau giữ thứ tự CSR).
        hang.sort_by(|a, b| (-a.1).partial_cmp(&-b.1).unwrap_or(Ordering::Equal));
        let tong: f64 = hang.iter().map(|o| o.1).sum();
        if tong != 0.0 && tong.is_finite() {
            for o in hang.iter_mut() {
                o.1 /= tong;
            }
            let duoi = |tu: usize| if tu < rong { hang[tu..].iter().map(|o| o.1).sum::<f64>() } else { 0.0 };
            cat.k4 = cat.k4.max(duoi(4));
            cat.k8 = cat.k8.max(duoi(8));
            if k != 0 {
                cat.k = cat.k.max(duoi(k));
            }
            let tong_k: f64 = hang[..k_giu].iter().map(|o| o.1).sum();
            // Chỉ hàng có Σ top-K bằng 0 hoặc không hữu hạn mới thành rỗng. Hàng toàn âm mà Σ ≠ 0 vẫn được
            // chuẩn hoá (thành dương) và giữ lại, khớp Python. Trọng số không âm và Σ > 0 thì luôn có tong_k > 0.
            let giu = if tong_k != 0.0 && tong_k.is_finite() { &hang[..k_giu] } else { &[][..] };
            for &(x, w) in giu {
                let w = w / tong_k;
                if w > 0.0 {
                    da.xuong.push(x);
                    da.trong_so.push(w as f32);
                }
            }
        }
        da.con_tro.push(u32::try_from(da.xuong.len()).map_err(|_| qua_lon(da.xuong.len()))?);
    }
    Ok((da, cat))
}

fn qua_lon(n: usize) -> LoiNguon {
    LoiNguon::KhongHoTro(format!("da: {n} ô vượt giới hạn u32"))
}

/// Đổi chỉ số xương cũ → mới.
fn doi(x: u32, doi_chi_so: Option<&[usize]>) -> Result<u32, LoiNguon> {
    let Some(d) = doi_chi_so else { return Ok(x) };
    let moi = d.get(x as usize).copied().ok_or_else(|| {
        LoiNguon::KhongHoTro(format!("da: xương {x} ngoài doi_chi_so (dài {})", d.len()))
    })?;
    u32::try_from(moi).map_err(|_| qua_lon(moi))
}

/// CSR hợp lệ: con_tro ≥ 1 phần tử, bắt đầu 0, không giảm, kết thúc = |xuong| = |trong_so|.
fn kiem_csr(con_tro: &[usize], xuong: &[u32], trong_so: &[f64]) -> Result<(), LoiNguon> {
    let (Some(&dau), Some(&cuoi)) = (con_tro.first(), con_tro.last()) else {
        return Err(LoiNguon::SaiCo { vat: "da: con_tro (N+1)".into(), can: 1, co: 0 });
    };
    if dau != 0 {
        return Err(LoiNguon::KhongHoTro(format!("da: con_tro[0] = {dau}, cần 0")));
    }
    if let Some(i) = con_tro.windows(2).position(|c| c[1] < c[0]) {
        return Err(LoiNguon::KhongHoTro(format!("da: con_tro giảm ở đỉnh {i}")));
    }
    for (vat, co) in [("da: xuong", xuong.len()), ("da: trong_so", trong_so.len())] {
        if co != cuoi {
            return Err(LoiNguon::SaiCo { vat: vat.into(), can: cuoi, co });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "da_csr_vang.rs"]
mod vang;
