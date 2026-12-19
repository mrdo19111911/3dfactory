//! Cửa vào DUY NHẤT của crate cho miền khác: `use xuong_nguon::kieu::*;`
//!
//! # Hệ trục
//! - Kiểu `Ncm*`, `BoXuongNguon`, `ThamSo` và mọi hàm `*_py` ở hệ PYTHON (mét, z lên, mặt −y, +x = trái).
//! - Mọi kiểu lõi trả ra (`NhanVat`, `ChuyenDong`, `Hinh`, `DuLieuMat`, `MocCoTen`, `KetQuaDung`) ở hệ glTF
//!   (y lên, mặt +z, +x = trái). Đổi trục CHỈ ở `doi_truc`.
//! - Tính f64 (glam `DVec3/DMat4/DQuat`) bên trong, ép f32 ở đầu ra (KIEN_TRUC §5 #6).
//!
//! # Hàm chính (xem từng module)
//! `doc_ncm::nap` · `tham_so::{nap, ghi}` · `doc_bo_xuong::{nap_nhan_vat, nap_chuyen_dong}` ·
//! `MayHinh::{moi, dat_thanh, dat_meta, dat_kieu, dat_tham_so, luoi_nghi_py}` · `khop::khop_tu_luoi` ·
//! `tu_the_ncm::dat_tu_the` · `dung::tu_newcharmorph` · `tu_the_doi::sang_chuyen_dong` ·
//! `doi_truc::{diem, huong, ma_tran, quat, nhan_vat, chuyen_dong}` · `hinh_tu_thanh::hinh` ·
//! `doc_mat::nap` · `moc_than::moc_than`.

use std::collections::BTreeMap;
use xuong_kieu::kieu::{NhanVat, TenVrm, Vec3};

pub use crate::kieu_mat::{DuLieuMat, KhopRigify, MocCoTen, NguonMat, NhomTrongSo};
pub use crate::kieu_ncm::{
    BangMeta, BangThanh, BoXuongNguon, KhoMorph, NcmNhanVat, AM, DON, DUONG, NGUON_CHARMORPH, TAT, TO_HOP,
};
pub use crate::loi::LoiNguon;
pub use crate::may::MayHinh;
pub use crate::thanh::{BangTruc, ToHop};

/// Bộ tham số P của một người (`ThamSo` của `kieu.py`; JSON `newcharmorph.tham_so` v1). Thiếu khoá = mặc định.
/// Dùng `BTreeMap` (thứ tự tên) thay `dict` (thứ tự chèn): giá trị bằng nhau, thứ tự khoá khi ghi JSON có thể khác.
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSo {
    /// Tên thanh → giá trị.
    pub gia_tri: BTreeMap<String, f64>,
    /// Tên meta → giá trị.
    pub meta: BTreeMap<String, f64>,
    /// "" = kiểu thân mặc định.
    pub kieu: String,
    pub ti_le: f64,
    pub tinh_tien: [f64; 3],
    /// Tên xương → trục-góc (rad), hệ THẾ GIỚI Python, quanh khớp đầu xương.
    pub tu_the: BTreeMap<String, [f64; 3]>,
}

impl Default for ThamSo {
    fn default() -> Self {
        ThamSo {
            gia_tri: BTreeMap::new(),
            meta: BTreeMap::new(),
            kieu: String::new(),
            ti_le: 1.0,
            tinh_tien: [0.0; 3],
            tu_the: BTreeMap::new(),
        }
    }
}

/// Phần trọng số da bị cắt lớn nhất trên mọi đỉnh (`da_tu_csr` Python trả `{4: …, 8: …, K: …}`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CatDa {
    pub k4: f64,
    pub k8: f64,
    /// Với đúng K đã chọn (K = 0 → 0).
    pub k: f64,
}

/// Đầu, đuôi, tâm xoay nguồn của mọi xương (`_tu_ncm_khung.dau_duoi`), hệ Python, mét.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DauDuoi {
    pub dau: Vec<glam::DVec3>,
    pub duoi: Vec<glam::DVec3>,
    pub tam: Vec<glam::DVec3>,
}

/// Ma trận nghỉ (xương → thế giới, cột Y = đầu→đuôi) + độ dài, hệ Python (`_tu_ncm_khung.dung_nghi`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhungNghi {
    pub nghi: Vec<glam::DMat4>,
    pub dai: Vec<f64>,
}

/// Báo cáo của `dung::tu_newcharmorph` (= `meta` + `khung.meta` của Python).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BaoCaoDung {
    /// Tên thanh → giá trị đã kẹp vào [nho_nhat, lon_nhat] (`meta["thanh"]`).
    pub thanh_da_kep: BTreeMap<String, f64>,
    pub ha_tay_do: f64,
    pub so_xuong: usize,
    /// Như tham số vào (0 = không cắt).
    pub so_xuong_moi_dinh: u32,
    /// Số xương/đỉnh lớn nhất của da nguồn.
    pub so_xuong_moi_dinh_nguon: usize,
    pub cat_k4: f64,
    pub cat_k8: f64,
    pub cat: f64,
    /// Xương VRM bắt buộc chưa ánh xạ được (theo thứ tự bảng VRM).
    pub vrm_thieu_bat_buoc: Vec<TenVrm>,
    /// "… không nằm dưới …" (như `_sai_cay_vrm`).
    pub vrm_sai_cay: Vec<String>,
}

/// Kết quả dựng nhân vật từ newcharmorph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaDung {
    /// Nhân vật hệ glTF (lưới đã hạ tay nếu có = tư thế nghỉ của khung; da đã cắt K).
    pub nv: NhanVat,
    /// Mỗi xương: Some(tâm xoay nguồn, hệ glTF) nếu đầu xương lệch tâm xoay > SAT (`tam_xoay_nguon` Python).
    pub tam_xoay: Vec<Option<Vec3>>,
    pub bao_cao: BaoCaoDung,
}
