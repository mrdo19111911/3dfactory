//! Cửa vào DUY NHẤT của lõi kiểu cho mọi miền: `use xuong_kieu::kieu::*;`
//!
//! # Hệ trục và quy ước (bắt buộc cho mọi miền)
//! - Hệ glTF / VRM 1.0: đơn vị MÉT, **y lên**, nhân vật **nhìn về +z**, **+x = bên TRÁI nhân vật**.
//!   Nơi duy nhất đổi trục từ hệ Python (z lên, mặt −y) là miền NGUỒN (`xuong-nguon::doi_truc`).
//! - Số thực f32 (glam `Vec2/Vec3/Quat/Mat3/Mat4`); miền cần f64 bên trong dùng `DVec3/DQuat/DMat3/DMat4`
//!   rồi ép f32 ở đầu ra. Quaternion (x, y, z, w); `a * b` = xoay b trước rồi a.
//! - Xương: `Xuong::nghi` = ma trận xương → thế giới lúc nghỉ, cột W = đầu xương, **cột Y = hướng đầu→đuôi**
//!   (quy ước Blender, để luật trục và ChuyenDong của Python dùng lại nguyên). Danh sách xương CHA TRƯỚC CON.
//! - Da: CSR theo đỉnh, không giới hạn số xương mỗi đỉnh, mỗi hàng Σw = 1.
//! - `ChuyenDong` = độ lệch so với nghỉ (cục bộ = `xoay_nghỉ ∘ xoay[f,b]`); `HoatAnh` = tuyệt đối kiểu glTF.
//! - Nút gạt (`Hinh`) cộng vào lưới nghỉ TRƯỚC khi gắn da.
//!
//! # Tên chuẩn (khi file miền gọi khác)
//! `Khung` → `BoKhung`; `DaCsr` → `Da`; `Luoi`/`NhanVatKhung` → `NhanVat`; `HinhThua` → `Hinh`;
//! `VatLieu` (thuần dữ liệu) → `MoTaVatLieu`; `cuc_bo()` → `dong_hoc::cuc_bo_khung`/`tu_the_khung`;
//! `chuyen_dong_nghi` → `ChuyenDong::nghi`; `gan_da(dinh, da, mt)` → `lbs::lbs_dinh` (hoặc trait `GanDa`);
//! `ChuyenDong.ghi_chu`/meta → `ChuyenDong::meta`. `LenhCam`/`Doan` KHÔNG ở lõi (ở `xuong-ve`, KIEN_TRUC §6).
//!
//! # Ví dụ (doc-test; thêm: `examples/vi_du.rs`)
//! Dựng khung xương từ đầu/đuôi, tra theo tên và theo tên VRM:
//! ```
//! use xuong_kieu::kieu::*;
//! let x = |ten: &str, cha, dau: Vec3, duoi: Vec3| Xuong {
//!     ten: ten.into(),
//!     cha,
//!     nghi: khung_tu_dau_duoi(dau, duoi, Vec3::Z).unwrap(),
//!     dai: dau.distance(duoi),
//!     lop: LopXuong::Chinh,
//! };
//! let (vai, khuyu, co_tay) = (Vec3::new(0.2, 1.4, 0.0), Vec3::new(0.5, 1.4, 0.0), Vec3::new(0.75, 1.4, 0.0));
//! let xuong = vec![x("canh_tay", None, vai, khuyu), x("cang_tay", Some(0), khuyu, co_tay)];
//! let k = BoKhung::moi(xuong, vec![(TenVrm::LeftUpperArm, 0), (TenVrm::LeftLowerArm, 1)]).unwrap();
//! assert_eq!(k.vi_tri("cang_tay"), Some(1));
//! assert_eq!(k.vrm_xuong(TenVrm::LeftLowerArm), Some(1));
//! assert!(k.duoi(1).abs_diff_eq(co_tay, 1e-6));
//! ```
//! Động học thuận (FK): tư thế khung `f` của một `ChuyenDong` → ma trận xương → thế giới:
//! ```
//! use xuong_kieu::kieu::*;
//! let nv = gia::nhan_vat_gia(12, 25);
//! let cd = gia::chuyen_dong_gia(&nv, 17); // khuỷu gập 0 → 90° → 0
//! let (mut tt, mut tg) = (TuThe::default(), Vec::new());
//! tu_the_khung(&nv, &cd, 0, &mut tt);
//! the_gioi(&nv.khung, &tt, &mut tg);
//! assert!(tg.iter().zip(&nv.khung.xuong).all(|(w, x)| w.abs_diff_eq(x.nghi, 1e-6))); // khung 0 = nghỉ
//! tu_the_khung(&nv, &cd, 8, &mut tt);
//! the_gioi(&nv.khung, &tt, &mut tg);
//! let i = nv.khung.vi_tri("cang_tay").unwrap();
//! let c = nv.khung.xuong[i].cha.unwrap();
//! let goc = tg[c].y_axis.truncate().angle_between(tg[i].y_axis.truncate());
//! assert!((goc.to_degrees() - 90.0).abs() < 1e-3);
//! ```
//! Gắn da tuyến tính (LBS): tư thế nghỉ cho lại lưới gốc; bộ nhớ tạm do người gọi giữ (`lbs_vao`):
//! ```
//! use xuong_kieu::kieu::*;
//! let nv = gia::nhan_vat_gia(12, 25);
//! let mut ra = Vec::new();
//! lbs(&nv, &nv.tu_the_nghi(), &mut ra);
//! assert!(ra.iter().zip(&nv.dinh).all(|(a, b)| a.distance(*b) <= 1e-6));
//! let cd = gia::chuyen_dong_gia(&nv, 17);
//! let (mut tt, mut tam, mut ra2) = (TuThe::default(), BoNhoLbs::default(), Vec::new());
//! tu_the_khung(&nv, &cd, 8, &mut tt);
//! lbs(&nv, &tt, &mut ra);
//! lbs_vao(&nv, &tt, &mut tam, &mut ra2);
//! assert_eq!(ra, ra2);
//! assert!(ra.last().unwrap().distance(*nv.dinh.last().unwrap()) > 0.1); // đầu ống đã đi theo cẳng tay
//! ```

pub use glam::{DMat3, DMat4, DQuat, DVec3, Mat3, Mat4, Quat, Vec2, Vec3};

pub use crate::bam::bam_f32;
pub use crate::bieu_cam::BieuCamXuong;
pub use crate::chuyen_dong::{ChuyenDong, HoatAnh, KenhXuong, TuThe};
pub use crate::da::Da;
pub use crate::gan_da::GanDa;
pub use crate::ke::ke_dinh;
pub use crate::khop_dinh::KhopDinh;
pub use crate::khung::{BoKhung, LopXuong, Xuong};
pub use crate::lo_xo::{BoVaCham, Cau, ChuoiLoXo, HinhVaCham, KhopLoXo, VienNang};
pub use crate::loi::LoiKieu;
pub use crate::luoi::{Hinh, NhanVat};
pub use crate::may_nguoi::{MayHinhNguoi, ThanhTruot, TuyChonDung};
pub use crate::nhom_dinh::{KhopRigify, NhomTrongSo};
pub use crate::ten_vrm::{Ben, TenVrm};
pub use crate::trs::Trs;
pub use crate::vat_lieu::{Anh, AnhRgba8, CheDoAlpha, LoaiBe, MoTaVatLieu, NhomLuoi};

pub use crate::doi_hoat::{lay_mau, lay_mau_nghi, sang_hoat_anh, tu_hoat_anh};
pub use crate::dong_hoc::{cuc_bo_khung, ma_tran_da, nghi_cuc_bo, the_gioi, the_gioi_chuyen_dong, tu_the_khung};
pub use crate::khop_tn::{goc_gap, goc_gap_theo, goc_quay_toi, truc_ban_le_toi, truc_ban_le_tu_nhien};
pub use crate::lbs::{cong_hinh, lbs, lbs_dinh, lbs_vao, phap_tuyen, BoNhoLbs};
pub use crate::toan::{goc_lech, khung_tu_dau_duoi, ma_tran_thanh_q, q_thanh_truc_goc, q_tu_truc_goc, slerp_ngan};

/// Ngưỡng dùng chung (`nguong::TONG_TRONG_SO`).
pub use crate::nguong;

/// Dữ liệu giả để thử độc lập (ống 4 xương, chuyển động giả, máy người giả).
pub mod gia {
    pub use crate::gia::{chuyen_dong_gia, nhan_vat_gia, MayNguoiGia};
}
