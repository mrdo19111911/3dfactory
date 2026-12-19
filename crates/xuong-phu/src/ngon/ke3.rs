//! GỐC NGÓN DÀI — bù thể tích nếp gập khớp gốc (DA đợt 13 vòng 2, `CauHinhNgon3::ke3`, mặc định TẮT = trùng bit).
//! Chỉ đổi BẢNG K + hình đẩy của các ghi "ngon" khớp GỐC (cha là bàn = xương có ≥ 3 chuỗi con, `nhan::chuoi_ngon`);
//! không đổi xương, không đổi da. Chẩn đoán + số: `xuong-do-da/tests/ngon4_cong.rs`, `SO_SANH_PHU.md` (Đợt 13 vòng 2).
//!
//! Luật (chung, hình học bản lề, không tên):
//! 1. Hình đẩy của hai múi gốc gọn (`ban_le_tinh`: d·r·K·(β + α·c⁺ − γ·c⁻), c > 0 phía duỗi/mu, c < 0 phía nếp): đặt
//!    `hinh` = (α, β, γ) cho trước — vd chỉ múi phía NẾP đẩy (0, 0, 1): bù chỗ LBS bóp ở lòng gốc ngón mà không đẩy mu
//!    khớp (thước lồi đo ở mu).
//! 2. Trần |K| theo góc như #18 (`cau_hinh_18::phan_cao`): trần(φ) = k_tran + (k_cao − k_tran)·clamp(he_khe·h/r −
//!    tan(φ/2), 0, 1); he_khe ≤ 0 → trần phẳng `k_cao` mọi hàng.
//! 3. Đo lại bảng K (`can::bang_tho`, như `can_bang`) trên nhân vật hiện tại.

use xuong_kieu::kieu::NhanVat;

use super::nhan::chuoi_ngon;
use crate::ban_le_tinh::{PHI_BANG_DO, SO_PSI};
use crate::can::bang_tho;
use crate::cau_hinh_18::phan_cao;
use crate::kieu::{BangK, GhiPhu, LoiPhu};

/// Cấu hình bù thể tích khớp gốc. `Default` (k_cao = 0, hinh None) → TẮT.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhKe3 {
    /// Hình đẩy (α mỏm, β đều, γ nếp) cho múi gốc; None = giữ hình cũ.
    pub hinh: Option<[f64; 3]>,
    /// Trần |K| thấp (hàng nếp đã chạm hết dải); ≤ 0 = dùng `goc_k` của `CauHinhNgon`.
    pub k_tran: f64,
    /// Trần |K| cao; 0 = TẮT cả luật.
    pub k_cao: f64,
    /// Hệ số h/r so với tan(φ/2) (như #18); ≤ 0 = trần phẳng `k_cao`.
    pub he_khe: f64,
    /// ÉP bảng K = `k_ep`·(1 − cos φ) (không giải theo thể tích); 0 = giải như `can_bang`.
    pub k_ep: f64,
}

impl CauHinhKe3 {
    pub fn tat(&self) -> bool {
        self.k_cao <= 0.0 && self.k_ep == 0.0
    }
}

/// Bảng K một ghi: hàng φ nhận trần (k_tran → k_cao theo `phan_cao`), nghiệm trần cao kẹp ±trần.
fn bang(nv: &NhanVat, g: &GhiPhu, k0: f64, ch: &CauHinhKe3) -> Result<Vec<f64>, LoiPhu> {
    if ch.k_ep != 0.0 {
        return Ok(PHI_BANG_DO.iter().flat_map(|d| {
            let k = ch.k_ep * (1.0 - (*d as f64).to_radians().cos());
            std::iter::repeat_n((k * 1e5).round_ties_even() / 1e5, SO_PSI)
        }).collect());
    }
    let cao = bang_tho(nv, g, ch.k_cao)?;
    let thap = bang_tho(nv, g, k0)?;
    let hinh = g.hinh.unwrap_or(crate::ban_le_tinh::HINH_DAY);
    let chia = (hinh[1] + hinh[0]).max(hinh[1] + hinh[2]).max(1e-9);
    let h_r = if g.ban_kinh > 0.0 { g.rong as f64 / g.ban_kinh as f64 } else { 0.0 };
    let mut ra = Vec::with_capacity(cao.len());
    for (i, d) in PHI_BANG_DO.iter().enumerate() {
        let p = if ch.he_khe > 0.0 { phan_cao(*d as f64, h_r, ch.he_khe) } else { 1.0 };
        let tran = (k0 + (ch.k_cao - k0) * p) / chia;
        for j in 0..SO_PSI {
            let o = i * SO_PSI + j;
            let x = if p <= 0.0 { thap[o] } else if p >= 1.0 { cao[o] } else { cao[o].clamp(-tran, tran) };
            ra.push((x * 1e5).round_ties_even() / 1e5);
        }
    }
    Ok(ra)
}

/// Áp luật lên `nv` (đã có xương ngón). `k_goc` = trần K gốc cũ (dùng khi `ch.k_tran` ≤ 0). Tắt → không đổi gì.
pub fn ap(nv: &mut NhanVat, k_goc: f64, ch: &CauHinhKe3) -> Result<(), LoiPhu> {
    if ch.tat() {
        return Ok(());
    }
    let k0 = if ch.k_tran > 0.0 { ch.k_tran } else { k_goc };
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let kh = &nv.khung;
    let la_goc = |g: &GhiPhu| {
        g.loai == "ngon" && !super::ke::la_ke(g) && kh.vi_tri(&g.tren).is_some_and(|b| !chuoi_ngon(kh, b).is_empty())
    };
    for g in ghi.iter_mut().filter(|g| la_goc(g)) {
        if let Some(h) = ch.hinh {
            g.hinh = Some(h);
        }
        let k = bang(nv, g, k0, ch)?;
        g.bang_k = Some(BangK::moi(PHI_BANG_DO.len(), SO_PSI, k)?);
    }
    GhiPhu::ghi_vao(&ghi, nv);
    Ok(())
}
