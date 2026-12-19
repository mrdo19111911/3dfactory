//! Mô tả vật liệu, ảnh và nhóm mặt lưới — THUẦN DỮ LIỆU (không GPU), để đọc GLB, vẽ và xuất dùng chung.
//! Bộ vẽ (XEM) tự đổi `MoTaVatLieu` sang vật liệu GPU của mình.

use std::ops::Range;

/// Loại bề mặt của một nhóm mặt (KIEN_TRUC §6): bộ vẽ chọn shader, bộ xuất chọn tham số theo đây.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LoaiBe {
    #[default]
    Da,
    /// Nhãn cầu, giác mạc, mống mắt.
    Mat,
    Rang,
    /// Lưỡi.
    Luoi,
    /// Lợi (nướu).
    Loi,
    Toc,
    Vai,
    Khac,
}

/// Một nhóm tam giác liền nhau của lưới dùng chung một vật liệu (tương ứng một primitive glTF).
/// `tam` là khoảng chỉ số TAM GIÁC trong `NhanVat::tam`; các nhóm không chồng nhau, nằm trong [0, số tam).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NhomLuoi {
    pub tam: Range<u32>,
    /// Chỉ số vào danh sách `MoTaVatLieu` đi kèm nhân vật (0 = vật liệu đầu/mặc định).
    pub vat_lieu: u32,
    pub loai: LoaiBe,
}

/// Cách dùng kênh alpha (như `alphaMode` glTF).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CheDoAlpha {
    #[default]
    Duc,
    /// Cắt ở ngưỡng (alphaCutoff).
    Cat(f32),
    Tron,
}

/// Vật liệu PBR kim loại–độ nhám kiểu glTF + vài tham số da/tóc. Ảnh là chỉ số vào danh sách `Anh` đi kèm.
#[derive(Clone, Debug, PartialEq)]
pub struct MoTaVatLieu {
    pub ten: String,
    pub loai: LoaiBe,
    /// baseColorFactor RGBA tuyến tính.
    pub mau_goc: [f32; 4],
    pub anh_mau: Option<u32>,
    pub anh_phap: Option<u32>,
    /// Ảnh metallicRoughness (G = nhám, B = kim loại).
    pub anh_kim_nham: Option<u32>,
    pub kim_loai: f32,
    pub nham: f32,
    pub alpha: CheDoAlpha,
    pub hai_mat: bool,
    /// Màu tán xạ dưới da (tuyến tính) và bán kính tán xạ (mét); 0 = không dùng.
    pub tan_xa: [f32; 3],
    pub ban_kinh_tan_xa: f32,
}

impl Default for MoTaVatLieu {
    fn default() -> Self {
        MoTaVatLieu {
            ten: String::new(),
            loai: LoaiBe::Da,
            mau_goc: [1.0; 4],
            anh_mau: None,
            anh_phap: None,
            anh_kim_nham: None,
            kim_loai: 0.0,
            nham: 0.5,
            alpha: CheDoAlpha::Duc,
            hai_mat: false,
            tan_xa: [0.0; 3],
            ban_kinh_tan_xa: 0.0,
        }
    }
}

/// Ảnh RGBA 8 bit thô, hàng từ trên xuống. Bất biến: `dl.len() == rong · cao · 4`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnhRgba8 {
    pub rong: u32,
    pub cao: u32,
    pub dl: Vec<u8>,
    /// true = màu sRGB (ảnh màu); false = dữ liệu tuyến tính (pháp tuyến, nhám).
    pub srgb: bool,
}

/// Ảnh đi kèm vật liệu: byte đã mã hoá sẵn (PNG/JPEG, ghi thẳng vào GLB) hoặc điểm ảnh thô.
#[derive(Clone, Debug, PartialEq)]
pub enum Anh {
    /// `mime` = "image/png" | "image/jpeg".
    Ma { byte: Vec<u8>, mime: String },
    Tho(AnhRgba8),
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mac_dinh_hop_ly() {
        let v = MoTaVatLieu::default();
        assert_eq!(v.mau_goc, [1.0; 4]);
        assert_eq!(v.alpha, CheDoAlpha::Duc);
        assert_eq!(NhomLuoi::default().tam, 0..0);
    }
}
