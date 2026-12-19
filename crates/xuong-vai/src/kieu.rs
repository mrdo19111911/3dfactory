//! Interface công khai của quần áo (VAI-0.2). Hệ glTF (mét, y lên, mặt +z), f32.
//!
//! Luồng: `KhoDo::nap` → `phan_loai_manh` (Om/Rong/Cung + LopDo) → `vua_dang` → mảnh ôm: `chuyen_trong_so`,
//! `bam_truot`, `mat_na_an`, `day_ao`, `do_xuyen`; mảnh rộng: `proxy` + `ghim_than` + `vai_rong` (XPBD);
//! khi xuất VRM: `vay_lo_xo`. Khoảng cách tới thân luôn qua `TruongKc` (kc có dấu, âm = trong thân).

use std::path::Path;
use std::sync::Arc;

pub use xuong_kieu::kieu::{Anh, BoKhung, Da, MoTaVatLieu, Vec2, Vec3, Xuong};
pub use xuong_pbd::kieu::{Ghim, RangBuocKeo, RangBuocUon, ThamSoVai, Vai};
pub use xuong_toc::kieu::KetQuaToc;
/// Thân đích để mặc đồ (mượn, không chép) = `xuong_toc::kieu::ThanToc` (cùng trường: dinh, tam, khung: &BoKhung,
/// da, moc) — một kiểu dùng chung cho tóc và áo. `dinh` = lưới ở tư thế đang xét; `moc` = mốc thân có tên
/// (NGUON-7.2: "dinh_dau", "vai_trai", "eo", "hong"…, hệ glTF).
pub use xuong_toc::kieu::ThanToc as ThanMac;
pub use xuong_va_cham::kieu::{TruongKc, VaChamTheGioi};

/// Khoảng hở mặc định áo–thân sau vừa dáng / đẩy áo (mét).
pub const KHOANG_HO: f32 = 0.005;

/// Cách mảnh đi theo thân.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LoaiManh {
    /// Ôm sát: đi theo da (chuyển trọng số + bám).
    #[default]
    Om,
    /// Rộng: mô phỏng vải XPBD ghim vào thân (váy, áo choàng).
    Rong,
    /// Cứng: gắn trọn vào MỘT xương (giày, kính, khuyên, mũ cứng).
    Cung,
}

/// Lớp đồ để xếp chồng và báo xung đột lớp (KIEN_TRUC #36).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LopDo {
    /// Đồ lót, đồ bơi, tất.
    Trong,
    /// Áo, váy, quần, áo khoác.
    #[default]
    Ngoai,
    /// Giày, dép, boot.
    Giay,
    /// Kính, mũ, găng, khuyên, trang sức.
    PhuKien,
}

impl LoaiManh {
    /// Tên trong JSON: "om" | "rong" | "cung".
    pub fn ten(self) -> &'static str {
        match self {
            LoaiManh::Om => "om",
            LoaiManh::Rong => "rong",
            LoaiManh::Cung => "cung",
        }
    }
    pub fn tu_ten(s: &str) -> Option<LoaiManh> {
        [LoaiManh::Om, LoaiManh::Rong, LoaiManh::Cung].into_iter().find(|l| l.ten() == s)
    }
}

impl LopDo {
    /// Tên trong JSON: "trong" | "ngoai" | "giay" | "phu_kien".
    pub fn ten(self) -> &'static str {
        match self {
            LopDo::Trong => "trong",
            LopDo::Ngoai => "ngoai",
            LopDo::Giay => "giay",
            LopDo::PhuKien => "phu_kien",
        }
    }
    pub fn tu_ten(s: &str) -> Option<LopDo> {
        [LopDo::Trong, LopDo::Ngoai, LopDo::Giay, LopDo::PhuKien].into_iter().find(|l| l.ten() == s)
    }
}

/// Một mảnh đồ (một lưới/primitive). Tam giác ngược chiều kim đồng hồ nhìn từ ngoài.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manh {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    /// UV mỗi đỉnh (glTF, v xuống); rỗng = không có.
    pub uv: Vec<Vec2>,
    /// Chỉ số vào `BoDo::vat_lieu`; None = vật liệu mặc định.
    pub vat_lieu: Option<u32>,
    pub loai: LoaiManh,
    pub lop: LopDo,
    /// Da theo khung thân đích (sau `chuyen_trong_so`); None = chưa gắn.
    pub da: Option<Da>,
}

/// Một bộ đồ của kho.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoDo {
    /// Tên bộ (khoá `bo` của `_ket_qua.json`).
    pub ten: String,
    /// Đường dẫn/nguồn gốc (file GLB của kho).
    pub nguon: String,
    pub manh: Vec<Manh>,
    pub vat_lieu: Vec<MoTaVatLieu>,
    /// Dùng chung: chép bộ (mỗi bước kéo thanh) không chép ảnh.
    pub anh: Arc<Vec<Anh>>,
}

/// Kho bộ đồ. `liet_ke` trả tên theo thứ tự XÁC ĐỊNH (thứ tự trong kho).
pub trait KhoDo {
    fn liet_ke(&self) -> Vec<String>;
    fn nap(&self, ten: &str) -> Result<BoDo, String>;
}

/// Một dòng của `quan_ao/_ket_qua.json` (mục `bo[]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MucKho {
    /// Khoá `bo`.
    pub ten: String,
    /// Khoá `file` (tên GLB trong thư mục kho).
    pub file: String,
    /// Khoá `nguon`.
    pub nguon: String,
    /// Khoá `manh` (tên "node|vật liệu").
    pub manh: Vec<String>,
    /// Khoá `tri` (tổng số tam giác).
    pub so_tam: u32,
}

/// Bộ đọc GLB → BoDo (đã đổi sang hệ glTF, mảnh theo primitive, `loai`/`lop` mặc định).
/// Chờ `xuong-glb` (XUAT-8.1): crate ứng dụng cài trait này rồi đưa cho `nap_kho::KhoThuMuc`.
pub trait DocGlb {
    fn doc(&self, duong: &Path) -> Result<BoDo, String>;
}

/// Ghi đè tay phân loại (`phan_loai_manh.json`): khớp theo tên bộ + tên mảnh; None = giữ kết quả luật.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhiDeManh {
    pub bo: String,
    pub manh: String,
    pub loai: Option<LoaiManh>,
    pub lop: Option<LopDo>,
}

mod mo_phong;
pub use mo_phong::*;
