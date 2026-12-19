//! Interface công khai của miền MẶT. Hệ glTF: mét, y lên, mặt nhìn +z, "Left" = trái NHÂN VẬT = +x.
//! Kiểu lõi (Vec3, Trs, NhanVat, Da, Hinh, KhopDinh) lấy từ `xuong-kieu`; kiểu còn thiếu ở lõi nằm tạm trong
//! `crate::tam` (chờ LÕI/NGUỒN).

use std::fmt;

pub use crate::tam::{KhopRigify, NhomTrongSo};
pub use xuong_kieu::kieu::{Da, Hinh, KhopDinh, LoiKieu, NhanVat, Quat, Trs, Vec3};

pub use crate::nut::{NutArkit, SO_NUT, TEN_ARKIT};

/// Trọng số 52 núm, mỗi ô 0..1, chỉ số = `NutArkit::chi_so`.
pub type TrongNut = [f32; SO_NUT];

/// Tám vùng mặt, mỗi vùng một cài đặt `VungMat` (crate `xuong-mat-vung`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VungTen { May, Mi, NhanCau, Mui, Ma, Moi, Ham, Luoi }

/// Mức chất lượng: game (nút gạt + vài xương) hay phim (150–200 xương + hình sửa).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Muc { #[default] Game, Phim }

/// Giá trị `XuongMat::cha` khi xương là gốc (không cha trong danh sách).
pub const KHONG_CHA: u16 = u16::MAX;

/// Một xương mặt; đầu/đuôi là tổ hợp đỉnh nên đi theo dáng mặt. `cha` = chỉ số trong cùng danh sách
/// (`KHONG_CHA` = gốc, sẽ gắn dưới `head` của thân khi ghép).
#[derive(Clone, Debug, PartialEq)]
pub struct XuongMat { pub ten: String, pub cha: u16, pub dau: KhopDinh, pub duoi: KhopDinh }

/// Delta lưu trong khung tiếp tuyến–pháp tuyến của từng đỉnh (t, b, n) để đi theo dáng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HinhKhung { pub chi_so: Vec<u32>, pub delta_khung: Vec<[f32; 3]> }

/// Hình sửa: kích hoạt = tích các trọng số núm trong `kich` (mỗi cặp: núm, trọng số tại đó đạt đủ).
#[derive(Clone, Debug, PartialEq)]
pub struct HinhSua { pub ten: String, pub kich: Vec<(NutArkit, f32)>, pub hinh: HinhKhung }

/// Bảng lái: mỗi dòng = (núm, chỉ số xương trong `RaVung::xuong`, TRS lệch ở trọng số 1).
/// Tư thế xương = Σ trọng số × Trs (dời cộng tuyến tính, xoay cộng log-quat, co giãn 1 + Σ w(s − 1)).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangLai { pub dong: Vec<(NutArkit, u16, Trs)> }

/// Đầu vào để một vùng dựng xương + trọng số. `luoi` = nhân vật (lưới nghỉ đã kéo dáng), `nen_goc` = lưới mặt gốc.
pub struct VaoVung<'a> {
    pub luoi: &'a NhanVat,
    pub nen_goc: &'a [Vec3],
    pub l3: &'a [Hinh],
    pub nhom: &'a NhomTrongSo,
    pub khop: &'a KhopRigify,
    pub muc: Muc,
}

/// Kết quả dựng một vùng: xương, da CSR (chỉ số xương = vị trí trong `xuong`), bảng lái, hình sửa.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaVung { pub xuong: Vec<XuongMat>, pub da: Da, pub bang: BangLai, pub sua: Vec<HinhSua> }

/// Một vùng mặt. Object-safe để `tron`/`nuong` nhận `&[&dyn VungMat]`.
pub trait VungMat {
    fn ten(&self) -> VungTen;
    /// Các núm vùng này nhận.
    fn nut(&self) -> &'static [NutArkit];
    /// Dựng xương + trọng số + bảng lái + hình sửa.
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat>;
    /// Núm → tư thế (TRS lệch, hệ thế giới quanh đầu xương) của xương vùng; `tu_the.len() == ra.xuong.len()`.
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]);
    /// Xương theo xương: (xương theo, xương dẫn, hệ số), vd mí theo mắt 0,25.
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)];
}

/// Lỗi của miền MẶT (thông báo tiếng Việt).
#[derive(Clone, Debug, PartialEq)]
pub enum LoiMat {
    /// Thiếu dữ liệu đầu vào (nhóm trọng số, khớp, hình L3…).
    ThieuDuLieu(String),
    /// Mảng `vat` dài `co`, cần `can`.
    KichThuoc { vat: String, can: usize, co: usize },
    /// Lỗi từ lõi kiểu.
    Kieu(LoiKieu),
    Khac(String),
}

impl fmt::Display for LoiMat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiMat::ThieuDuLieu(v) => write!(f, "thiếu dữ liệu mặt: {v}"),
            LoiMat::KichThuoc { vat, can, co } => write!(f, "{vat}: cần {can} phần tử, có {co}"),
            LoiMat::Kieu(l) => write!(f, "lỗi kiểu lõi: {l}"),
            LoiMat::Khac(v) => write!(f, "{v}"),
        }
    }
}

impl std::error::Error for LoiMat {}

impl From<LoiKieu> for LoiMat {
    fn from(l: LoiKieu) -> Self {
        LoiMat::Kieu(l)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn loi_tieng_viet() {
        assert!(LoiMat::ThieuDuLieu("L3".into()).to_string().contains("thiếu"));
    }
}
