//! Khớp bảng lái theo hình L3 (MAT-6.1, cặp L/R ép gương: `guong`, `nhieu`) + hình sửa từ phần dư (MAT-6.2: `sua`,
//! lưu theo khung đỉnh; đưa sang dáng khác và giữ khép: `sua_dang` + `cap_khep` + `khep_lech`), hình sửa phối hợp
//! (MAT-6.3: `phoi_kieu` interface, `phoi_do` đo, `phoi_sua` sinh delta, `phoi_ghep` ghép toàn mặt, `phoi_luoi` lưới w trung gian + sinh theo mốc, `phoi_hop`).
//! Nguồn L3 của mặt phim (MAT-7.1: Smile/Frown từ khớp 6.1 + sửa 6.2): `nguon_l3`.
//! Dựng `MatGame` 52 núm từ nguồn nhân vật (lõi dời từ test MAT-7.2): `dung_mat_game`, `mat_ca`, `mat_phoi`;
//! gắn vào nhân vật (lưới nghỉ, 52 hình, xương + da) và lái xương theo núm cho miền Xem: `gan_mat_game`.
//! Dữ liệu giả: `gia` (vùng giả trên đầu giả của `xuong-mat`), `gia_luoi` (chỏm cầu có da, nghiệm biết trước).

mod bai_khop;
pub mod cap_khep;
mod cholesky;
pub mod dung_mat_game;
pub mod gan_mat_game;
pub mod gia;
pub mod gia_luoi;
mod giai_khop;
pub mod guong;
pub mod khep_lech;
pub mod khoa_rang;
pub mod khop_l3;
#[cfg(test)]
mod khop_l3_thu;
pub mod khop_vung;
pub mod kieu;
pub mod mat_ca;
pub mod mat_phoi;
pub mod nen_go;
pub mod nguon_l3;
pub mod nhieu;
pub mod phoi_do;
pub mod phoi_ghep;
pub mod phoi_hop;
pub mod phoi_khep;
pub mod phoi_kieu;
pub mod phoi_luoi;
mod phoi_o;
pub mod phoi_sinh;
pub mod phoi_sua;
pub mod phoi_trang;
pub mod sua;
pub mod sua_dang;

pub use khop_l3::{bang_tu_khop, chon_xuong, dich_cua_nut, khop_hinh, khop_lat, nut_co_l3};
pub use nhieu::{khop_nhieu, khop_nhieu_luong};
pub use khop_vung::khop_l3;
pub use khoa_rang::duoc_doi_khoa_rang;
pub use cap_khep::cap_khep_tu_hinh;
pub use sua::{ap_hinh_sua, sua_tu_khop};
pub use sua_dang::{sua_theo_dang, NhanCau};
pub use phoi_ghep::MatGhep;
pub use nen_go::NenGo;
pub use nguon_l3::{ra_nguon_l3, VungL3, NUT_NGUON_L3};
pub use phoi_hop::{hinh_phoi_hop, sinh_phoi_hop, sinh_phoi_hop_giu, sinh_phoi_hop_khep};
pub use phoi_khep::{cap_tu_dang, khep_dang, KhepVao};
pub use phoi_luoi::{diem_luoi, sinh_luoi, sinh_luoi_voi};
pub use phoi_sinh::sinh_nhieu;
pub use dung_mat_game::{dung_mat_game, dung_tu_vao};
pub use gan_mat_game::{gan_mat_game, lai_xuong_mat};
