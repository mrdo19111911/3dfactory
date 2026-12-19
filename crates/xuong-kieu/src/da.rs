//! Trọng số da dạng CSR theo đỉnh — KHÔNG giới hạn số xương mỗi đỉnh (mặt có đỉnh tới 15 xương).

use crate::loi::LoiKieu;
use crate::nguong::TONG_TRONG_SO;

/// Đỉnh `i` nghe các xương `xuong[con_tro[i]..con_tro[i+1]]` với trọng số tương ứng.
/// Bất biến (kiểm bằng `kiem`): `con_tro.len() = số đỉnh + 1`, `con_tro[0] = 0`, không giảm,
/// `con_tro[n] = xuong.len() = trong_so.len()`, chỉ số xương < số xương, mỗi hàng |Σw − 1| ≤ `nguong::TONG_TRONG_SO` (1e-5)
/// (hàng rỗng được phép: đỉnh đứng yên theo lưới gốc). Trong một hàng, trọng số xếp GIẢM DẦN.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Da {
    pub con_tro: Vec<u32>,
    pub xuong: Vec<u32>,
    pub trong_so: Vec<f32>,
}

impl Da {
    /// Từ bảng K cột kiểu Python `(N, K)` phẳng theo hàng: bỏ ô trọng số 0, giữ thứ tự ô còn lại.
    /// `chi_so.len() == trong_so.len()` và chia hết cho `k` (k > 0), không thì `KichThuoc`.
    pub fn tu_bang_k(chi_so: &[u32], trong_so: &[f32], k: usize) -> Result<Da, LoiKieu> {
        if chi_so.len() != trong_so.len() {
            return Err(LoiKieu::KichThuoc { vat: "bảng K: chỉ số".into(), can: trong_so.len(), co: chi_so.len() });
        }
        if k == 0 || !chi_so.len().is_multiple_of(k) {
            let can = if k == 0 { 0 } else { chi_so.len().div_ceil(k) * k };
            return Err(LoiKieu::KichThuoc { vat: format!("bảng K (k = {k})"), can, co: chi_so.len() });
        }
        let n = chi_so.len() / k;
        let mut da = Da { con_tro: Vec::with_capacity(n + 1), xuong: Vec::new(), trong_so: Vec::new() };
        da.con_tro.push(0);
        for (c, w) in chi_so.chunks_exact(k).zip(trong_so.chunks_exact(k)) {
            for (&ci, &wi) in c.iter().zip(w) {
                if wi != 0.0 {
                    da.xuong.push(ci);
                    da.trong_so.push(wi);
                }
            }
            da.con_tro.push(da.xuong.len() as u32);
        }
        Ok(da)
    }

    /// Kiểm mọi bất biến ở trên với `n_dinh` đỉnh và `so_xuong` xương.
    pub fn kiem(&self, n_dinh: usize, so_xuong: usize) -> Result<(), LoiKieu> {
        let ct = &self.con_tro;
        if ct.len() != n_dinh + 1 {
            return Err(LoiKieu::KichThuoc { vat: "da.con_tro (số đỉnh + 1)".into(), can: n_dinh + 1, co: ct.len() });
        }
        if ct[0] != 0 {
            return Err(LoiKieu::Khac(format!("da.con_tro[0] = {}, cần 0", ct[0])));
        }
        if let Some(i) = ct.windows(2).position(|c| c[1] < c[0]) {
            return Err(LoiKieu::Khac(format!("da.con_tro giảm ở đỉnh {i}: {} → {}", ct[i], ct[i + 1])));
        }
        let cuoi = ct[n_dinh] as usize;
        if self.xuong.len() != cuoi {
            return Err(LoiKieu::KichThuoc { vat: "da.xuong".into(), can: cuoi, co: self.xuong.len() });
        }
        if self.trong_so.len() != cuoi {
            return Err(LoiKieu::KichThuoc { vat: "da.trong_so".into(), can: cuoi, co: self.trong_so.len() });
        }
        if let Some(&x) = self.xuong.iter().find(|&&x| x as usize >= so_xuong) {
            return Err(LoiKieu::ChiSoNgoai { vat: "da.xuong".into(), chi_so: x as usize, gioi_han: so_xuong });
        }
        if self.trong_so.iter().any(|w| !w.is_finite()) {
            return Err(LoiKieu::KhongHuuHan("da.trong_so".into()));
        }
        if self.trong_so.iter().any(|&w| w < 0.0) {
            return Err(LoiKieu::GiaTriAm("da.trong_so".into()));
        }
        for i in 0..n_dinh {
            let w = self.hang(i).1;
            if w.is_empty() {
                continue;
            }
            let tong = w.iter().map(|&x| x as f64).sum::<f64>();
            if (tong - 1.0).abs() > TONG_TRONG_SO as f64 {
                return Err(LoiKieu::TongTrongSo { dinh: i, tong: tong as f32 });
            }
        }
        Ok(())
    }

    /// Số đỉnh (= `con_tro.len() − 1`, 0 nếu rỗng).
    pub fn so_dinh(&self) -> usize {
        self.con_tro.len().saturating_sub(1)
    }

    /// Hàng của đỉnh `i`: (chỉ số xương, trọng số).
    pub fn hang(&self, i: usize) -> (&[u32], &[f32]) {
        let (a, b) = (self.con_tro[i] as usize, self.con_tro[i + 1] as usize);
        (&self.xuong[a..b], &self.trong_so[a..b])
    }

    /// Số xương nhiều nhất mà một đỉnh nghe.
    pub fn nhieu_nhat(&self) -> usize {
        self.con_tro.windows(2).map(|c| (c[1] - c[0]) as usize).max().unwrap_or(0)
    }

    /// Giữ tối đa `k` xương nặng nhất mỗi đỉnh (sắp ỔN ĐỊNH giảm dần như `np.argsort(kind="stable")` của
    /// −w), chuẩn hoá lại tổng = 1. Trả (da mới, phần trọng số bị cắt lớn nhất trên một đỉnh, tính TRƯỚC
    /// chuẩn hoá).
    ///
    /// **`k = 0` nghĩa là KHÔNG cắt**: giữ mọi xương của mỗi đỉnh, chỉ sắp ổn định giảm dần theo trọng số
    /// và chuẩn hoá lại tổng = 1; phần cắt trả về = 0. (Không phải bản sao nguyên văn: thứ tự trong hàng có thể
    /// đổi, trọng số lệch tối đa `TONG_TRONG_SO` với da đúng bất biến.)
    ///
    /// Như `tu_ncm.da_tu_csr`: mọi phép chia làm ở f64; phần cắt đo trên hàng đã chia cho tổng của nó
    /// (lần chuẩn hoá thứ nhất của Python), trước lần chuẩn hoá lại sau khi cắt.
    pub fn cat_k(&self, k: usize) -> (Da, f32) {
        let mut ra = Da { con_tro: Vec::with_capacity(self.con_tro.len()), ..Default::default() };
        ra.con_tro.push(0);
        let mut cat_max = 0.0f64;
        let mut thu_tu: Vec<usize> = Vec::new();
        for i in 0..self.so_dinh() {
            let (x, w) = self.hang(i);
            thu_tu.clear();
            thu_tu.extend(0..w.len());
            // sort_by ổn định: hoà giữ thứ tự CSR, đúng argsort(kind="stable") của −w.
            thu_tu.sort_by(|&a, &b| w[b].total_cmp(&w[a]));
            let tong: f64 = w.iter().map(|&v| v as f64).sum();
            let giu = if k == 0 { w.len() } else { k.min(w.len()) };
            if tong > 0.0 {
                let cat: f64 = thu_tu[giu..].iter().map(|&j| w[j] as f64 / tong).sum();
                cat_max = cat_max.max(cat);
            }
            let tong_giu: f64 = thu_tu[..giu].iter().map(|&j| w[j] as f64 / tong).sum();
            for &j in &thu_tu[..giu] {
                let v = if tong_giu > 0.0 { w[j] as f64 / tong / tong_giu } else { w[j] as f64 };
                ra.xuong.push(x[j]);
                ra.trong_so.push(v as f32);
            }
            ra.con_tro.push(ra.xuong.len() as u32);
        }
        (ra, cat_max as f32)
    }

    /// Chia mỗi hàng cho tổng của nó (hàng tổng 0 giữ nguyên).
    pub fn chuan_hoa(&mut self) {
        for c in self.con_tro.windows(2) {
            let hang = &mut self.trong_so[c[0] as usize..c[1] as usize];
            let tong: f64 = hang.iter().map(|&w| w as f64).sum();
            if tong != 0.0 {
                hang.iter_mut().for_each(|w| *w = (*w as f64 / tong) as f32);
            }
        }
    }
}

#[cfg(test)]
#[path = "da_thu.rs"]
mod thu;
