//! Nếp nhăn mặt: 8 vùng nếp (mặt nạ UV), độ đậm theo TrongNut, độ nén cạnh của lưới biến dạng.
//! Dữ liệu giả: `gia` (mảng phẳng, nén/giãn). Mỗi khung: `NenVung::do_dam` (= `BoNenCanh::tinh` trên
//! đỉnh vùng → `VungDinh::gop`, 8 số) → `trong_so_nep::nep(w, Some(..))`.

pub mod gia;
pub mod kieu;
pub mod nen_canh;
pub mod nen_vung;
pub mod trong_so_nep;
pub mod vung_dinh;
pub mod vung_nep;

pub use nen_canh::{BoNenCanh, SaiSoDinh};
pub use nen_vung::NenVung;
pub use vung_dinh::VungDinh;
