//! KIỂU TẠM, CHỜ LÕI/NGUỒN (xem `xuong/ke_hoach/yeu_cau/mat_gui_loi.md`, `mat_gui_nguon.md`).
//! Khi `xuong-kieu` có kiểu tương đương, file này chỉ còn `pub use` sang lõi; đừng dựa vào chi tiết bên trong.

use xuong_kieu::kieu::{KhopDinh, Vec3};

/// Nhóm trọng số đỉnh theo TÊN (93 nhóm vùng đầu giữ riêng, không gộp vào `head`).
/// CSR theo nhóm: nhóm g gồm `dinh[con_tro[g]..con_tro[g+1]]` với `trong_so` tương ứng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhomTrongSo {
    pub ten: Vec<String>,
    pub con_tro: Vec<u32>,
    pub dinh: Vec<u32>,
    pub trong_so: Vec<f32>,
}

impl NhomTrongSo {
    /// Rỗng (0 nhóm).
    pub fn rong() -> Self {
        NhomTrongSo { con_tro: vec![0], ..Default::default() }
    }
    /// Thêm một nhóm (đỉnh, trọng số).
    pub fn them(&mut self, ten: &str, dinh: &[u32], trong_so: &[f32]) {
        if self.con_tro.is_empty() {
            self.con_tro.push(0);
        }
        self.ten.push(ten.to_string());
        self.dinh.extend_from_slice(dinh);
        self.trong_so.extend_from_slice(trong_so);
        self.con_tro.push(self.dinh.len() as u32);
    }
    pub fn so_nhom(&self) -> usize {
        self.ten.len()
    }
    /// (đỉnh, trọng số) của nhóm tên `ten`.
    pub fn nhom(&self, ten: &str) -> Option<(&[u32], &[f32])> {
        let g = self.ten.iter().position(|t| t == ten)?;
        let (a, b) = (self.con_tro[g] as usize, self.con_tro[g + 1] as usize);
        Some((&self.dinh[a..b], &self.trong_so[a..b]))
    }
}

/// Khớp rigify dạng tổ hợp đỉnh, theo tên kiểu Python (`joint_eye.L_head`, `joint_eye.L_tail`…).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhopRigify {
    pub ten: Vec<String>,
    pub khop: Vec<KhopDinh>,
}

impl KhopRigify {
    pub fn them(&mut self, ten: &str, k: KhopDinh) {
        self.ten.push(ten.to_string());
        self.khop.push(k);
    }
    pub fn tim(&self, ten: &str) -> Option<&KhopDinh> {
        self.ten.iter().position(|t| t == ten).map(|i| &self.khop[i])
    }
}

/// Pháp tuyến đỉnh (trọng số diện tích; đỉnh lẻ → +y). Bọc `xuong_kieu::kieu::phap_tuyen` (lõi đã có).
pub fn phap_tuyen_tam(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ra = Vec::new();
    xuong_kieu::kieu::phap_tuyen(dinh, tam, &mut ra);
    ra
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn nhom_va_khop() {
        let mut g = NhomTrongSo::rong();
        g.them("DEF-jaw", &[1, 2], &[1.0, 0.5]);
        g.them("DEF-tongue", &[3], &[1.0]);
        assert_eq!(g.so_nhom(), 2);
        assert_eq!(g.nhom("DEF-tongue").unwrap().0, &[3]);
        assert!(g.nhom("khong").is_none());
        let mut k = KhopRigify::default();
        k.them("joint_eye.L_head", KhopDinh::co_dinh(Vec3::X));
        assert_eq!(k.tim("joint_eye.L_head").unwrap().lech, Vec3::X);
    }

    #[test]
    fn phap_tuyen_tam_giac() {
        let n = phap_tuyen_tam(&[Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z], &[[0, 1, 2]]);
        assert!(n[0].abs_diff_eq(Vec3::Z, 1e-6));
        assert_eq!(n[3], Vec3::Y);
    }
}
