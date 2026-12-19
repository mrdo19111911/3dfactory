//! XUAT-5.4 (phần 1b) — gộp một `HoatAnhRut` (mỗi kênh một trục thời gian) về MỘT trục thời gian chung để ghi
//! qua `xuong_xuat::hoat_anh::ghi` (mỗi `HoatAnhXuat` chỉ có một accessor thời gian).
//!
//! Trục chung = hợp các mốc giữ của mọi kênh (đều là mốc của lưới gốc nên so bằng nhau chính xác). Mỗi kênh
//! được lấy mẫu lại tại các mốc đó TỪ CHÍNH nội suy của nó (lerp/slerp) → đường nội suy không đổi, nên sai số so
//! với lưới gốc vẫn ≤ ngưỡng rút khoá. Một lượt hai con trỏ mỗi kênh: O(Σ kênh · số mốc chung).

use crate::kieu::{HoatAnhRut, HoatAnhXuat, LoiXuat};

/// Với mỗi mốc của `truc` (tăng dần) trả (chỉ số đoạn j, tỉ lệ u ∈ [0,1)): u = 0 nghĩa là đúng khoá j.
fn vi_tri(tg: &[f32], truc: &[f32]) -> Vec<(usize, f32)> {
    let mut j = 0;
    truc.iter()
        .map(|&t| {
            while j + 1 < tg.len() && tg[j + 1] <= t {
                j += 1;
            }
            if j + 1 >= tg.len() || tg[j] >= t {
                (j, 0.0)
            } else {
                (j, ((t as f64 - tg[j] as f64) / (tg[j + 1] as f64 - tg[j] as f64)) as f32)
            }
        })
        .collect()
}

/// Lấy mẫu lại kênh (tg, gt) tại `truc` bằng phép nội suy `noi(a, b, u)`.
fn mau_lai<T: Copy>(tg: &[f32], gt: &[T], truc: &[f32], noi: impl Fn(T, T, f32) -> T) -> Vec<T> {
    vi_tri(tg, truc).into_iter().map(|(j, u)| if u == 0.0 { gt[j] } else { noi(gt[j], gt[j + 1], u) }).collect()
}

/// Gộp `r` (rút từ `ha`) về trục chung. `ha` chỉ cung cấp `thong_ke` (số khung được cập nhật) và tên.
pub fn hop_truc(ha: &HoatAnhXuat, r: &HoatAnhRut) -> Result<HoatAnhXuat, LoiXuat> {
    let mut truc: Vec<f32> = r.xoay.iter().flat_map(|k| k.thoi_gian.iter().copied()).collect();
    truc.extend(r.tinh_tien.iter().flat_map(|k| k.thoi_gian.iter().copied()));
    truc.extend(r.hinh.iter().flat_map(|k| k.thoi_gian.iter().copied()));
    truc.sort_by(f32::total_cmp);
    truc.dedup();
    lay_mau_tai(ha, r, truc)
}

/// Lấy mẫu `r` tại các mốc `truc` (tăng dần, nằm trong khoảng thời gian của từng kênh) → `HoatAnhXuat` một trục.
/// Dùng cho `hop_truc` (trục = hợp mốc giữ) và cho phép đo lệch lưới (trục = mọi khung gốc).
pub fn lay_mau_tai(ha: &HoatAnhXuat, r: &HoatAnhRut, truc: Vec<f32>) -> Result<HoatAnhXuat, LoiXuat> {
    if truc.is_empty() {
        return Err(LoiXuat::DauVaoSai(format!("hoạt ảnh '{}': không kênh nào sau khi rút khoá", ha.ten)));
    }
    let xoay = r.xoay.iter().map(|k| (k.nut, mau_lai(&k.thoi_gian, &k.gia_tri, &truc, |a, b, u| a.slerp(b, u)))).collect();
    let tinh_tien = r.tinh_tien.iter().map(|k| (k.nut, mau_lai(&k.thoi_gian, &k.gia_tri, &truc, |a, b, u| a.lerp(b, u)))).collect();
    let hinh = r.hinh.as_ref().map(|k| {
        let h = k.gia_tri.len() / k.thoi_gian.len().max(1);
        let mut w = Vec::with_capacity(truc.len() * h);
        for (j, u) in vi_tri(&k.thoi_gian, &truc) {
            let (a, b) = (&k.gia_tri[j * h..(j + 1) * h], &k.gia_tri[(j + 1).min(k.thoi_gian.len() - 1) * h..][..h]);
            w.extend(a.iter().zip(b).map(|(x, y)| if u == 0.0 { *x } else { x + (y - x) * u }));
        }
        w
    });
    let mut thong_ke = ha.thong_ke.clone();
    thong_ke.so_khung = truc.len() as u32;
    Ok(HoatAnhXuat { ten: ha.ten.clone(), thoi_gian: truc, xoay, tinh_tien, hinh, thong_ke })
}
