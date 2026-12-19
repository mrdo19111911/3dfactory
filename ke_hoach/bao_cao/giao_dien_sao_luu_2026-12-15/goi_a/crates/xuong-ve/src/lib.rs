//! Bộ vẽ tổng quát của xưởng (miền XEM): cửa sổ + ngoài màn hình, vật liệu da/tóc/vải/mắt, đèn, bóng, nền,
//! máy quay, chọn bằng chuột, gizmo, chụp/quay. KHÔNG biết nhân vật là gì — chỉ lưới, vật liệu, đèn, đoạn thẳng.
//! Interface công khai: `kieu` (`use xuong_ve::kieu::*;`). Dữ liệu giả: `gia`.
//! Hệ trục glTF: mét, y lên, vật nhìn về +z.

pub mod kieu;
pub mod vat_lieu;
pub mod gia;

// thuần toán (test không cần GPU)
pub mod may_quay;
pub mod chon;
pub mod tiep_tuyen;
pub mod gizmo;

// cửa sổ, vòng khung, thiết bị (XEM-1.4)
pub mod thiet_bi;
pub mod cua_so;
pub mod vong;
pub mod giao_dien;
pub mod duong;
pub mod ong_dan;
pub mod kho_luoi;
pub mod doan_doi;
pub mod luoi_phu;
pub mod chup;
pub mod canh_ve;
pub mod man_hinh;
pub mod mau_vat;
pub mod chuot;
pub mod phong;
pub mod tat_dinh;
pub mod dong_ho;

// ngoài màn hình, ảnh, vật liệu, ánh sáng
pub mod ngoai_man;
pub mod kho_anh;
pub mod vl_da;
pub mod vl_toc;
pub mod vl_vai;
pub mod vl_mat;
pub mod toc_the;
pub mod toc_soi_luoi;
pub mod nhom_anh_vl;
pub mod den;
pub mod bong;
pub mod luot_sau;
pub mod tiep_xuc;
pub mod nen;
pub mod tong_mau;
pub mod bang_vl;
pub mod ve_vl;

// chụp lớn, quay dãy ảnh, đo
pub mod chup_lon;
pub mod quay;
pub mod quay_ghi;
pub mod quay_cua_so;
pub mod quay_video;
pub mod bo_do;
pub mod do_khung;
pub mod do_on_dinh;

#[cfg(feature = "gpu")]
pub mod gpu_da;

pub use kieu::{chay, ve_ngoai};
