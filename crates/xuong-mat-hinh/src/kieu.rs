//! Interface công khai của toán tử bề mặt (không biết gì về ARKit). Hệ glTF, mét.

pub use xuong_kieu::kieu::{Hinh, Quat, Vec3};

/// Kề đỉnh CSR (bọc `xuong_kieu::ke_dinh`): láng giềng của đỉnh i là `ke[con_tro[i]..con_tro[i+1]]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ke {
    pub con_tro: Vec<u32>,
    pub ke: Vec<u32>,
}

impl Ke {
    /// Dựng từ tam giác và số đỉnh.
    pub fn tu_tam(tam: &[[u32; 3]], n: usize) -> Ke {
        let (con_tro, ke) = xuong_kieu::kieu::ke_dinh(tam, n);
        Ke { con_tro, ke }
    }
    /// Láng giềng của đỉnh `i`.
    pub fn hang(&self, i: usize) -> &[u32] {
        &self.ke[self.con_tro[i] as usize..self.con_tro[i + 1] as usize]
    }
    pub fn so_dinh(&self) -> usize {
        self.con_tro.len().saturating_sub(1)
    }
}

/// Mặt nạ thưa: đỉnh `chi_so[k]` có trọng số `trong_so[k]` ∈ [0, 1]; chỉ số tăng dần.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatNa {
    pub chi_so: Vec<u32>,
    pub trong_so: Vec<f32>,
}

/// Khung trực chuẩn tại một đỉnh: tiếp tuyến `t`, song tiếp tuyến `b = n × t`, pháp tuyến `n`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KhungDinh {
    pub t: Vec3,
    pub b: Vec3,
    pub n: Vec3,
}

impl KhungDinh {
    /// Véc-tơ thế giới → toạ độ trong khung (t, b, n).
    pub fn ra_khung(&self, v: Vec3) -> [f32; 3] {
        [v.dot(self.t), v.dot(self.b), v.dot(self.n)]
    }
    /// Toạ độ trong khung → véc-tơ thế giới.
    pub fn vao_the_gioi(&self, k: [f32; 3]) -> Vec3 {
        self.t * k[0] + self.b * k[1] + self.n * k[2]
    }
}

/// Cặp đỉnh phải khép vào nhau (bờ mí trên ↔ dưới, môi trên ↔ dưới): `tren[k]` ghép với `duoi[k]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapKhep {
    pub tren: Vec<u32>,
    pub duoi: Vec<u32>,
}

/// Lỗi toán tử bề mặt.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiHinh {
    KichThuoc { vat: String, can: usize, co: usize },
    Rong(String),
    /// Tham số / toạ độ NaN hoặc vô hạn.
    KhongHuuHan(String),
    /// Giá trị vượt ngưỡng an toàn của thuật toán (vd dời bờ ≥ 0,9 · bán kính lan khi khép).
    VuotNguong { vat: String, gia_tri: f32, nguong: f32 },
}

impl std::fmt::Display for LoiHinh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoiHinh::KichThuoc { vat, can, co } => write!(f, "{vat}: cần {can} phần tử, có {co}"),
            LoiHinh::Rong(v) => write!(f, "{v}: rỗng"),
            LoiHinh::KhongHuuHan(v) => write!(f, "{v}: NaN hoặc vô hạn"),
            LoiHinh::VuotNguong { vat, gia_tri, nguong } => write!(f, "{vat} = {gia_tri} vượt ngưỡng {nguong}"),
        }
    }
}

impl std::error::Error for LoiHinh {}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khung_khu_hoi() {
        let k = KhungDinh { t: Vec3::X, b: Vec3::Y, n: Vec3::Z };
        let v = Vec3::new(0.1, -0.2, 0.3);
        assert!(k.vao_the_gioi(k.ra_khung(v)).abs_diff_eq(v, 1e-7));
        let ke = Ke::tu_tam(&[[0, 1, 2]], 3);
        assert_eq!(ke.hang(0), &[1, 2]);
        assert_eq!(ke.so_dinh(), 3);
    }
}
