//! Mô tả lò xo xương và hình va chạm — THUẦN DỮ LIỆU, đúng nghĩa VRMC_springBone 1.0, để TOC/VAI sinh ra và
//! XUAT ghi ra mà không phụ thuộc lẫn nhau. Thuật toán mô phỏng (trạng thái, bước) ở miền TOC.
//! Hệ glTF, mét. Chỉ số xương trỏ vào `BoKhung::xuong`.

use glam::Vec3;

/// Hình cầu va chạm; `tam` trong hệ xương.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cau {
    pub xuong: u32,
    pub tam: Vec3,
    pub r: f32,
}

/// Viên nang (đoạn a–b bán kính r); a, b trong hệ xương.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VienNang {
    pub xuong: u32,
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
}

/// Một collider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HinhVaCham {
    Cau(Cau),
    VienNang(VienNang),
}

/// Bộ collider + nhóm (tên nhóm, chỉ số vào `hinh`) — như colliders/colliderGroups của VRMC_springBone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoVaCham {
    pub hinh: Vec<HinhVaCham>,
    pub nhom: Vec<(String, Vec<u32>)>,
}

/// Một khớp lò xo: hitRadius, stiffness, gravityPower, gravityDir (đơn vị), dragForce (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KhopLoXo {
    pub xuong: usize,
    pub r_cham: f32,
    pub cung: f32,
    pub luc_trong: f32,
    pub huong_trong: Vec3,
    pub can: f32,
}

/// Một chuỗi lò xo (spring): các khớp cha → con, nhóm va chạm áp dụng (chỉ số vào `BoVaCham::nhom`),
/// xương tâm tuỳ chọn (center).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChuoiLoXo {
    pub khop: Vec<KhopLoXo>,
    pub nhom_va_cham: Vec<u32>,
    pub tam: Option<usize>,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dung_duoc() {
        let bo = BoVaCham {
            hinh: vec![HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::ZERO, r: 0.1 })],
            nhom: vec![("dau".into(), vec![0])],
        };
        let c = ChuoiLoXo { nhom_va_cham: vec![0], ..Default::default() };
        assert_eq!(bo.nhom[0].1, c.nhom_va_cham);
    }
}
