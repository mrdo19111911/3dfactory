//! Interface công khai của xuong-va-cham: `use xuong_va_cham::kieu::*;`
//!
//! Sở hữu hàm (mỗi file một mục):
//! - `cau.rs` (TOC-1.1): `kc_cau`, `day_khoi_cau`, `impl TruongKc for Cau` (tâm hiểu là hệ thế giới).
//! - `vien_nang.rs` (TOC-1.2): `diem_gan_doan`, `kc_vien_nang`, `day_khoi_vien_nang`, `impl TruongKc for VienNang`.
//! - `the_gioi.rs` (TOC-1.3): `ra_the_gioi`, `ra_the_gioi_vao`, `hinh_ra_the_gioi`, `ti_le_xuong`,
//!   và phần gộp `kc_hinh`, `day_khoi_hinh`, `day_ra`, `impl TruongKc for HinhVaCham / VaChamTheGioi`.
//! - `luoi_bam.rs` + `kc_luoi.rs` (TOC-1.4): `LuoiBam`, `KcLuoi` (impl TruongKc), `diem_gan_tam_giac`, `kc_vet_can`.
//! - `suy_khung.rs` (TOC-1.5, bản cũ không cần lưới): `dinh_cua_xuong`, `suy_tu_khung`.
//! - `suy_luoi.rs` + `bong_trong.rs`, `chon_hinh.rs`, `kc_hop.rs`, `va_lo.rs` (TOC-1.5, đường chính):
//!   `suy_tu_luoi`, `suy_tu_luoi_ts`, `ThamSoLuoi`, `do_bao_nhom`, `KcHop`.
//!
//! Quy ước: khoảng cách CÓ DẤU (âm = bên trong hình/lưới), pháp tuyến ĐƠN VỊ hướng ra ngoài.
//! Không có hình nào → `(KC_XA, Vec3::Y)`. Điểm trùng tâm/trục (pháp tuyến không xác định) → dùng +Y.

pub use xuong_kieu::kieu::{BoKhung, BoVaCham, Cau, Da, HinhVaCham, Mat4, Vec3, VienNang};

pub use crate::kc_luoi::KcLuoi;
pub use crate::luoi_bam::LuoiBam;
/// Gói sửa TOC-1.4: kiểm lưới (`kiem_luoi::kiem_kin`), hàn đỉnh (`han_dinh::han_dinh`), `KcLuoi::moi_kiem`.
pub use crate::kiem_luoi::{BaoCaoLuoi, LoiLuoi};

/// Khoảng cách trả về khi không có gì để đo (không hình, lưới rỗng).
pub const KC_XA: f32 = f32::MAX;

/// Bộ collider ĐÃ Ở HỆ THẾ GIỚI (tâm/đầu mút đã nhân ma trận xương, bán kính đã nhân tỉ lệ xương).
/// `hinh[i]` cùng thứ tự `BoVaCham::hinh`; trường `xuong` của từng hình giữ nguyên chỉ số xương gốc.
/// `nhom[g]` = chỉ số vào `hinh` của nhóm g, cùng thứ tự `BoVaCham::nhom` (tên nhóm bỏ đi).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VaChamTheGioi {
    pub hinh: Vec<HinhVaCham>,
    pub nhom: Vec<Vec<u32>>,
}

/// Trường khoảng cách: `kc(p)` = (khoảng cách có dấu, âm = bên trong; pháp tuyến đơn vị hướng ra).
/// Cài cho: `Cau`, `VienNang`, `HinhVaCham`, `VaChamTheGioi` (min qua MỌI hình), `KcLuoi`.
pub trait TruongKc {
    fn kc(&self, p: Vec3) -> (f32, Vec3);
    /// b > 0: trường 1-Lipschitz, đúng tuyệt đối khi kc < b và trả ≥ b ở xa hơn → nơi gọi được suy cận dưới
    /// kc(q) ≥ min(kc(p), b) − |q − p| thay vì truy vấn lại. 0 (mặc định) = không bảo đảm.
    fn lip(&self) -> f32 {
        0.0
    }
    /// Chính trường này nếu hỏi được từ nhiều luồng (mặc định: không).
    fn song_song(&self) -> Option<&(dyn TruongKc + Sync)> {
        None
    }
}
