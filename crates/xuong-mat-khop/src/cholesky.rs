//! Giải hệ đối xứng xác định dương dày đặc A x = b bằng Cholesky (f64, tự viết — không cần `nalgebra`).
//! Độ phức tạp m³/3 nhân–cộng; với m = 6 × số xương chọn (thường ≤ 600) chỉ vài chục ms.

use crate::kieu::LoiMat;

/// Phân tích A = L Lᵀ tại chỗ (A hàng chính, m × m, chỉ đọc tam giác dưới) rồi giải A x = b, ghi x vào `b`.
/// A không xác định dương (trụ ≤ 0 hoặc không hữu hạn) → `Err`.
pub fn giai_cholesky(a: &mut [f64], m: usize, b: &mut [f64]) -> Result<(), LoiMat> {
    if a.len() != m * m || b.len() != m {
        return Err(LoiMat::KichThuoc { vat: "hệ Cholesky".into(), can: m * m, co: a.len() });
    }
    for j in 0..m {
        let lj = a[j * m..j * m + j].to_vec();
        let d = a[j * m + j] - tich(&lj, &lj);
        if !(d > 0.0 && d.is_finite()) {
            return Err(LoiMat::Khac(format!("hệ khớp L3 không xác định dương ở ẩn {j} (trụ {d:e})")));
        }
        let l_jj = d.sqrt();
        a[j * m + j] = l_jj;
        // Cột j phía dưới: L[i][j] = (A[i][j] − Σ_k L[i][k] L[j][k]) / L[j][j], i > j.
        for i in j + 1..m {
            let hang_i = &mut a[i * m..i * m + j + 1];
            let s = tich(&hang_i[..j], &lj);
            hang_i[j] = (hang_i[j] - s) / l_jj;
        }
    }
    // Thế tiến L y = b, thế lùi Lᵀ x = y.
    for i in 0..m {
        let s: f64 = (0..i).map(|k| a[i * m + k] * b[k]).sum();
        b[i] = (b[i] - s) / a[i * m + i];
    }
    for i in (0..m).rev() {
        let s: f64 = (i + 1..m).map(|k| a[k * m + i] * b[k]).sum();
        b[i] = (b[i] - s) / a[i * m + i];
    }
    Ok(())
}

/// Tích vô hướng với 4 tổng riêng (cho phép máy dùng véc-tơ hoá; thứ tự cộng cố định nên vẫn tất định).
/// Vòng trong của Cholesky — chiếm phần lớn thời gian khớp.
fn tich(a: &[f64], b: &[f64]) -> f64 {
    let (ca, cb) = (a.chunks_exact(4), b.chunks_exact(4));
    let du: f64 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    let mut s = [0.0f64; 4];
    for (x, y) in ca.zip(cb) {
        for k in 0..4 {
            s[k] += x[k] * y[k];
        }
    }
    (s[0] + s[1]) + (s[2] + s[3]) + du
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn giai_dung_he_3x3() {
        // A = Mᵀ M + I, x đã biết.
        let a0 = [4.0, 1.0, 0.5, 1.0, 3.0, 0.2, 0.5, 0.2, 2.0];
        let x = [1.0, -2.0, 0.5];
        let mut b: Vec<f64> = (0..3).map(|i| (0..3).map(|k| a0[i * 3 + k] * x[k]).sum()).collect();
        let mut a = a0.to_vec();
        giai_cholesky(&mut a, 3, &mut b).unwrap();
        for k in 0..3 {
            assert!((b[k] - x[k]).abs() < 1e-12, "{b:?}");
        }
    }

    #[test]
    fn bao_loi_khi_khong_xac_dinh_duong() {
        let mut a = vec![1.0, 2.0, 2.0, 1.0];
        let mut b = vec![1.0, 1.0];
        assert!(giai_cholesky(&mut a, 2, &mut b).is_err());
        assert!(giai_cholesky(&mut a, 3, &mut b).is_err());
    }
}
