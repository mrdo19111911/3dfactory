//! Tam giác lật: pháp tuyến mới ngược pháp tuyến nghỉ đã xoay theo phần xoay trộn của da.
//! Chuyển từ Python: `soi_do.phap_mat`, `soi_do.xoay_tron`, phần "lat" của `soi_do.lat_va_gian`
//! (bản đáp án: `xuong/vang_py/_sinh_da_do_chi_so.py`). Mọi phép tính bên trong ở f64.
//!
//! Định nghĩa: tam giác t lật khi `<R̄_t · n0_t, n1_t> < 0` (so NGẶT), với n0/n1 = (b−a)×(c−a) KHÔNG chuẩn hoá
//! ở lưới nghỉ/mới, R̄_t = trung bình cộng 3 đỉnh của Σ w·M[xương][:3,:3] (KHÔNG chuẩn hoá thành phép xoay).

use xuong_kieu::kieu::*;

/// Pháp tuyến mặt KHÔNG chuẩn hoá (b−a)×(c−a) (độ dài = 2 × diện tích), f64.
pub fn phap_mat_f64(dinh: &[DVec3], tam: &[[u32; 3]]) -> Vec<DVec3> {
    tam.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            (b - a).cross(c - a)
        })
        .collect()
}

/// Pháp tuyến mặt KHÔNG chuẩn hoá (b−a)×(c−a) (độ dài = 2 × diện tích).
pub fn phap_mat(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    phap_mat_f64(&sang_f64(dinh), tam).iter().map(|n| n.as_vec3()).collect()
}

/// f32 → f64 cho danh sách đỉnh.
pub fn sang_f64(dinh: &[Vec3]) -> Vec<DVec3> {
    dinh.iter().map(|p| p.as_dvec3()).collect()
}

/// Phần xoay 3×3 trộn theo da, f64: R_i = Σ w·M[xương][:3,:3] (trọng số f32 → f64 như Python `astype(float64)`).
/// `da = None` (không xương) → đơn vị cho mọi đỉnh. Hàng da rỗng → ma trận 0 (như Python: tổng rỗng = 0,
/// tam giác chứa đỉnh ấy chỉ còn phần của 2 đỉnh kia).
pub fn xoay_tron_f64(da: Option<&Da>, n_dinh: usize, ma_tran_da: &[DMat4]) -> Vec<DMat3> {
    let Some(da) = da else {
        return vec![DMat3::IDENTITY; n_dinh];
    };
    let m3: Vec<DMat3> = ma_tran_da.iter().map(|m| DMat3::from_mat4(*m)).collect();
    (0..n_dinh)
        .map(|i| {
            let (x, w) = da.hang(i);
            x.iter().zip(w).fold(DMat3::ZERO, |r, (&xi, &wi)| r + m3[xi as usize] * wi as f64)
        })
        .collect()
}

/// Phần xoay 3×3 trộn theo trọng số da của mỗi đỉnh: Σ w · M[xương].
pub fn xoay_tron(nv: &NhanVat, ma_tran_da: &[Mat4]) -> Vec<Mat3> {
    let m: Vec<DMat4> = ma_tran_da.iter().map(|m| m.as_dmat4()).collect();
    xoay_tron_f64(nv.da.as_ref(), nv.dinh.len(), &m).iter().map(|r| r.as_mat3()).collect()
}

/// Mặt nạ lật, f64: `xoay` = kết quả `xoay_tron_f64` (theo đỉnh), `dinh_nghi`/`dinh_moi` = lưới nghỉ/mới.
pub fn mat_na_lat_f64(dinh_nghi: &[DVec3], xoay: &[DMat3], dinh_moi: &[DVec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let (n0, n1) = (phap_mat_f64(dinh_nghi, tam), phap_mat_f64(dinh_moi, tam));
    tam.iter()
        .zip(n0.iter().zip(&n1))
        .map(|(t, (a, b))| {
            let r_tb = (xoay[t[0] as usize] + xoay[t[1] as usize] + xoay[t[2] as usize]) * (1.0 / 3.0);
            (r_tb * *a).dot(*b) < 0.0
        })
        .collect()
}

/// Mặt nạ lật theo tam giác của `tam` (cho XEM tô màu): R_tb(tam) · n_nghi · n_moi < 0.
pub fn mat_na_lat(nv: &NhanVat, ma_tran_da: &[Mat4], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let m: Vec<DMat4> = ma_tran_da.iter().map(|m| m.as_dmat4()).collect();
    let xoay = xoay_tron_f64(nv.da.as_ref(), nv.dinh.len(), &m);
    mat_na_lat_f64(&sang_f64(&nv.dinh), &xoay, &sang_f64(dinh_moi), tam)
}

/// Số tam giác lật.
pub fn dem_lat(nv: &NhanVat, ma_tran_da: &[Mat4], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> u32 {
    mat_na_lat(nv, ma_tran_da, dinh_moi, tam).iter().filter(|&&b| b).count() as u32
}
