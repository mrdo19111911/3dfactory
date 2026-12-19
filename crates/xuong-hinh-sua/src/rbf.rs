//! Nội suy RBF Gauss + giải hệ n×n đối xứng xác định dương bằng Cholesky TỰ VIẾT (f64).
//! Hệ: Φ·C = Y, Φ[a,b] = φ(|tam_a − tam_b|), Y = [0; I] (tâm 0 = nghỉ → mọi hình 0; tâm i+1 → hình i = 1).

use crate::kieu::{LoiHinhSua, Rbf, TOI_DA_TAM};

/// Phân tích A = L·Lᵀ tại chỗ (A n×n hàng, chỉ đọc nửa dưới); ra L ở nửa dưới. A không xác định dương → Err(hàng).
pub fn cholesky(a: &mut [f64], n: usize) -> Result<(), LoiHinhSua> {
    for j in 0..n {
        let mut d = a[j * n + j];
        for k in 0..j {
            d -= a[j * n + k] * a[j * n + k];
        }
        // trụ ≤ 1e-12·A[j,j] coi như suy biến (tâm trùng cho trụ ~1e-16 thay vì đúng 0)
        if d.is_nan() || d <= 1e-12 * a[j * n + j].abs() || !d.is_finite() {
            return Err(LoiHinhSua::KhongXacDinhDuong { hang: j });
        }
        let d = d.sqrt();
        a[j * n + j] = d;
        for i in j + 1..n {
            let mut s = a[i * n + j];
            for k in 0..j {
                s -= a[i * n + k] * a[j * n + k];
            }
            a[i * n + j] = s / d;
        }
        for i in 0..j {
            a[i * n + j] = 0.0;
        }
    }
    Ok(())
}

/// Giải L·Lᵀ·x = b tại chỗ (`b` dài n), `l` = kết quả `cholesky`.
pub fn giai_cholesky(l: &[f64], n: usize, b: &mut [f64]) {
    for i in 0..n {
        let mut s = b[i];
        for k in 0..i {
            s -= l[i * n + k] * b[k];
        }
        b[i] = s / l[i * n + i];
    }
    for i in (0..n).rev() {
        let mut s = b[i];
        for k in i + 1..n {
            s -= l[k * n + i] * b[k];
        }
        b[i] = s / l[i * n + i];
    }
}

fn kc(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// σ mặc định: trung bình khoảng cách tới tâm gần nhất (≥ 1e-6). Đủ hẹp để Φ điều kiện tốt, đủ rộng để nội suy mượt.
pub fn sigma_mac_dinh(tam: &[[f64; 3]]) -> f64 {
    if tam.len() < 2 {
        return 1.0;
    }
    let s: f64 = tam
        .iter()
        .enumerate()
        .map(|(i, a)| tam.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| kc(a, b)).fold(f64::INFINITY, f64::min))
        .sum();
    (s / tam.len() as f64).max(1e-6)
}

impl Rbf {
    /// Dựng RBF qua `tam` (tâm 0 = nghỉ), `so_hinh = tam.len() − 1`; `sigma` None → `sigma_mac_dinh`.
    pub fn dung(tam: Vec<[f64; 3]>, sigma: Option<f64>) -> Result<Rbf, LoiHinhSua> {
        let m = tam.len();
        if m > TOI_DA_TAM {
            return Err(LoiHinhSua::QuaNhieuTam { khop: usize::MAX, so: m });
        }
        let sigma = sigma.unwrap_or_else(|| sigma_mac_dinh(&tam));
        let n = m.saturating_sub(1);
        let mut phi = vec![0.0; m * m];
        for a in 0..m {
            for b in 0..m {
                phi[a * m + b] = (-(kc(&tam[a], &tam[b]) / sigma).powi(2)).exp();
            }
        }
        cholesky(&mut phi, m)?;
        let mut he_so = vec![0.0; m * n];
        let mut cot = vec![0.0; m];
        for i in 0..n {
            cot.iter_mut().enumerate().for_each(|(k, c)| *c = if k == i + 1 { 1.0 } else { 0.0 });
            giai_cholesky(&phi, m, &mut cot);
            for k in 0..m {
                he_so[k * n + i] = cot[k];
            }
        }
        cot.iter_mut().enumerate().for_each(|(k, c)| *c = f64::from(k == 0));
        giai_cholesky(&phi, m, &mut cot);
        Ok(Rbf { tam, sigma, so_hinh: n, he_so, he_so_nghi: cot })
    }

    /// Trọng số mọi hình tại `x` vào `ra` (dài ≥ so_hinh). Không cấp phát.
    pub fn trong_so(&self, x: &[f64; 3], ra: &mut [f64]) {
        let (m, n) = (self.tam.len(), self.so_hinh);
        let mut phi = [0.0f64; TOI_DA_TAM];
        for k in 0..m {
            phi[k] = (-(kc(x, &self.tam[k]) / self.sigma).powi(2)).exp();
        }
        for (i, r) in ra.iter_mut().take(n).enumerate() {
            *r = (0..m).map(|k| self.he_so[k * n + i] * phi[k]).sum();
        }
    }

    /// Trọng số ÁP (không bật quá tay ngoài mẫu): hàm cơ sở của MỌI tâm (kể cả nghỉ) kẹp vào [0, 1] rồi chuẩn hoá
    /// tổng = 1 (tổ hợp lồi: giữa hai mẫu có sửa thì đủ sửa, giữa nghỉ và mẫu thì mờ dần, không trọng số âm, không
    /// cộng dồn hai hình quá tay); xa mọi tâm hơn σ thì mờ dần về 0 (× exp(−((d − σ)/σ)²)). Tại tâm mẫu hàm cơ sở
    /// vốn một-nóng nên không đổi (áp lại tại mẫu vẫn đúng đích).
    pub fn trong_so_ap(&self, x: &[f64; 3], ra: &mut [f64]) {
        self.trong_so(x, ra);
        let ra = &mut ra[..self.so_hinh];
        let (mut w0, mut d_min) = (0.0, f64::INFINITY);
        for (k, t) in self.tam.iter().enumerate() {
            let d = kc(x, t);
            d_min = d_min.min(d);
            w0 += self.he_so_nghi.get(k).copied().unwrap_or(0.0) * (-(d / self.sigma).powi(2)).exp();
        }
        ra.iter_mut().for_each(|w| *w = w.clamp(0.0, 1.0));
        let tong = w0.clamp(0.0, 1.0) + ra.iter().sum::<f64>();
        let mo = if d_min > self.sigma { (-((d_min - self.sigma) / self.sigma).powi(2)).exp() } else { 1.0 };
        if tong > 1e-9 {
            ra.iter_mut().for_each(|w| *w *= mo / tong);
        }
    }
}
