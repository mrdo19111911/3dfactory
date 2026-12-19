//! Interface công khai của `xuong-da`: `use xuong_da::kieu::*;`
//!
//! - Trait `GanDa` lấy từ lõi (`xuong_kieu::kieu::GanDa`), crate này chỉ CÀI nó.
//! - `tao(cach)` trả bộ gắn da theo cách chọn; gọi `chuan_bi(&nv)` trước `gan(...)`.
//! - `cat_k(da, khung, k)` cắt còn k xương/đỉnh (luật đầy đủ ở DA-1.7).

pub use xuong_kieu::kieu::{BoKhung, Da, GanDa, Mat4, NhanVat, Vec3};

pub use crate::cat_k::cat_k;
pub use crate::cor::{cor_csr, GanCor};
pub use crate::cor_nhanh::tinh_tam_nhanh;
pub use crate::cor_tam::{tinh_tam, SIGMA_MAC_DINH};
pub use crate::dqs::{dqs_csr, GanDqs};
pub use crate::lbs::{lbs_csr, lbs_khoi, GanLbs};
pub use crate::phap::{ke_tam, phap_tuyen_gather, KeTam};
pub use crate::song_song::{chia_khoi, lbs_song_song, GanLbsSongSong};

/// Cách gắn da.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CachGan {
    /// Trộn tuyến tính ma trận (chuẩn glTF).
    #[default]
    Lbs,
    /// Trộn quaternion kép.
    Dqs,
    /// Tâm xoay tối ưu (Le & Hodgins 2016).
    Cor,
}

/// Tâm xoay tối ưu của mỗi đỉnh, tính một lần ở tư thế nghỉ (`cor_tam::tinh_tam`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TamXoay {
    /// Tâm xoay của đỉnh i (hệ glTF, mét, ở tư thế nghỉ).
    pub tam: Vec<Vec3>,
    /// false = đỉnh không có tâm hợp lệ (hàng da rỗng, không đủ tam giác lân cận) → gắn bằng LBS.
    pub co_tam: Vec<bool>,
}

impl TamXoay {
    /// Số đỉnh có trong bảng tâm.
    pub fn so_dinh(&self) -> usize {
        self.tam.len()
    }
}

/// Bộ gắn da theo cách chọn (chưa chuẩn bị). Object-safe: dùng qua `Box<dyn GanDa>`.
pub fn tao(cach: CachGan) -> Box<dyn GanDa> {
    match cach {
        CachGan::Lbs => Box::new(GanLbs::default()),
        CachGan::Dqs => Box::new(GanDqs::default()),
        CachGan::Cor => Box::new(GanCor::default()),
    }
}
