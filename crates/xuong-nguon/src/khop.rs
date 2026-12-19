//! NGUON-3.3 (phần khớp) — bước 4: khớp j = Σ k_trong_so·đỉnh[k_chi_so] + k_lech[j] (hệ Python, f64).
//!
//! Đáp án Python: `bo_xuong/tu_ncm.py::khop_tu_luoi`, `newcharmorph/_may_numpy_hinh.py::TuTheNumpy.khop`
//! (hàng rỗng → chỉ k_lech). Cộng theo thứ tự ô như `np.bincount` (bắt đầu từ 0, rồi + k_lech).
//! J = `k_con_tro.len() − 1`.
//!
//! Tiền điều kiện: CSR khớp nhất quán (con_tro tăng, ≤ nnz; k_chi_so < N; k_lech đủ J) — `doc_ncm::nap` đã kiểm
//! khi nạp. Vi phạm → `debug_assert!` ở bản debug; release bỏ qua ô hỏng (thiếu k_lech coi như 0), không panic.
//! Kiểm: golden `nguon/tu_the` khớp ≤ 1e-9.

use crate::kieu::BoXuongNguon;
use glam::DVec3;

/// (J,) toạ độ khớp tính từ lưới `dinh` (N,).
pub fn khop_tu_luoi(x: &BoXuongNguon, dinh: &[DVec3]) -> Vec<DVec3> {
    debug_assert!(
        x.k_con_tro.windows(2).all(|c| c[0] <= c[1])
            && x.k_con_tro.last().is_none_or(|&e| e <= x.k_chi_so.len() && e <= x.k_trong_so.len())
            && x.k_chi_so.iter().all(|&i| (i as usize) < dinh.len())
            && x.k_lech.len() + 1 >= x.k_con_tro.len(),
        "khop_tu_luoi: CSR khớp không nhất quán với lưới {} đỉnh",
        dinh.len()
    );
    x.k_con_tro
        .windows(2)
        .enumerate()
        .map(|(j, c)| {
            let mut s = DVec3::ZERO;
            for o in c[0]..c[1].min(x.k_chi_so.len()) {
                if let (Some(p), Some(&w)) = (dinh.get(x.k_chi_so[o] as usize), x.k_trong_so.get(o)) {
                    s += *p * w;
                }
            }
            s + x.k_lech.get(j).copied().unwrap_or(DVec3::ZERO)
        })
        .collect()
}
