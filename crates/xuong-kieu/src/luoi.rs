//! Lưới nhân vật: đỉnh, tam giác, UV, nhóm vật liệu, khung, da, nút gạt hình dáng (Hinh thưa).

use crate::chuyen_dong::TuThe;
use crate::da::Da;
use crate::khung::BoKhung;
use crate::loi::LoiKieu;
use crate::vat_lieu::{LoaiBe, NhomLuoi};
use glam::{Vec2, Vec3};
use std::collections::BTreeMap;

/// Nút gạt hình dáng (morph target) THƯA: `đỉnh[chi_so[k]] += giá trị × delta[k]`.
/// Bất biến: `chi_so` tăng dần ngặt, `chi_so.len() == delta.len()`, chỉ số < số đỉnh. Delta mét, hệ glTF.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hinh {
    pub ten: String,
    pub chi_so: Vec<u32>,
    pub delta: Vec<Vec3>,
}

/// Nhân vật ở tư thế nghỉ (hệ glTF, mét).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhanVat {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    /// Tam giác, ngược chiều kim đồng hồ nhìn từ ngoài (pháp tuyến ra ngoài).
    pub tam: Vec<[u32; 3]>,
    /// UV mỗi đỉnh (glTF: v hướng xuống); None = không có.
    pub uv: Option<Vec<Vec2>>,
    /// Pháp tuyến gốc mỗi đỉnh (đơn vị); None = tính từ lưới bằng `lbs::phap_tuyen`.
    pub phap: Option<Vec<Vec3>>,
    /// Các phần lưới (primitive) theo khoảng tam giác; RỖNG = một nhóm duy nhất phủ mọi tam giác, vật liệu 0,
    /// loại Da (xem `nhom_hieu_luc`).
    pub nhom: Vec<NhomLuoi>,
    pub khung: BoKhung,
    /// None = lưới không gắn xương.
    pub da: Option<Da>,
    pub hinh: Vec<Hinh>,
    /// Ghi chú tự do (nguồn, phiên bản, dữ liệu mở rộng dạng JSON của miền khác…).
    pub ghi_chu: BTreeMap<String, String>,
}

impl NhanVat {
    /// Kiểm: tam trỏ ngoài, da khác số đỉnh/trỏ xương không có (`Da::kiem`), Hinh chi_so không tăng/ngoài,
    /// uv/phap sai độ dài, nhóm chồng nhau hoặc vượt số tam giác, NaN trong đỉnh.
    pub fn kiem(&self) -> Result<(), LoiKieu> {
        let n = self.dinh.len();
        if self.dinh.iter().any(|v| !v.is_finite()) {
            return Err(LoiKieu::KhongHuuHan("nhân vật: đỉnh".into()));
        }
        if let Some(&c) = self.tam.iter().flatten().find(|&&c| c as usize >= n) {
            return Err(LoiKieu::ChiSoNgoai { vat: "tam giác".into(), chi_so: c as usize, gioi_han: n });
        }
        if let Some(uv) = &self.uv {
            kiem_do_dai("uv", uv.len(), n)?;
        }
        if let Some(p) = &self.phap {
            kiem_do_dai("pháp tuyến", p.len(), n)?;
            if p.iter().any(|v| !v.is_finite()) {
                return Err(LoiKieu::KhongHuuHan("pháp tuyến".into()));
            }
        }
        self.kiem_nhom()?;
        if let Some(da) = &self.da {
            da.kiem(n, self.khung.so_xuong())?;
        }
        for h in &self.hinh {
            kiem_hinh(h, n)?;
        }
        Ok(())
    }

    /// Nhóm lưới: mỗi khoảng đầu ≤ cuối ≤ số tam giác, các khoảng không chồng nhau.
    fn kiem_nhom(&self) -> Result<(), LoiKieu> {
        let so_tam = self.tam.len();
        let mut khoang: Vec<(u32, u32)> = Vec::with_capacity(self.nhom.len());
        for (i, g) in self.nhom.iter().enumerate() {
            if g.tam.start > g.tam.end {
                return Err(LoiKieu::Khac(format!("nhóm lưới {i}: khoảng tam giác {:?} ngược", g.tam)));
            }
            if g.tam.end as usize > so_tam {
                let vat = format!("nhóm lưới {i}: cuối khoảng tam giác");
                return Err(LoiKieu::ChiSoNgoai { vat, chi_so: g.tam.end as usize, gioi_han: so_tam + 1 });
            }
            khoang.push((g.tam.start, g.tam.end));
        }
        khoang.sort_unstable();
        if let Some(c) = khoang.windows(2).find(|c| c[1].0 < c[0].1) {
            return Err(LoiKieu::Khac(format!("nhóm lưới chồng nhau: {:?} và {:?}", c[0], c[1])));
        }
        Ok(())
    }

    /// Tư thế nghỉ: TRS cục bộ nghỉ của mọi xương (`dong_hoc::nghi_cuc_bo`), mọi nút gạt = 0.
    pub fn tu_the_nghi(&self) -> TuThe {
        TuThe { cuc_bo: crate::dong_hoc::nghi_cuc_bo(&self.khung), hinh: vec![0.0; self.hinh.len()] }
    }

    /// Các nhóm thật dùng để vẽ/xuất: `nhom` nếu có, không thì một nhóm phủ toàn bộ `tam`.
    pub fn nhom_hieu_luc(&self) -> Vec<NhomLuoi> {
        if !self.nhom.is_empty() {
            return self.nhom.clone();
        }
        vec![NhomLuoi { tam: 0..self.tam.len() as u32, vat_lieu: 0, loai: LoaiBe::Da }]
    }

    /// Chỉ số nút gạt theo tên.
    pub fn vi_tri_hinh(&self, ten: &str) -> Option<usize> {
        self.hinh.iter().position(|h| h.ten == ten)
    }
}

fn kiem_do_dai(vat: &str, co: usize, can: usize) -> Result<(), LoiKieu> {
    if co == can {
        Ok(())
    } else {
        Err(LoiKieu::KichThuoc { vat: vat.to_string(), can, co })
    }
}

/// Nút gạt: chi_so tăng dần ngặt, < số đỉnh, cùng độ dài delta, delta hữu hạn.
fn kiem_hinh(h: &Hinh, n: usize) -> Result<(), LoiKieu> {
    kiem_do_dai(&format!("nút gạt '{}': delta", h.ten), h.delta.len(), h.chi_so.len())?;
    if h.chi_so.windows(2).any(|c| c[1] <= c[0]) {
        return Err(LoiKieu::KhongTang(format!("nút gạt '{}': chi_so", h.ten)));
    }
    if let Some(&c) = h.chi_so.last().filter(|&&c| c as usize >= n) {
        return Err(LoiKieu::ChiSoNgoai { vat: format!("nút gạt '{}'", h.ten), chi_so: c as usize, gioi_han: n });
    }
    if h.delta.iter().any(|v| !v.is_finite()) {
        return Err(LoiKieu::KhongHuuHan(format!("nút gạt '{}': delta", h.ten)));
    }
    Ok(())
}

#[cfg(test)]
#[path = "luoi_thu.rs"]
mod thu;
