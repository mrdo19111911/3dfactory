//! Interface công khai của bộ kiểm VRM 1.0 (XUAT-4.1): mã lỗi, mức, nhóm, lỗi, tài liệu GLB, hàm kiểm.

pub use crate::ma_loi::{MaLoi, TAT_CA};

/// Mức nghiêm trọng. `kiem-vrm` trả mã thoát 0 khi không có `Loi` nào (cảnh báo không tính).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Muc { Loi, CanhBao }

/// Năm nhóm quy tắc, mỗi nhóm một file `qt_*.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nhom { Gltf, Humanoid, Meta, BieuCam, LoXo }

/// Thứ tự chạy các nhóm trong `kiem`.
pub const MOI_NHOM: [Nhom; 5] = [Nhom::Gltf, Nhom::Humanoid, Nhom::Meta, Nhom::BieuCam, Nhom::LoXo];

/// Một lỗi tìm được.
#[derive(Debug, Clone, PartialEq)]
pub struct LoiVrm {
    pub ma: MaLoi,
    pub muc: Muc,
    /// JSON pointer (RFC 6901) tới chỗ sai, ví dụ "/extensions/VRMC_vrm/meta/commercialUsage";
    /// "" = cả tài liệu (lỗi vỏ GLB).
    pub duong_dan: String,
    /// Mô tả cụ thể (tiếng Việt), có giá trị sai nếu được.
    pub mo_ta: String,
}

impl LoiVrm {
    /// Tạo lỗi với mức mặc định của mã.
    pub fn moi(ma: MaLoi, duong_dan: impl Into<String>, mo_ta: impl Into<String>) -> LoiVrm {
        LoiVrm { ma, muc: ma.muc(), duong_dan: duong_dan.into(), mo_ta: mo_ta.into() }
    }
}

/// Tài liệu GLB đã tách: JSON gốc + chunk BIN (rỗng nếu không có).
#[derive(Debug, Clone, PartialEq)]
pub struct TaiLieu {
    pub json: serde_json::Value,
    pub bin: Vec<u8>,
}

impl TaiLieu {
    /// Tách GLB (header 12 byte, chunk JSON, chunk BIN tuỳ chọn) — viết tay, không dùng bộ ghi.
    /// Lỗi vỏ trả mã GLTF_MAGIC / GLTF_DO_DAI / GLTF_CHUNK / GLTF_JSON.
    pub fn tu_byte(byte: &[u8]) -> Result<TaiLieu, LoiVrm> {
        crate::tach_glb::tach(byte)
    }
}

/// Chạy cả 5 nhóm quy tắc theo thứ tự `MOI_NHOM`.
pub fn kiem(tl: &TaiLieu) -> Vec<LoiVrm> {
    let mut ra = Vec::new();
    for n in MOI_NHOM {
        ra.extend(kiem_nhom(tl, n));
    }
    ra
}

/// Chạy một nhóm quy tắc.
pub fn kiem_nhom(tl: &TaiLieu, nhom: Nhom) -> Vec<LoiVrm> {
    let mut ra = Vec::new();
    match nhom {
        Nhom::Gltf => crate::qt_gltf::kiem(tl, &mut ra),
        Nhom::Humanoid => crate::qt_humanoid::kiem(tl, &mut ra),
        Nhom::Meta => crate::qt_meta::kiem(tl, &mut ra),
        Nhom::BieuCam => crate::qt_bieu_cam::kiem(tl, &mut ra),
        Nhom::LoXo => crate::qt_lo_xo::kiem(tl, &mut ra),
    }
    ra
}

/// Đếm số lỗi mức `Loi` (bỏ cảnh báo).
pub fn so_loi(ds: &[LoiVrm]) -> usize {
    ds.iter().filter(|l| l.muc == Muc::Loi).count()
}
