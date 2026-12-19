//! Trạng thái một lần lan trắc địa (MAT-2.1), dùng lại giữa các nguồn: chỉ dọn các đỉnh đã chạm.

use crate::kieu::Vec3;

/// Trạng thái lan của MỘT nguồn: khoảng cách, đã chốt, hướng lan đơn vị (ZERO ở nguồn), đỉnh đã chạm.
#[derive(Clone, Debug, Default)]
pub struct TrangThai {
    pub kc: Vec<f64>,
    pub xong: Vec<bool>,
    pub huong: Vec<Vec3>,
    cham: Vec<u32>,
}

impl TrangThai {
    pub fn moi(n: usize) -> TrangThai {
        TrangThai { kc: vec![f64::INFINITY; n], xong: vec![false; n], huong: vec![Vec3::ZERO; n], cham: Vec::new() }
    }

    /// Ghi khoảng cách + hướng cho đỉnh `c`, nhớ đỉnh đã chạm để `don` dọn nhanh.
    pub fn dat(&mut self, c: usize, d: f64, h: Vec3) {
        if self.kc[c] == f64::INFINITY {
            self.cham.push(c as u32);
        }
        (self.kc[c], self.huong[c]) = (d, h);
    }

    /// Đưa các đỉnh đã chạm về trạng thái ban đầu (chi phí tỉ lệ vùng đã lan, không phải cả lưới).
    pub fn don(&mut self) {
        for &c in &self.cham {
            let c = c as usize;
            (self.kc[c], self.xong[c], self.huong[c]) = (f64::INFINITY, false, Vec3::ZERO);
        }
        self.cham.clear();
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn don_chi_dinh_da_cham() {
        let mut t = TrangThai::moi(4);
        t.dat(2, 1.5, Vec3::X);
        t.dat(2, 1.0, Vec3::Y);
        t.xong[2] = true;
        t.don();
        assert!(t.kc.iter().all(|d| d.is_infinite()) && !t.xong[2] && t.huong[2] == Vec3::ZERO);
    }
}
