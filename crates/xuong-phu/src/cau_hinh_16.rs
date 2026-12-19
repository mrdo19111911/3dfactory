//! Ứng viên DA-5.2 đợt 12 "vai" (TUỲ CHỌN, mặc định TẮT): hai cờ độc lập trên `CauHinhPhu`.
//! - `doi_xung` (A): đối xứng hoá trọng số quanh khớp cầu TRƯỚC khi dựng xương phụ (`doi_xung::doi_xung_hoa`) —
//!   nhắm lệch trái/phải (bảng K vai L/R khác nhau do trọng số vai nguồn không đối xứng).
//! - `k_doan_chi` (B): giải lại bảng K của khớp cầu theo THỂ TÍCH ĐOẠN CHI (`can::CachCan::DoanChi`) thay vì toàn thân.
//!   Khớp cầu không bị nới (`vung_tron`) nên đo lại sau cả chuỗi = đo ngay sau khớp cầu.
//! Luật chung theo loại khớp và cấu trúc khung, không theo tên xương/model.
//! `CauHinhPhu16::tat(co_so)` → `them_theo_16` = `them_theo(co_so)` từng bit.

use xuong_kieu::kieu::NhanVat;

use crate::can::{can_bang_voi, CachCan};
use crate::cau_hinh::{them_theo, CauHinhPhu};
use crate::kieu::{GhiPhu, LoiPhu};

/// `co_so` + hai cờ đợt 12.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu16 {
    pub co_so: CauHinhPhu,
    /// (A) Đối xứng hoá trọng số quanh khớp cầu trước khi dựng xương phụ.
    pub doi_xung: bool,
    /// (B) Bảng K khớp cầu theo thể tích đoạn chi.
    pub k_doan_chi: bool,
}

impl CauHinhPhu16 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu) -> Self {
        CauHinhPhu16 { co_so, doi_xung: false, k_doan_chi: false }
    }
    pub fn la_tat(&self) -> bool {
        !self.doi_xung && !self.k_doan_chi
    }
}

impl Default for CauHinhPhu16 {
    /// MẶC ĐỊNH = TẮT (= `CauHinhPhu::default()`).
    fn default() -> Self {
        Self::tat(CauHinhPhu::default())
    }
}

/// Ứng viên đợt 12: #14 + B (K đoạn chi). A BỎ: đo không đổi gì (lệch T/P 2,883 y nguyên, |ΔK khớp cầu| ≤ 1e-5, mọi ô
/// như tắt) — xem `SO_SANH_PHU.md` mục "Vai (đợt 12)". B: P 24 → 26/67, lệch T/P 2,883 → 1,574 mm.
pub const DE_XUAT_16: CauHinhPhu16 = CauHinhPhu16 { co_so: CauHinhPhu::DE_XUAT_14, doi_xung: false, k_doan_chi: true };

/// Cả chuỗi theo `ch`: (A) → xoắn → bản lề → khớp cầu → (nới) → (B). Tắt → `them_theo(ch.co_so)`.
pub fn them_theo_16(nv: &NhanVat, ch: &CauHinhPhu16) -> Result<NhanVat, LoiPhu> {
    if ch.la_tat() {
        return them_theo(nv, &ch.co_so);
    }
    let goc = if ch.doi_xung { crate::doi_xung::doi_xung_hoa(nv)?.0 } else { nv.clone() };
    let xong = them_theo(&goc, &ch.co_so)?;
    if ch.k_doan_chi { do_lai_cau_doan(&xong, ch.co_so.k_tran) } else { Ok(xong) }
}

/// Đo LẠI bảng K mọi ghi khớp cầu theo thể tích đoạn chi (xương phụ, trọng số giữ nguyên; chỉ bảng K đổi).
pub fn do_lai_cau_doan(nv: &NhanVat, k_tran: f64) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let ds: Vec<String> = ghi.iter().filter(|g| g.loai == "khop_cau").filter_map(|g| g.duoi.clone()).collect();
    can_bang_voi(nv, &mut ghi, Some(&ds), k_tran, CachCan::DoanChi)?;
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
