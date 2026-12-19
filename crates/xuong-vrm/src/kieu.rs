//! Interface công khai của `xuong-vrm`. Miền khác chỉ cần `use xuong_vrm::kieu::*;`.
//!
//! - Kiểu thuần dữ liệu VRM (`ThemVrm`, `MetaVrm`, `BieuCamVrm`, `NhinVrm`…) và trait `BoXuat` ở `xuong_xuat::kieu`
//!   — chỉ re-export, KHÔNG định nghĩa lại.
//! - Kiểu lõi (`BoKhung`, `NhanVat`, `ChuyenDong`, `ChuoiLoXo`, `BoVaCham`, `TenVrm`) ở `xuong_kieu::kieu`.
//! - Ở đây chỉ có kiểu riêng của crate: kết quả ráp phần mở rộng, số đo tư thế chữ T (firstPerson dùng
//!   `ChuThichNguoiDau`/`KieuNguoiDau` của `xuong_xuat::kieu_vrm`, đọc từ `ThemVrm::nguoi_dau`).
//! - Chỉ số nút glTF của xương = chỉ số xương trong `BoKhung::xuong` (như `cay_nut` của xuong-xuat).

pub use serde_json::Value;
pub use xuong_kieu::kieu::{BoKhung, BoVaCham, ChuoiLoXo, ChuyenDong, NhanVat, TenVrm};
pub use xuong_xuat::kieu::{
    BieuCamVrm, BoXuat, CheDoChan, ChuThichNguoiDau, DaiNhin, GhiCong, GoiXuat, KetQuaXuat, KieuNguoiDau, KieuNhin,
    LoiXuat, MetaVrm, NhinVrm, QuyenAvatar, QuyenSua, SuDungThuongMai, ThemVrm, ThongKeXuat, TuyChonXuat, GIU_CHO,
    URL_GIAY_PHEP_VRM,
};

/// Tên phần mở rộng VRM chính.
pub const TEN_MO_RONG_VRM: &str = "VRMC_vrm";
/// Tên phần mở rộng lò xo xương.
pub const TEN_MO_RONG_LO_XO: &str = "VRMC_springBone";
/// Giá trị `specVersion` ghi vào cả hai phần mở rộng.
pub const PHIEN_BAN_DAC_TA: &str = "1.0";

/// Các phần mở rộng đã ráp, chờ gắn vào `extensions` của GLB (`bo_vrm::mo_rong_vrm`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoRongVrm {
    /// Object `VRMC_vrm` đầy đủ: specVersion, meta, humanoid, expressions, lookAt, firstPerson.
    pub vrmc_vrm: Value,
    /// Object `VRMC_springBone`; None khi không có chuỗi lò xo nào.
    pub lo_xo: Option<Value>,
    /// Tên xương VRM bị bỏ qua (như `vrm_bo_qua` của Python) → `ThongKeXuat::bo_qua`.
    pub bo_qua: Vec<String>,
    /// Cảnh báo không chặn ghi (phân cấp humanoid, meta còn giá trị giữ chỗ) → `KetQuaXuat::canh_bao`.
    pub canh_bao: Vec<String>,
}

/// Số đo tư thế chữ T của một bộ khung (tiêu chuẩn XUAT-3.7).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LechChuT {
    /// Góc lớn nhất (độ) giữa hướng upperArm→hand của hai tay và trục ±x ngang. Pass ≤ 3°.
    pub tay_ngang_do: f32,
    /// Góc lớn nhất (độ) giữa TỪNG ĐOẠN upperArm→lowerArm, lowerArm→hand (hai bên, đầu xương→đầu xương) và ±x.
    /// Quyết định miền (XUAT-3.8): ≤ 1° sau khi dựng chữ T.
    pub doan_tay_do: f32,
    /// Góc (độ) giữa hướng mặt (từ hông/vai) và +z. Pass ≤ 2°.
    pub mat_z_do: f32,
}
