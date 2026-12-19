//! Cửa vào DUY NHẤT của `xuong-dong-nhap`: `use xuong_dong_nhap::kieu::*;` (gồm `xuong_dong_ik::kieu::*`).

pub use xuong_dong_ik::kieu::*;

/// Một kênh BVH theo thứ tự khai trong CHANNELS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KenhBvh {
    Xpos,
    Ypos,
    Zpos,
    Xrot,
    Yrot,
    Zrot,
}

/// Một khớp BVH (ROOT/JOINT). `lech` = OFFSET (đơn vị gốc của file), `cuoi` = OFFSET của End Site nếu có.
#[derive(Clone, Debug, PartialEq)]
pub struct NutBvh {
    pub ten: String,
    pub cha: Option<usize>,
    pub lech: V3,
    pub kenh: Vec<KenhBvh>,
    pub cuoi: Option<V3>,
}

/// File BVH đã tách: nút theo thứ tự xuất hiện (cha trước con), số khung, giây mỗi khung, dữ liệu MOTION phẳng
/// (so_khung × tổng số kênh, hàng theo khung; góc tính bằng ĐỘ như file).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bvh {
    pub nut: Vec<NutBvh>,
    pub so_khung: usize,
    pub giay_moi_khung: f64,
    pub du_lieu: Vec<f64>,
}

/// Đổi trục khi nhập: giữ nguyên (file đã y lên, mặt +z) hoặc z lên → y lên (kiểu Blender: (x, y, z) → (x, z, −y)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DoiTruc {
    #[default]
    GiuNguyen,
    ZLenSangYLen,
}

pub use crate::bvh_doc::{doc_bvh, tach_tu};
pub use crate::bvh_ghi::ghi_bvh;
pub use crate::bvh_sang_cd::{bvh_sang_cd, euler_sang_q};
pub use crate::gan_vrm::gan_vrm;
pub use crate::sau_nhap::sau_nhap;
pub use crate::ten_xuong::{anh_xa_ten, chuan_hoa_ten, tra_ten};
