//! Kiểu vật liệu, đèn, nền của bộ vẽ (thuần dữ liệu, thuộc interface — `kieu.rs` `pub use` lại).
//! Màu là RGB TUYẾN TÍNH 0..1. Đổi từ `xuong_kieu::kieu::MoTaVatLieu` sang đây là việc của ứng dụng.

use crate::kieu::{IdAnh, IdLuoi, Vec3};

/// Vật liệu da: ảnh màu + ảnh pháp tuyến + tán xạ dưới da xấp xỉ (XEM-3.3).
#[derive(Clone, Debug, PartialEq)]
pub struct VlDa {
    pub mau: Option<IdAnh>,
    /// Màu gốc (nhân với ảnh màu nếu có).
    pub mau_goc: [f32; 3],
    /// Ảnh pháp tuyến không gian tiếp tuyến (cần `uv`).
    pub phap: Option<IdAnh>,
    /// Độ nhám 0..1.
    pub nham: f32,
    /// Màu dưới da (tuyến tính).
    pub tan_xa: [f32; 3],
    /// Bán kính tán xạ (m); 0 = tắt tán xạ.
    pub ban_kinh_tan_xa: f32,
    /// Màu + độ nhám thứ hai, trộn mềm theo `uv.x` của lưới (0 = màu gốc, 1 = màu này): môi trên da, họng sau lợi.
    pub vung_2: Option<([f32; 3], f32)>,
    /// Vùng phụ thứ hai (màu, nhám) của da, trộn theo mặt nạ `uv.y` (quầng ngực); None = không dùng.
    pub vung_3: Option<([f32; 3], f32)>,
}

/// Mã ảnh ĐẶC BIỆT (không bao giờ là id thật): `VlToc { anh_alpha: Some(ANH_SOI), .. }` = tóc SỢI (XEM-5.1) — lưới là
/// các dải dựng bởi `toc_soi_luoi::luoi_soi`, vẽ bằng `vl_toc`; không có ảnh alpha. Chỉ `mau`, `lech_bong`, `nham` được dùng.
/// Kho ảnh KHÔNG BAO GIỜ nhận id này: `KhoAnh::tai(ANH_SOI, _)` trả `Err` (có test), nên không thể nhầm với ảnh thật.
pub const ANH_SOI: IdAnh = IdAnh::MAX;

/// Vật liệu tóc (Kajiya-Kay 2 vệt, XEM-5.1/5.2).
#[derive(Clone, Debug, PartialEq)]
pub struct VlToc {
    pub mau: [f32; 3],
    /// Ảnh alpha của tóc thẻ (kênh A).
    pub anh_alpha: Option<IdAnh>,
    /// Độ dời hai vệt sáng dọc sợi (vệt chính, vệt phụ), đơn vị theo pháp tuyến.
    pub lech_bong: [f32; 2],
    /// Độ nhám 0..1.
    pub nham: f32,
    /// Độ đậm của ảnh sợi 0..1: 0 = màu phẳng, 1 = màu theo RGB của ảnh.
    pub soi: f32,
}

/// Vật liệu vải: hai mặt, vệt bóng mờ (sheen) (XEM-5.3).
#[derive(Clone, Debug, PartialEq)]
pub struct VlVai {
    pub mau: Option<IdAnh>,
    pub mau_goc: [f32; 3],
    pub phap: Option<IdAnh>,
    /// Cường độ sheen 0..1.
    pub bong_mo: f32,
}

/// Vật liệu mắt: giác mạc trong suốt khúc xạ mống (XEM-5.4).
#[derive(Clone, Debug, PartialEq)]
pub struct VlMat {
    /// Ảnh mống mắt (theo `uv`).
    pub mong: Option<IdAnh>,
    /// Chiết suất giác mạc (người ≈ 1,376).
    pub chiet_suat: f32,
    /// Độ sâu mống sau giác mạc (m).
    pub sau_mong: f32,
    /// Màu mống của mắt thủ tục (khi không có ảnh); None = mống xanh nâu mẫu.
    pub mau_mong: Option<[f32; 3]>,
    /// (màu nền, mức 0..1): pha cả con mắt về màu nền phẳng không bóng; mức 1 = mắt đủ.
    pub hoa: ([f32; 3], f32),
}

/// Vật liệu của một vật. `Don` = màu đặc, dùng cho đồ thử và vật phụ.
#[derive(Clone, Debug, PartialEq)]
pub enum VatLieu {
    Don([f32; 3]),
    Da(VlDa),
    Toc(VlToc),
    Vai(VlVai),
    Mat(VlMat),
}

impl VatLieu {
    /// Các ảnh vật liệu này dùng (tối đa 2).
    pub fn cac_anh(&self) -> [Option<IdAnh>; 2] {
        match self {
            VatLieu::Don(_) => [None, None],
            VatLieu::Da(v) => [v.mau, v.phap],
            VatLieu::Toc(v) => [v.anh_alpha.filter(|&a| a != ANH_SOI), None],
            VatLieu::Vai(v) => [v.mau, v.phap],
            VatLieu::Mat(v) => [v.mong, None],
        }
    }
}

/// Một vật trong cảnh: lưới đã tải + vật liệu.
#[derive(Clone, Debug, PartialEq)]
pub struct VatVe {
    pub luoi: IdLuoi,
    pub vat_lieu: VatLieu,
    /// false = bỏ qua khi vẽ (vẫn giữ bộ đệm).
    pub hien: bool,
    /// Mã chọn trả lại cho ứng dụng khi bấm trúng; 0 = không chọn được.
    pub ma_chon: u32,
}

/// Đèn hướng (như mặt trời) hoặc đèn điểm (`diem`). Cảnh có ít nhất 1 đèn → vẽ kiểu mới (xem `den.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Den {
    /// Hướng ánh sáng ĐI (từ đèn tới cảnh), đơn vị.
    pub huong: Vec3,
    pub mau: [f32; 3],
    /// Độ rọi (1,0 → ô xám 18 % ra ≈ 118/255 sau tông, XEM-4.1).
    pub cuong_do: f32,
    /// true = đèn đổ bóng (bộ vẽ chỉ làm bóng cho đèn ĐẦU TIÊN có cờ này).
    pub bong: bool,
    /// Some(p) = đèn ĐIỂM đặt tại p (m), độ rọi = cuong_do / d², bỏ qua `huong`; None = đèn hướng (XEM-4.1).
    pub diem: Option<Vec3>,
}

/// Nền sau cảnh. Đường vẽ được chọn TƯỜNG MINH theo biến thể (không so bằng giá trị):
/// `DaiMau`/`Phang` → nền/sàn MỚI (ACES + sRGB, sàn đặc, bóng tiếp xúc khi `Canh.san`);
/// `TroiCu` → ĐƯỜNG CŨ (trời cũ, lưới sàn vạch, không bóng tiếp xúc) — chỉ cho ảnh chuẩn cũ (`nen::NEN_KIEM_CU`).
#[derive(Clone, Debug, PartialEq)]
pub enum Nen {
    /// Dải màu dọc (trên, dưới), tuyến tính.
    DaiMau([f32; 3], [f32; 3]),
    Phang([f32; 3]),
    /// Nền trời của crate cũ (ảnh chuẩn XEM-1.1/1.4/6.2); ánh trời của vật = `TROI_CU`.
    TroiCu,
}

/// Ánh trời (trên, dưới) tuyến tính mà `Nen::TroiCu` đưa cho vật kiểu mới — giá trị cũ của `Nen::default()`.
pub const TROI_CU: ([f32; 3], [f32; 3]) = ([0.35, 0.4, 0.5], [0.08, 0.08, 0.1]);

impl Nen {
    /// (trên, dưới) tuyến tính chưa làm sạch; `Phang(c)` → (c, c); `TroiCu` → `TROI_CU`.
    pub fn tren_duoi(&self) -> ([f32; 3], [f32; 3]) {
        match self {
            Nen::DaiMau(t, d) => (*t, *d),
            Nen::Phang(c) => (*c, *c),
            Nen::TroiCu => TROI_CU,
        }
    }

    /// true = vẽ nền/sàn theo ĐƯỜNG CŨ (chỉ `TroiCu`).
    pub fn duong_cu(&self) -> bool {
        matches!(self, Nen::TroiCu)
    }
}

impl Default for VlDa {
    fn default() -> Self {
        VlDa { mau: None, mau_goc: [0.8, 0.6, 0.5], phap: None, nham: 0.5, tan_xa: [0.9, 0.3, 0.2], ban_kinh_tan_xa: 0.005, vung_2: None, vung_3: None }
    }
}

impl Default for VlToc {
    fn default() -> Self {
        VlToc { mau: [0.15, 0.1, 0.07], anh_alpha: None, lech_bong: [0.05, -0.1], nham: 0.4, soi: 0.0 }
    }
}

impl Default for VlVai {
    fn default() -> Self {
        VlVai { mau: None, mau_goc: [0.5, 0.5, 0.6], phap: None, bong_mo: 0.5 }
    }
}

impl Default for VlMat {
    fn default() -> Self {
        VlMat { mong: None, chiet_suat: 1.376, sau_mong: 0.002, mau_mong: None, hoa: ([0.0; 3], 1.0) }
    }
}

impl Default for VatLieu {
    fn default() -> Self {
        VatLieu::Don([0.8; 3])
    }
}

impl Default for VatVe {
    fn default() -> Self {
        VatVe { luoi: 0, vat_lieu: VatLieu::default(), hien: true, ma_chon: 0 }
    }
}

impl Default for Den {
    /// Đèn chính chếch trên–trái–trước, trắng, có bóng. Nhẹ (4/3) vì nền app đã có ánh sáng môi trường
    /// (`den::HE_SO_MOI_TRUONG`): cộng lại độ rọi trung bình = 1; đèn còn để có bóng mềm và điểm sáng.
    fn default() -> Self {
        Den { huong: Vec3::new(-0.4, -1.0, -0.6).normalize(), mau: [1.0; 3], cuong_do: 4.0 / 3.0, bong: true, diem: None }
    }
}

impl Default for Nen {
    /// `TroiCu` (đường cũ, giữ ảnh chuẩn/test cũ). Ứng dụng muốn nền/sàn mới dùng `nen::NEN_APP`.
    fn default() -> Self {
        Nen::TroiCu
    }
}
