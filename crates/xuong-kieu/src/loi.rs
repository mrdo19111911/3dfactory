//! Lỗi chung của lõi kiểu. Mọi thông báo bằng tiếng Việt, nêu rõ vật nào sai và sai thế nào.

use std::fmt;

/// Lỗi khi dựng hoặc kiểm tra kiểu lõi (khung, da, lưới, chuyển động, toán).
#[derive(Clone, Debug, PartialEq)]
pub enum LoiKieu {
    /// Mảng `vat` dài `co` phần tử, cần `can`.
    KichThuoc { vat: String, can: usize, co: usize },
    /// Hai xương (hoặc hai mục) cùng tên.
    TenTrung(String),
    /// Xương `xuong` có cha `cha` không đứng trước nó (cần cha < chỉ số).
    ChaSau { xuong: usize, cha: usize },
    /// Chỉ số `chi_so` trong `vat` vượt giới hạn (phải < `gioi_han`).
    ChiSoNgoai { vat: String, chi_so: usize, gioi_han: usize },
    /// Có NaN/vô cực trong `vat`.
    KhongHuuHan(String),
    /// Giá trị âm không hợp lệ (ví dụ độ dài xương < 0).
    GiaTriAm(String),
    /// Tổng trọng số của đỉnh `dinh` là `tong`, cần 1 (sai số `nguong::TONG_TRONG_SO`).
    TongTrongSo { dinh: usize, tong: f32 },
    /// Dãy chỉ số trong `vat` không tăng dần ngặt.
    KhongTang(String),
    /// Xương/véc-tơ có độ dài 0 nên không dựng được hệ trục.
    DoDaiKhong(String),
    /// Tên VRM lạ hoặc trỏ sai xương.
    TenVrmSai(String),
    /// Lỗi khác, kèm mô tả.
    Khac(String),
}

impl fmt::Display for LoiKieu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiKieu::KichThuoc { vat, can, co } => write!(f, "{vat}: cần {can} phần tử, có {co}"),
            LoiKieu::TenTrung(t) => write!(f, "tên bị trùng: {t}"),
            LoiKieu::ChaSau { xuong, cha } => {
                write!(f, "xương {xuong} có cha {cha}: cha phải đứng trước con (cha < chỉ số)")
            }
            LoiKieu::ChiSoNgoai { vat, chi_so, gioi_han } => {
                write!(f, "{vat}: chỉ số {chi_so} vượt giới hạn (phải < {gioi_han})")
            }
            LoiKieu::KhongHuuHan(v) => write!(f, "{v}: có NaN hoặc vô cực"),
            LoiKieu::GiaTriAm(v) => write!(f, "{v}: giá trị âm không hợp lệ"),
            LoiKieu::TongTrongSo { dinh, tong } => {
                write!(f, "đỉnh {dinh}: tổng trọng số da là {tong}, cần 1 ± 1e-5")
            }
            LoiKieu::KhongTang(v) => write!(f, "{v}: chỉ số phải tăng dần ngặt"),
            LoiKieu::DoDaiKhong(v) => write!(f, "{v}: độ dài bằng 0, không dựng được hệ trục"),
            LoiKieu::TenVrmSai(v) => write!(f, "tên VRM sai: {v}"),
            LoiKieu::Khac(v) => write!(f, "{v}"),
        }
    }
}

impl std::error::Error for LoiKieu {}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn thong_bao_tieng_viet() {
        let l = LoiKieu::ChaSau { xuong: 2, cha: 3 };
        assert!(l.to_string().contains("cha phải đứng trước con"));
    }
}
