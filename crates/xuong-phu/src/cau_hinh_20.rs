//! Ứng viên DA-5.2 đợt 14 "bẹp đùi khi ngồi xổm" (TUỲ CHỌN, mặc định TẮT): `CauHinhPhu20` = `CauHinhPhu18` (kiểu
//! mặc định #14 + #18 + #16) + các cờ cho KHỚP CẦU GỐC (luật chung theo cấu trúc khung, không tên — `cau_hinh_20/goc.rs`):
//! - Tiêu chí cấu trúc: trong một luật khớp cầu (`luat_khop_mac_dinh`), `tren` là GỐC KHUNG (không có cha) — chi nối thẳng
//!   vào gốc. Antonia: hai háng (cha của đùi là xương hông = gốc); vai KHÔNG (cha của cánh tay là đòn, có cha).
//! - `rong_goc = Some(x)`: nửa dải gập h = x·r RIÊNG cho khớp cầu gốc, kẹp h ≤ `tran_dai_goc`·dài(`duoi`) (không trùm
//!   tới khớp kế); khớp cầu khác giữ `rong_cau`. `vong_goc = Some(n)`: số vòng riêng.
//! - `k_tran_goc = Some(k)`: đo LẠI bảng K của khớp cầu gốc với trần riêng `k` (cùng thước #16 nếu `k_doan_chi`).
//! Chẩn đoán + số đo: `xuong-do-da/tests/ngoi_xom_cd.rs`, `ngoi_xom_cong.rs`; `SO_SANH_PHU.md` mục cuối.
//! `CauHinhPhu20::tat(co_so)` → `them_theo_20` = `them_theo_18(co_so)` từng bit.

mod goc;

pub use goc::{ban_kinh_goc, la_goc, tach_goc, BanLe20, KhopCauGoc};

use xuong_kieu::kieu::NhanVat;

use crate::can::{can_bang_voi, CachCan};
use crate::cau_hinh::{noi_theo, them_xoan};
use crate::cau_hinh_18::{do_lai_ban_le_goc, them_theo_18, CauHinhPhu18, MAC_DINH};
use crate::kieu::{GhiPhu, LoiPhu, XuongPhu};

/// `co_so` (#18, kèm cờ #16) + dải / số vòng / trần K riêng của khớp cầu gốc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu20 {
    pub co_so: CauHinhPhu18,
    /// Nửa dải gập (bội r) của khớp cầu gốc; None = như `co_so.co_so.rong_cau`.
    pub rong_goc: Option<f64>,
    /// Số vòng của khớp cầu gốc; None = như `co_so.co_so.so_vong`.
    pub vong_goc: Option<usize>,
    /// Kẹp nửa dải khớp cầu gốc ≤ phần này của dài xương `duoi` (chỉ dùng khi `rong_goc`/`vong_goc` bật).
    pub tran_dai_goc: f64,
    /// Trần |K| riêng (bội r) khi đo lại bảng K khớp cầu gốc; None = giữ bảng của chuỗi (hoặc `co_so.k_tran` nếu có hình).
    pub k_tran_goc: Option<f64>,
    /// Hình dời [α phía căng, β phồng đều, γ phía nếp] riêng của khớp cầu gốc (rồi đo lại bảng K); None = `HINH_DAY`.
    pub hinh_goc: Option<[f64; 3]>,
}

/// Kẹp dải mặc định: nửa dải ≤ ½ dài đùi (như `vung_tron::TRAN_DAI`).
pub const TRAN_DAI_GOC: f64 = 0.5;

impl CauHinhPhu20 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu18) -> Self {
        CauHinhPhu20 { co_so, rong_goc: None, vong_goc: None, tran_dai_goc: TRAN_DAI_GOC, k_tran_goc: None, hinh_goc: None }
    }
    pub fn la_tat(&self) -> bool {
        self.rong_goc.is_none() && self.vong_goc.is_none() && self.k_tran_goc.is_none() && self.hinh_goc.is_none()
    }
}

impl Default for CauHinhPhu20 {
    /// MẶC ĐỊNH = TẮT trên nền mặc định của app (`cau_hinh_18::MAC_DINH`) = `them_mac_dinh` từng bit.
    fn default() -> Self {
        Self::tat(MAC_DINH)
    }
}

/// Ứng viên đợt 14 (đo ở `ngoi_xom_cd.rs` / `ngoi_xom_cong.rs`, xem `SO_SANH_PHU.md` mục cuối): háng 4 vòng, hình dời
/// CHỈ phía nếp [0, 0, 1], trần K háng 0,5. Ô đùi ngồi xổm: bẹp 129/134 → 99/109, lật 105/108 → 60/63, xuyên 227/231 →
/// 196/194 — VẪN TRƯỢT (bẹp > 60); giá: lõm ô đùi −7 → −43 mm. KHÔNG khuyên bật mặc định.
pub const DE_XUAT_20: CauHinhPhu20 = CauHinhPhu20 {
    co_so: MAC_DINH,
    rong_goc: None,
    vong_goc: Some(4),
    tran_dai_goc: TRAN_DAI_GOC,
    k_tran_goc: Some(0.5),
    hinh_goc: Some([0.0, 0.0, 1.0]),
};

/// Cả chuỗi. Tắt → `them_theo_18(co_so)`. Dải/vòng gốc → dựng lại chuỗi #18 với khớp cầu tách gốc/khác; trần K gốc →
/// đo lại bảng K khớp cầu gốc sau cùng.
pub fn them_theo_20(nv: &NhanVat, ch: &CauHinhPhu20) -> Result<NhanVat, LoiPhu> {
    if ch.la_tat() {
        return them_theo_18(nv, &ch.co_so);
    }
    let (c18, c) = (ch.co_so, ch.co_so.co_so);
    let mut xong = if ch.rong_goc.is_none() && ch.vong_goc.is_none() {
        them_theo_18(nv, &c18)?
    } else {
        let kc = KhopCauGoc {
            c,
            rong_goc: ch.rong_goc.unwrap_or(c.rong_cau),
            vong_goc: ch.vong_goc.unwrap_or(c.so_vong),
            tran_dai: ch.tran_dai_goc,
        };
        chuoi_goc(nv, &c18, kc)?
    };
    if ch.k_tran_goc.is_some() || ch.hinh_goc.is_some() {
        let cach = if c18.k_doan_chi { CachCan::DoanChi } else { CachCan::ToanThan };
        xong = do_lai_cau_goc(&xong, ch.k_tran_goc.unwrap_or(c.k_tran), cach, ch.hinh_goc)?;
    }
    Ok(xong)
}

/// Chuỗi #18 (xoắn → bản lề → khớp cầu → nới → #16 → trần bản lề theo góc) với khớp cầu gốc theo `kc`.
fn chuoi_goc(nv: &NhanVat, c18: &CauHinhPhu18, kc: KhopCauGoc) -> Result<NhanVat, LoiPhu> {
    let c = c18.co_so;
    let ds: Vec<Box<dyn XuongPhu>> = vec![Box::new(BanLe20(c)), Box::new(kc)];
    let mut xong = noi_theo(&crate::chuoi::them_chuoi(&them_xoan(nv)?, &ds)?, &c)?;
    if c18.k_doan_chi {
        xong = crate::cau_hinh_16::do_lai_cau_doan(&xong, c.k_tran)?;
    }
    if c18.k_tran_cao != c.k_tran {
        xong = do_lai_ban_le_goc(&xong, c18)?;
    }
    Ok(xong)
}

/// Đo LẠI bảng K của mọi ghi khớp cầu gốc (`tren` là gốc khung) với trần `k_tran` theo `cach`, đặt hình `hinh` trước nếu
/// có (xương, trọng số giữ nguyên).
pub fn do_lai_cau_goc(nv: &NhanVat, k_tran: f64, cach: CachCan, hinh: Option<[f64; 3]>) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let mut ds = Vec::new();
    for g in ghi.iter_mut() {
        if g.loai == "khop_cau" && nv.khung.vi_tri(&g.tren).is_some_and(|i| la_goc(&nv.khung, i)) {
            if hinh.is_some() {
                g.hinh = hinh;
            }
            ds.extend(g.duoi.clone());
        }
    }
    if ds.is_empty() {
        return Ok(nv.clone());
    }
    can_bang_voi(nv, &mut ghi, Some(&ds), k_tran, cach)?;
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
