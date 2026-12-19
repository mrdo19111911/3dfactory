//! Ca vàng: nạp file đáp án (golden) do Python sinh (`xuong/vang/<mien>/<ca>.npz`, định dạng
//! `xuong.vang` v1 — xem `xuong/vang_py/README.md`) rồi so với kết quả Rust, in bảng và panic khi trượt.
//!
//! Dùng làm dev-dependency (`xuong-vang.workspace = true` trong `[dev-dependencies]`):
//!
//! ```no_run
//! use xuong_vang::kieu::{BaoCao, Nguong};
//! use xuong_vang::{nap::nap, nguong, so};
//!
//! let Some(v) = nap("loi", "gia_fk").unwrap() else { return }; // thiếu file → bỏ qua
//! let dinh_vang = v.vec3("ra.dinh").unwrap();
//! let dinh_thuc = dinh_vang.clone(); // ← kết quả Rust thật
//! let mut bc = BaoCao::moi("loi/gia_fk");
//! bc.them(so::so_vec3("ra.dinh", &dinh_thuc, &dinh_vang, Nguong::tuyet_doi(nguong::VI_TRI_M)));
//! bc.kiem(); // in bảng; trượt → panic kèm bảng
//! ```
//!
//! - [`kieu`]: `Vang`, `Nguong`, `NguongTuongDoi`, `KetQua`, `BaoCao`, `LoiVang`, hằng [`nguong`].
//!   Ngưỡng tương đối: `so::so_so_tuong_doi(khoa, &thuc, &vang, Nguong::tuong_doi(0.0, 1e-9))`
//!   — ô đạt khi `|thực − vàng| ≤ tuyet_doi + tuong_doi·|vàng|`.
//! - [`nap`]: tìm thư mục gốc, nạp file, kiểm `_dinh_dang`/`_phien_ban`/`_truc`.
//! - [`doc`]: đọc khoá thành `f64`/`f32`/`i64`/chuỗi/`Vec3`/`Mat4`/`Quat`.
//! - [`so`]: so hai mảng → `KetQua`. [`bao_cao`]: bảng kết quả. [`gia`]: golden giả trong bộ nhớ.

pub mod bao_cao;
pub mod doc;
pub mod gia;
pub mod goc;
pub mod kieu;
pub mod nap;
pub mod so;

pub use goc::goc_du_an;
pub use kieu::nguong;
