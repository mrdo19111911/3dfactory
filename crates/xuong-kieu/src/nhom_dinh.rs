//! Nhóm đỉnh theo TÊN (yêu cầu MAT #1, #2 — `yeu_cau/mat_gui_loi.md`): nhóm trọng số đỉnh dạng CSR theo nhóm
//! (vertex group kiểu Blender, ví dụ 93 nhóm vùng đầu không gộp vào `head`) và bảng khớp rigify dạng tổ hợp
//! đỉnh theo tên (`joint_<xương>_head`/`_tail`). Thuần dữ liệu; NGUON cấp (NGUON-7.1), MAT dùng.

use crate::khop_dinh::KhopDinh;
use crate::loi::LoiKieu;

/// Nhóm trọng số đỉnh theo tên, CSR theo nhóm: nhóm g gồm `dinh[con_tro[g]..con_tro[g+1]]` với `trong_so`
/// tương ứng. Bất biến (kiểm bằng `kiem`): `con_tro.len() = số nhóm + 1` (rỗng: `[0]`; `Default` có
/// `con_tro` rỗng cũng coi là 0 nhóm), `con_tro[0] = 0`, không giảm, `con_tro[cuối] = dinh.len() =
/// trong_so.len()`, đỉnh mỗi nhóm TĂNG NGHIÊM NGẶT và < số đỉnh, trọng số hữu hạn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhomTrongSo {
    pub ten: Vec<String>,
    pub con_tro: Vec<u32>,
    pub dinh: Vec<u32>,
    pub trong_so: Vec<f32>,
}

impl NhomTrongSo {
    /// Rỗng (0 nhóm, `con_tro = [0]`).
    pub fn rong() -> Self {
        NhomTrongSo { con_tro: vec![0], ..Default::default() }
    }

    /// Thêm một nhóm (đỉnh, trọng số) vào cuối. Không sắp lại: người gọi đưa đỉnh tăng dần (`kiem` bắt).
    pub fn them(&mut self, ten: &str, dinh: &[u32], trong_so: &[f32]) {
        if self.con_tro.is_empty() {
            self.con_tro.push(0);
        }
        self.ten.push(ten.to_string());
        self.dinh.extend_from_slice(dinh);
        self.trong_so.extend_from_slice(trong_so);
        self.con_tro.push(self.dinh.len() as u32);
    }

    /// Số nhóm.
    pub fn so_nhom(&self) -> usize {
        self.ten.len()
    }

    /// (đỉnh, trọng số) của nhóm thứ `g`.
    pub fn nhom_thu(&self, g: usize) -> (&[u32], &[f32]) {
        let (a, b) = (self.con_tro[g] as usize, self.con_tro[g + 1] as usize);
        (&self.dinh[a..b], &self.trong_so[a..b])
    }

    /// (đỉnh, trọng số) của nhóm tên `ten` (nhóm đầu tiên trùng tên); không có → None.
    pub fn nhom(&self, ten: &str) -> Option<(&[u32], &[f32])> {
        let g = self.ten.iter().position(|t| t == ten)?;
        Some(self.nhom_thu(g))
    }

    /// Kiểm mọi bất biến ở trên với `n_dinh` đỉnh.
    pub fn kiem(&self, n_dinh: usize) -> Result<(), LoiKieu> {
        let ct: &[u32] = if self.con_tro.is_empty() && self.ten.is_empty() { &[0] } else { &self.con_tro };
        if ct.len() != self.ten.len() + 1 {
            return Err(LoiKieu::KichThuoc { vat: "NhomTrongSo.con_tro (số nhóm + 1)".into(), can: self.ten.len() + 1, co: ct.len() });
        }
        if ct[0] != 0 || ct.windows(2).any(|c| c[1] < c[0]) {
            return Err(LoiKieu::Khac("NhomTrongSo.con_tro phải bắt đầu 0 và không giảm".into()));
        }
        let cuoi = ct[ct.len() - 1] as usize;
        for (vat, co) in [("NhomTrongSo.dinh", self.dinh.len()), ("NhomTrongSo.trong_so", self.trong_so.len())] {
            if co != cuoi {
                return Err(LoiKieu::KichThuoc { vat: vat.into(), can: cuoi, co });
            }
        }
        if let Some(&d) = self.dinh.iter().find(|&&d| d as usize >= n_dinh) {
            return Err(LoiKieu::ChiSoNgoai { vat: "NhomTrongSo.dinh".into(), chi_so: d as usize, gioi_han: n_dinh });
        }
        if self.trong_so.iter().any(|w| !w.is_finite()) {
            return Err(LoiKieu::KhongHuuHan("NhomTrongSo.trong_so".into()));
        }
        for (g, c) in ct.windows(2).enumerate() {
            if self.dinh[c[0] as usize..c[1] as usize].windows(2).any(|d| d[1] <= d[0]) {
                return Err(LoiKieu::Khac(format!("NhomTrongSo: đỉnh nhóm '{}' không tăng dần", self.ten[g])));
            }
        }
        Ok(())
    }
}

/// Bảng khớp rigify dạng tổ hợp đỉnh theo tên kiểu Python (`joint_eye.L_head`, `joint_eye.L_tail`…).
/// Bất biến: `ten.len() == khop.len()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhopRigify {
    pub ten: Vec<String>,
    pub khop: Vec<KhopDinh>,
}

impl KhopRigify {
    /// Thêm một khớp vào cuối.
    pub fn them(&mut self, ten: &str, k: KhopDinh) {
        self.ten.push(ten.to_string());
        self.khop.push(k);
    }

    /// Khớp tên `ten` (khớp đầu tiên trùng tên).
    pub fn tim(&self, ten: &str) -> Option<&KhopDinh> {
        self.ten.iter().position(|t| t == ten).map(|i| &self.khop[i])
    }

    /// Kiểm `ten.len() == khop.len()` và mọi khớp đúng với lưới `n_dinh` đỉnh (`KhopDinh::kiem`).
    pub fn kiem(&self, n_dinh: usize) -> Result<(), LoiKieu> {
        if self.ten.len() != self.khop.len() {
            return Err(LoiKieu::KichThuoc { vat: "KhopRigify.khop".into(), can: self.ten.len(), co: self.khop.len() });
        }
        self.khop.iter().try_for_each(|k| k.kiem(n_dinh))
    }
}

#[cfg(test)]
#[path = "nhom_dinh_thu.rs"]
mod thu;
