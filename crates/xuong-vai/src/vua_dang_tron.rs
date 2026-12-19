//! Phần làm trơn của vừa dáng (VAI-2.3): kề đỉnh CSR từ tam giác + làm trơn có neo (screened Laplacian,
//! Jacobi) một trường vô hướng trên lưới. Thứ tự cố định (cạnh sắp xếp, Jacobi ghi bộ đệm mới) → lặp lại bit.

use crate::kieu::Vec3;

/// Kề đỉnh dạng CSR: láng giềng của đỉnh i = `ke[dau[i]..dau[i + 1]]` (tăng dần, không trùng).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeDinh {
    pub dau: Vec<u32>,
    pub ke: Vec<u32>,
}

impl KeDinh {
    /// Dựng từ tam giác; chỉ số ngoài `[0, so_dinh)` và cạnh suy biến (a == b) bị bỏ qua.
    pub fn moi(so_dinh: usize, tam: &[[u32; 3]]) -> KeDinh {
        let mut canh: Vec<(u32, u32)> = Vec::with_capacity(tam.len() * 6);
        for t in tam {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if a != b && (a as usize) < so_dinh && (b as usize) < so_dinh {
                    canh.push((a, b));
                    canh.push((b, a));
                }
            }
        }
        canh.sort_unstable();
        canh.dedup();
        let mut dau = vec![0u32; so_dinh + 1];
        for &(a, _) in &canh {
            dau[a as usize + 1] += 1;
        }
        for i in 0..so_dinh {
            dau[i + 1] += dau[i];
        }
        KeDinh { dau, ke: canh.into_iter().map(|c| c.1).collect() }
    }

    /// Láng giềng của đỉnh i.
    pub fn cua(&self, i: usize) -> &[u32] {
        &self.ke[self.dau[i] as usize..self.dau[i + 1] as usize]
    }
}

/// Độ dài cạnh trung bình (mỗi cạnh tính một lần, cộng f64 theo thứ tự); bỏ cạnh có đầu không hữu hạn.
/// Không có cạnh hữu hạn → 0.
pub fn canh_trung_binh(dinh: &[Vec3], ke: &KeDinh) -> f32 {
    let (mut tong, mut dem) = (0.0f64, 0u64);
    for i in 0..dinh.len() {
        for &j in ke.cua(i) {
            if (j as usize) > i {
                let l = (dinh[j as usize] - dinh[i]).length();
                if l.is_finite() {
                    tong += l as f64;
                    dem += 1;
                }
            }
        }
    }
    if dem == 0 { 0.0 } else { (tong / dem as f64) as f32 }
}

/// Số bước Jacobi và hệ số neo α cho bán kính trơn `r` (m) trên lưới có cạnh trung bình `l` (m):
/// độ dài trơn của hệ neo ≈ l·√(bậc/α) = r ⇒ α = bậc·(l/r)²; số bước ≈ 2·(r/l)², kẹp [4, `buoc_max`].
pub fn tham_so_tron(l: f32, r: f32, bac_tb: f32, buoc_max: u32) -> (f32, u32) {
    if !(l > 0.0) || !(r > 0.0) {
        return (1.0, 0);
    }
    let q = r / l;
    let alpha = bac_tb.max(1.0) / (q * q);
    let buoc = (2.0 * q * q).ceil().clamp(4.0, buoc_max.max(4) as f32) as u32;
    (alpha, buoc)
}

/// Làm trơn có neo một trường véc-tơ (từng thành phần qua `tron_co_neo`).
pub fn tron_vec(u0: &[Vec3], w: &[f32], ke: &KeDinh, alpha: f32, buoc: u32) -> Vec<Vec3> {
    let c = |k: usize| tron_co_neo(&u0.iter().map(|v| v[k]).collect::<Vec<f32>>(), w, ke, alpha, buoc);
    let (x, y, z) = (c(0), c(1), c(2));
    (0..u0.len()).map(|i| Vec3::new(x[i], y[i], z[i])).collect()
}

/// Làm trơn có neo: s_i ← (α·w_i·s0_i + Σ_j s_j) / (α·w_i + bậc_i), `buoc` bước Jacobi, bắt đầu từ s0.
/// `w_i` = 0 (đỉnh không có số liệu) → giá trị lấp từ láng giềng (điều hoà, khởi đầu = trung bình phần neo);
/// đỉnh cô lập không số liệu → 0.
/// Trường đều (mọi s0 bằng nhau, mọi w = 1) là điểm bất động.
pub fn tron_co_neo(s0: &[f32], w: &[f32], ke: &KeDinh, alpha: f32, buoc: u32) -> Vec<f32> {
    // Đỉnh không neo bắt đầu từ trung bình các giá trị neo (cộng f64 theo thứ tự) để Jacobi hội tụ nhanh.
    let (tong, dem) = s0.iter().zip(w).filter(|p| *p.1 > 0.0).fold((0.0f64, 0u64), |a, p| (a.0 + *p.0 as f64, a.1 + 1));
    let tb = if dem == 0 { 0.0 } else { (tong / dem as f64) as f32 };
    let mut s: Vec<f32> = s0.iter().zip(w).map(|(&v, &wi)| if wi > 0.0 { v } else { tb }).collect();
    let mut moi = vec![0.0f32; s.len()];
    for _ in 0..buoc {
        for i in 0..s.len() {
            let lg = ke.cua(i);
            let neo = alpha * w[i];
            let mau = neo + lg.len() as f32;
            moi[i] = if mau > 0.0 {
                let tong: f32 = lg.iter().map(|&j| s[j as usize]).sum();
                (if neo > 0.0 { neo * s0[i] } else { 0.0 } + tong) / mau
            } else {
                0.0
            };
        }
        std::mem::swap(&mut s, &mut moi);
    }
    s
}
