//! Làm TRƠN độ dời của đẩy áo (VAI-3.6): `DayAoNhanh` đẩy MỖI đỉnh áo độc lập theo pháp tuyến tam giác thân của
//! riêng nó tới khoảng hở `offset`; hai đỉnh kề nhau ở hai bên một nếp (hoặc khi LBS làm áo lút sâu vào thân) bị
//! đẩy khác hướng/khác độ lớn → cạnh áo giãn nhân tạo (cạnh 1–2 mm bị kéo thành chục mm). Luật chung: độ dời
//! δᵢ = (sau đẩy) − (trước đẩy) là trường trơn trên lưới áo → Jacobi `vong` vòng
//! δ ← (1−λ)·δ + λ·trung bình láng giềng, rồi người gọi đẩy lại MỘT lượt (chỉ đỉnh còn vi phạm khoảng hở bị đổi).
//! Thứ tự duyệt cố định, cộng tuần tự → kết quả lặp lại từng bit.

use crate::kieu::Vec3;

/// Kề đỉnh áo (CSR, láng giềng tăng dần) + bộ nhớ nháp, dựng một lần mỗi mảnh.
#[derive(Clone, Debug, Default)]
pub struct MuotDoi {
    ct: Vec<u32>,
    ke: Vec<u32>,
    delta: Vec<Vec3>,
    nhap: Vec<Vec3>,
}

impl MuotDoi {
    /// Từ `n` đỉnh và tam giác của áo (chỉ số ngoài khoảng bị bỏ).
    pub fn moi(n: usize, tam: &[[u32; 3]]) -> MuotDoi {
        let mut canh: Vec<(u32, u32)> = tam.iter().flat_map(|t| (0..3).flat_map(move |k| [(t[k], t[(k + 1) % 3]), (t[(k + 1) % 3], t[k])])).collect();
        canh.retain(|e| (e.0 as usize) < n && (e.1 as usize) < n && e.0 != e.1);
        canh.sort_unstable();
        canh.dedup();
        let mut ct = vec![0u32; n + 1];
        canh.iter().for_each(|e| ct[e.0 as usize + 1] += 1);
        (0..n).for_each(|i| ct[i + 1] += ct[i]);
        MuotDoi { ct, ke: canh.into_iter().map(|e| e.1).collect(), delta: vec![Vec3::ZERO; n], nhap: vec![Vec3::ZERO; n] }
    }

    /// `truoc` = đỉnh trước đẩy, `dinh` = sau đẩy (ghi đè bằng truoc + δ đã trơn). Đỉnh không hữu hạn giữ nguyên.
    pub fn ap(&mut self, truoc: &[Vec3], dinh: &mut [Vec3], vong: usize, he_so: f32) {
        let n = dinh.len();
        if vong == 0 || n != self.delta.len() || truoc.len() != n {
            return;
        }
        for i in 0..n {
            let d = dinh[i] - truoc[i];
            self.delta[i] = if d.is_finite() { d } else { Vec3::ZERO };
        }
        for _ in 0..vong {
            for i in 0..n {
                let lg = &self.ke[self.ct[i] as usize..self.ct[i + 1] as usize];
                self.nhap[i] = if lg.is_empty() {
                    self.delta[i]
                } else {
                    let tong = lg.iter().fold(Vec3::ZERO, |s, &j| s + self.delta[j as usize]);
                    self.delta[i] * (1.0 - he_so) + tong * (he_so / lg.len() as f32)
                };
            }
            std::mem::swap(&mut self.delta, &mut self.nhap);
        }
        for i in 0..n {
            if dinh[i].is_finite() && truoc[i].is_finite() {
                dinh[i] = truoc[i] + self.delta[i];
            }
        }
    }
}
