//! Toán tử bề mặt dùng chung của miền MẶT (không biết gì về ARKit): trắc địa, khung đỉnh, trượt, phồng,
//! xoay, khép, chuyển dáng L3. Hệ glTF, mét. Dữ liệu giả: `gia` (cầu UV, mảng phẳng), `gia_mi` (vỏ mí).

pub mod be_mat;
pub mod chuyen_dang;
pub mod gia;
pub mod gia_dang;
pub mod gia_mi;
pub mod khep;
pub mod khep_cap;
pub mod khep_do;
pub mod khep_lan;
pub mod khung_dinh;
pub mod kieu;
pub mod mem;
pub mod phep_mem;
pub mod phong;
pub mod trac_dia;
pub mod trac_dia_mo;
pub mod trac_dia_cap;
pub mod trac_dia_quat;
pub mod trac_dia_trang;
pub mod truot;
pub mod truot_mat;
pub mod xoay;
