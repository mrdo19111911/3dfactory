//! Cắt k cho cổng: dựng nhân vật đã cắt (gọi `xuong_da::cat_k` qua chữ ký công khai) và đo chỉ số cắt k toàn cục.
//! "w cắt" = NGHĨA GỐC của bảng A: phần trọng số bị BỎ KHỎI HÀNG lớn nhất trên một đỉnh (xương có trong hàng gốc
//! mà không còn trong hàng đã cắt; tỉ lệ so với tổng hàng gốc) — kể cả phần luật cắt đã dồn sang xương họ hàng.
//! Cùng nghĩa với số thứ hai `xuong_da::cat_k` trả (`ThongKeCat::bo_max`); ở đây tính lại từ hai da để cổng không
//! phụ thuộc chữ ký hàm cắt.

use xuong_kieu::kieu::*;

/// Bản sao `nv` với da cắt còn `k` xương/đỉnh (`k = 0` hoặc không có da → bản sao nguyên).
pub fn cat_nhan_vat(nv: &NhanVat, k: usize) -> NhanVat {
    let mut ra = nv.clone();
    if k > 0 {
        if let Some(da) = nv.da.as_ref() {
            ra.da = Some(xuong_da::kieu::cat_k(da, &nv.khung, k).0);
        }
    }
    ra
}

/// Phần trọng số bỏ khỏi hàng lớn nhất trên một đỉnh (0..1) giữa da gốc `goc` và da đã cắt `cat`.
pub fn w_bo_max(goc: &Da, cat: &Da) -> f32 {
    let mut m = 0f64;
    for v in 0..goc.so_dinh().min(cat.so_dinh()) {
        let ((xg, wg), (xc, _)) = (goc.hang(v), cat.hang(v));
        let tong: f64 = wg.iter().map(|&w| w.max(0.0) as f64).sum();
        if tong <= 0.0 {
            continue;
        }
        let bo: f64 = xg.iter().zip(wg).filter(|(x, _)| !xc.contains(x)).map(|(_, &w)| w.max(0.0) as f64).sum();
        m = m.max(bo / tong);
    }
    m as f32
}

/// Lệch lớn nhất (mm) giữa LBS da cắt và LBS da đủ với ma trận da `m` (`x`, `y` = bộ nhớ tạm).
pub fn lech_cat_mm(da: &Da, da_cat: &Da, m: &[Mat4], dinh: &[Vec3], x: &mut Vec<Vec3>, y: &mut Vec<Vec3>) -> f32 {
    for b in [&mut *x, &mut *y] {
        b.clear();
        b.resize(dinh.len(), Vec3::ZERO);
    }
    xuong_da::kieu::lbs_csr(da, m, dinh, x);
    xuong_da::kieu::lbs_csr(da_cat, m, dinh, y);
    x.iter().zip(y.iter()).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max) * 1000.0
}
