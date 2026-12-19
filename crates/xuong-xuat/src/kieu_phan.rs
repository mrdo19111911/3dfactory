//! Kiểu TRUNG GIAN giữa các module của bộ "glb" (thuần dữ liệu, chưa ghi byte). Re-export qua `kieu`.
//! Mỗi module tính một phần ra các kiểu này; `bo_glb` đưa chúng vào `xuong_glb::BoDem` và ráp JSON.

use crate::kieu::{KieuKhop, ThongKeHoatAnh};
use glam::Vec4;
use xuong_kieu::kieu::{Quat, Trs, Vec2, Vec3};

/// Tên nút gốc chung khi bộ khung có nhiều gốc (như `TEN_GOC_CHUNG` của Python).
pub const TEN_GOC_CHUNG: &str = "goc_chung";

/// Một nút xương glTF: TRS nghỉ so với cha, các con (chỉ số nút).
#[derive(Clone, Debug, PartialEq)]
pub struct NutXuong {
    pub ten: String,
    pub trs: Trs,
    pub con: Vec<u32>,
}

/// Cây nút xương: nút 0..B−1 = B xương (chỉ số nút = chỉ số xương); nhiều gốc thì thêm nút `goc_chung`
/// (TRS đơn vị) ở chỉ số B làm cha mọi gốc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CayNut {
    pub nut: Vec<NutXuong>,
    /// Các nút đặt vào scene (một gốc → [gốc]; nhiều gốc → [B]).
    pub goc_scene: Vec<u32>,
    /// Some(B) khi có nút `goc_chung`.
    pub goc_chung: Option<u32>,
}

impl CayNut {
    /// Nút gốc của bộ xương (`skin.skeleton`): `goc_chung` nếu có, không thì gốc duy nhất.
    pub fn skeleton(&self) -> Option<u32> {
        self.goc_chung.or_else(|| self.goc_scene.first().copied())
    }
}

/// Da đã đóng gói thành mảng K cố định (N×K, phẳng theo đỉnh), sẵn chia thành JOINTS_n/WEIGHTS_n (4 cột mỗi cặp).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DaK {
    /// Bội 4 trong 4..64.
    pub k: u8,
    pub kieu_khop: KieuKhop,
    /// N×K chỉ số xương; ô trọng số 0 → 0.
    pub khop: Vec<u16>,
    /// N×K trọng số, mỗi hàng Σ = 1.
    pub trong_so: Vec<f32>,
    /// Phần trọng số bị cắt lớn nhất trên một đỉnh (tỉ lệ so với tổng ban đầu).
    pub cat_lon_nhat: f32,
}

/// Chỉ số tam giác của một primitive: u16 khi số đỉnh < 65536, còn lại u32.
#[derive(Clone, Debug, PartialEq)]
pub enum ChiSoTam {
    U16(Vec<u16>),
    U32(Vec<u32>),
}

/// Một primitive (một `NhomLuoi`): chỉ số tam giác + vật liệu. Mọi primitive dùng chung thuộc tính đỉnh và skin.
#[derive(Clone, Debug, PartialEq)]
pub struct NguyenThuy {
    pub chi_so: ChiSoTam,
    pub vat_lieu: u32,
}

/// Thuộc tính đỉnh dùng chung + các primitive.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiXuat {
    pub vi_tri: Vec<Vec3>,
    pub phap: Vec<Vec3>,
    pub uv: Option<Vec<Vec2>>,
    /// TANGENT (xyz + w = ±1); None = không ghi.
    pub tiep_tuyen: Option<Vec<Vec4>>,
    pub nguyen_thuy: Vec<NguyenThuy>,
}

/// Dữ liệu một nút gạt sẽ ghi.
#[derive(Clone, Debug, PartialEq)]
pub enum DuLieuHinh {
    /// Accessor sparse: chỉ số tăng dần + delta.
    Thua { chi_so: Vec<u32>, delta: Vec<Vec3> },
    /// Mảng đặc dài = số đỉnh.
    Dac(Vec<Vec3>),
}

/// Một morph target sẽ ghi (tên đi vào `extras.targetNames`).
#[derive(Clone, Debug, PartialEq)]
pub struct HinhXuat {
    pub ten: String,
    pub du_lieu: DuLieuHinh,
}

/// Một animation đã tính, giá trị TUYỆT ĐỐI cục bộ (glTF), nội suy LINEAR, một trục thời gian chung.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HoatAnhXuat {
    pub ten: String,
    /// Thời gian từng khung = f / fps (giây).
    pub thoi_gian: Vec<f32>,
    /// (chỉ số xương = nút, F quaternion cùng bán cầu).
    pub xoay: Vec<(u32, Vec<Quat>)>,
    /// (chỉ số xương = nút, F tịnh tiến).
    pub tinh_tien: Vec<(u32, Vec<Vec3>)>,
    /// Kênh weights F×H (phẳng theo khung) cho nút lưới; None = không có kênh.
    pub hinh: Option<Vec<f32>>,
    pub thong_ke: ThongKeHoatAnh,
}

/// Ảnh đã sẵn để nhúng (byte mã hoá + mime).
#[derive(Clone, Debug, PartialEq)]
pub struct AnhMa {
    pub byte: Vec<u8>,
    /// "image/png" | "image/jpeg".
    pub mime: String,
}

/// Các mảng JSON glTF của phần vật liệu (chỉ số ảnh/texture đã đánh trong cùng lần xuất).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VatLieuJson {
    pub materials: Vec<serde_json::Value>,
    pub textures: Vec<serde_json::Value>,
    pub samplers: Vec<serde_json::Value>,
    pub images: Vec<serde_json::Value>,
}
