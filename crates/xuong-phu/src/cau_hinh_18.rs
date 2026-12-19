//! DA-5.2 đợt 13 "khuỷu 140°": trần K bản lề THEO GÓC GẬP và hình học khớp. Từ đợt 13 (đổi cổng da) BẬT trong mặc định
//! của app/cổng qua `MAC_DINH` (= `DE_XUAT_18` + cờ #16); `CauHinhPhu18::default()` vẫn là TẮT.
//!
//! Chẩn đoán (đo ở `xuong-do-da/tests/khuyu18_cd.rs`, Antonia, #14):
//! - Ô khuỷu 140° (góc tuyệt đối) chỉ gập φ = 106° so với nghỉ (khuỷu nghỉ đã cong); ngồi xổm gập gối φ = 136°.
//!   Cùng trần K nhưng HAI KHỚP ĐỌC HAI VÙNG BẢNG KHÁC NHAU.
//! - K thô (không kẹp) khuỷu: φ90 tới +0,156, φ120 +0,221; gối: φ120 +0,105, φ150 +0,136. Trần 0,10 kẹp cả hai.
//! - Xuyên thêm ở cẳng chân ngồi xổm (27 → 31 khi trần 0,30): MỌI cặp là da phía ĐÙI, phía NẾP (khoeo), ngay trên khớp
//!   (t̄ −9 mm) — da nếp tự gấp vào nhau; không phải bắp chân–đùi. Lồi max ở xương bánh chè (phía duỗi). Khuỷu 140°: 0 cặp.
//!
//! Luật (chung, chỉ theo hình học khớp bản lề, không tên): hai trụ bán kính r gập góc φ thì mặt phía nếp của chúng
//! chạm nhau trên đoạn dài s(φ) = r·tan(φ/2) tính từ tâm khớp (mỗi bên). Khi s còn nằm trong nửa dải gập h (`GhiPhu::rong`,
//! đã gồm nới) thì phồng thêm trả lại thể tích bị bóp; khi s vượt h thì cả dải phía nếp đã chạm, phồng đều chỉ đẩy da nếp
//! xuyên vào nhau. Nên trần của hàng φ trong bảng K:
//!   trần(φ) = k_tran + (k_tran_cao − k_tran) · clamp(he_khe·h/r − tan(φ/2), 0, 1)
//! (mờ dần trong một bán kính). Ô chưa chạm trần giữ nguyên nghiệm (gần 0 nhất), nên chỉ các ô đang bị kẹp đổi.
//! Antonia (h/r = 3 ở cả khuỷu và gối): hàng φ ≤ 120° (tan 1,73) nhận trần cao, φ ≥ 150° (tan 3,73) giữ k_tran.
//!
//! Ghép với #16 (`k_doan_chi`, bảng K KHỚP CẦU theo đoạn chi): hai bước đo lại sau `them_theo` chạm hai tập ghi rời nhau
//! (bản lề / khớp cầu; xương phụ, trọng số giữ nguyên) nên thứ tự không quan trọng; bật cả hai = `them_theo_16(#16)` rồi
//! đo lại bản lề. Tắt (`k_tran_cao == co_so.k_tran`, `k_doan_chi = false`) → `them_theo(co_so)` từng bit.

use xuong_kieu::kieu::NhanVat;

use crate::ban_le_tinh::{HINH_DAY, PHI_BANG_DO, SO_PSI};
use crate::can::bang_tho;
use crate::cau_hinh::{them_theo, CauHinhPhu};
use crate::kieu::{BangK, GhiPhu, LoiPhu};

/// `co_so` + trần K bản lề theo góc (+ cờ #16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu18 {
    pub co_so: CauHinhPhu,
    /// Trần |K| bản lề ở hàng φ mà nếp chưa chạm hết dải; = `co_so.k_tran` → luật tắt.
    pub k_tran_cao: f64,
    /// Hệ số nhân h/r khi so với tan(φ/2) (1 = dải gập đúng như ghi; ∞ = trần cao mọi hàng như #15).
    pub he_khe: f64,
    /// Cờ #16: bảng K khớp cầu theo thể tích đoạn chi (`cau_hinh_16::do_lai_cau_doan`).
    pub k_doan_chi: bool,
}

impl CauHinhPhu18 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu) -> Self {
        CauHinhPhu18 { co_so, k_tran_cao: co_so.k_tran, he_khe: 1.0, k_doan_chi: false }
    }
    pub fn la_tat(&self) -> bool {
        self.k_tran_cao == self.co_so.k_tran && !self.k_doan_chi
    }
}

impl Default for CauHinhPhu18 {
    /// `default()` = TẮT (= `them_theo(CauHinhPhu::default())` = #14; giữ nghĩa cho test bật/tắt). Mặc định của app/cổng
    /// là `MAC_DINH` (đợt 13).
    fn default() -> Self {
        Self::tat(CauHinhPhu::default())
    }
}

/// Ứng viên đợt 13: #14 + trần bản lề 0,30 ở hàng φ nếp chưa chạm hết dải (he_khe 1). #16 tắt (bật bằng `k_doan_chi`).
pub const DE_XUAT_18: CauHinhPhu18 =
    CauHinhPhu18 { co_so: CauHinhPhu::DE_XUAT_14, k_tran_cao: 0.30, he_khe: 1.0, k_doan_chi: false };

/// MẶC ĐỊNH CỦA APP VÀ CỔNG (đợt 13, đổi cổng da; điều phối quyết, hai ứng viên đã qua kiểm độc lập: P 24 → 30/67,
/// 0 ô đạt bị trượt, đúng cả trên 2 dáng cực trị) = #14 + #18 (trần bản lề 0,30 theo góc, he_khe 1) + #16 (K khớp cầu
/// theo đoạn chi). `cau_hinh::them_mac_dinh(nv)` = `them_theo_18(nv, &MAC_DINH)`. Đường #14 cũ vẫn gọi bằng tên:
/// `cau_hinh::them_theo(nv, &CauHinhPhu::DE_XUAT_14)`.
pub const MAC_DINH: CauHinhPhu18 = CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 };

/// Phần trần cao [0, 1] của hàng φ (độ) với tỉ lệ dải/bán kính `h_r`: clamp(he_khe·h_r − tan(φ/2), 0, 1).
pub fn phan_cao(phi_do: f64, h_r: f64, he_khe: f64) -> f64 {
    let s = (phi_do.to_radians() / 2.0).tan();
    if !s.is_finite() || phi_do >= 180.0 {
        return 0.0;
    }
    (he_khe * h_r - s).clamp(0.0, 1.0)
}

/// Cả chuỗi: `them_theo(co_so)` → (#16 đo lại khớp cầu) → đo lại bản lề theo trần góc. Tắt → `them_theo(co_so)`.
pub fn them_theo_18(nv: &NhanVat, ch: &CauHinhPhu18) -> Result<NhanVat, LoiPhu> {
    let mut xong = them_theo(nv, &ch.co_so)?;
    if ch.la_tat() {
        return Ok(xong);
    }
    if ch.k_doan_chi {
        xong = crate::cau_hinh_16::do_lai_cau_doan(&xong, ch.co_so.k_tran)?;
    }
    if ch.k_tran_cao != ch.co_so.k_tran {
        xong = do_lai_ban_le_goc(&xong, ch)?;
    }
    Ok(xong)
}

/// Đo LẠI bảng K mọi ghi bản lề với trần theo hàng φ (xương phụ, trọng số giữ nguyên).
pub fn do_lai_ban_le_goc(nv: &NhanVat, ch: &CauHinhPhu18) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    for g in ghi.iter_mut().filter(|g| g.loai == "ban_le" && g.duoi.is_some()) {
        g.hinh.get_or_insert(HINH_DAY);
        let k = bang_goc(nv, g, ch)?;
        g.bang_k = Some(BangK::moi(PHI_BANG_DO.len(), SO_PSI, k)?);
    }
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}

/// Bảng K (đã làm tròn 5 số lẻ như `can_bang`) của một ghi bản lề với trần theo hàng: hàng phần cao 0 = nghiệm trần
/// `k_tran` (đúng `can_bang`), hàng phần cao 1 = nghiệm trần `k_tran_cao`, giữa = nghiệm trần cao kẹp ±trần(φ).
fn bang_goc(nv: &NhanVat, g: &GhiPhu, ch: &CauHinhPhu18) -> Result<Vec<f64>, LoiPhu> {
    let (k0, k1) = (ch.co_so.k_tran, ch.k_tran_cao);
    let thap = bang_tho(nv, g, k0)?;
    let cao = bang_tho(nv, g, k1)?;
    let hinh = g.hinh.unwrap_or(HINH_DAY);
    let chia = (hinh[1] + hinh[0]).max(hinh[1] + hinh[2]).max(1e-9);
    let h_r = if g.ban_kinh > 0.0 { g.rong as f64 / g.ban_kinh as f64 } else { 0.0 };
    let mut ra = Vec::with_capacity(thap.len());
    for (i, d) in PHI_BANG_DO.iter().enumerate() {
        let p = phan_cao(*d as f64, h_r, ch.he_khe);
        let tran = (k0 + (k1 - k0) * p) / chia;
        for j in 0..SO_PSI {
            let o = i * SO_PSI + j;
            let x = if p <= 0.0 {
                thap[o]
            } else if p >= 1.0 {
                cao[o]
            } else {
                cao[o].clamp(-tran, tran)
            };
            ra.push((x * 1e5).round_ties_even() / 1e5);
        }
    }
    Ok(ra)
}
