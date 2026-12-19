//! Suy loại + LỚP từ hình học khi tên mảnh im (VAI-2.2 vòng 2–3). Luật chung, chỉ dựa hình học so với thân
//! (đổi tên mảnh không đổi kết quả). Có thân (số đo `do_hinh`, y theo % chiều cao thân), theo thứ tự:
//! 1. GIÀY: đế thấp hơn lòng bàn chân (`la_giay`), HOẶC mảnh chạm đất và chỉ cao tới bốt (`la_sat_dat`: đáy ≤
//!    `DAT_THAP`, đỉnh ≤ `CAO_GIAY` chiều cao thân) → Cung/Giay. (Đồ kho đặt đế đúng y = 0 nên luật "đế dưới
//!    thân" một mình bắt được 0 giày thật.)
//! 2. NHỎ (chéo < `CHEO_CUNG`): ôm thân → Om/PhuKien (dây, băng), không → Cung/PhuKien (kính, khuyên).
//!    DẢI ôm (cao ≤ `DAI_MAX` chiều cao thân, sát thân ≥ `TI_LE_OM`: băng bắp tay, dây đùi) → Om/PhuKien.
//! 3. Sát thân ≥ `TI_LE_OM` → Om (mảnh trùng/ôm da không bao giờ là Rong). Còn lại (lỏng): RỦ XUỐNG THẤP
//!    (đáy ≤ `RONG_Y` chiều cao thân: váy dài, đầm, áo choàng) hoặc LỚN (chéo ≥ `RONG_CHEO` m) hoặc TREO XA thân
//!    (gần như không sát, trung vị kc ≥ `XA_RONG`) → Rong; NỬA DƯỚI LỎNG (đỉnh ≤ `QUAN_Y`, trung vị |kc| ≥ `XA_DUOI`: váy/quần rộng quanh hông–đùi) → Rong;
//!    ngược lại (áo/quần lỏng vừa, ngang ngực–hông) → Om, TRỪ PHỤ KIỆN TREO (`la_phu_kien_treo`: xa thân ≥ 5 cm,
//!    hầu như không chạm thân, xa vừa phải 5–10 cm) → Cung/PhuKien (giáp, dây kim loại rời thân).
//!    Lớp TRONG nếu mảnh nằm dưới mảnh khác của bộ: ≥ `TI_LE_TRONG` đỉnh mẫu có tia đi RA theo pháp tuyến thân
//!    (trường kc) chạm mảnh khác trong `XA_TRONG`; không thì Ngoai.
//! Không có thân (`than` = None): chỉ chéo + sát thân như bản vòng 2. Lấy mẫu bước đều (≤ `MAU_TOI_DA`) →
//! O(mẫu · ô tia đi qua). Xác định.

use crate::do_hinh::{do_hinh, DoHinh};
use crate::kieu::{LoaiManh, LopDo, Manh, ThanMac, TruongKc, Vec3};
use crate::phan_loai_manh::{ti_le_sat_than, CHEO_CUNG, MAU_TOI_DA, TI_LE_OM};
use crate::tia_ao::TiaAo;

/// Đế giày thấp hơn đáy thân ít nhất / nhiều nhất (m).
pub const DE_MIN: f32 = 0.003;
pub const DE_MAX: f32 = 0.20;
/// Đỉnh cao nhất của giày ≤ đáy thân + tỉ lệ này × chiều cao thân (bốt tới gối).
pub const CAO_GIAY: f32 = 0.35;
/// Mảnh chạm đất (đáy ≤ mức này, % chiều cao thân) và chỉ cao tới `CAO_GIAY` → giày/bốt.
pub const DAT_THAP: f32 = 0.10;
/// Dải ôm: cao ≤ mức này (% chiều cao thân).
pub const DAI_MAX: f32 = 0.06;
/// Mảnh lỏng có đáy ≤ mức này (% chiều cao thân) → Rong (rủ xuống dưới đùi).
pub const RONG_Y: f32 = 0.30;
/// Mảnh lỏng có đường chéo ≥ mức này (m) → Rong.
pub const RONG_CHEO: f32 = 1.0;
/// Mảnh gần như không sát thân (sát < `KHONG_SAT`) mà trung vị kc ≥ `XA_RONG` (m) → treo xa → Rong.
pub const KHONG_SAT: f32 = 0.15;
pub const XA_RONG: f32 = 0.15;
/// Nửa thân dưới lỏng: mảnh lỏng có đỉnh ≤ mức này (% chiều cao thân, tới eo–hông) và trung vị |kc| ≥ `XA_DUOI`
/// (m: lỏng hẳn, không phải vải căng sát) → Rong (váy/quần rộng; áo lỏng cao hơn mức này vẫn Om).
pub const QUAN_Y: f32 = 0.70;
pub const XA_DUOI: f32 = 0.08;
/// Phụ kiện treo: trung vị |kc| trong [`PK_XA`, `PK_XA_MAX`] (m), tỉ lệ sát thân < `PK_SAT`, phân vị 10 của |kc|
/// ≥ `PK_P10` (m). Đồ ôm/áo lỏng thật vẫn chạm thân ở một phần mảnh (cổ, vai, eo: sát ≥ 0,22, p10 ≤ 1,4 cm trên
/// kho thật) còn phụ kiện cứng thì không (sát ≤ 0,17, p10 ≥ 1,7 cm). Trên `PK_XA_MAX` (10 cm) mảnh không dính thân
/// là đồ ôm bị đặt sai chỗ (kiểm đầu vào bắt) hoặc váy rộng, không phải phụ kiện: biên 10 cm là CHỌN TỪ DỮ LIỆU
/// kho (phụ kiện thật 6,4–6,7 cm; mảnh đặt lệch 13,2 cm), phép dời cứng không phân được hai loại này vì
/// vỏ cách thân đều 6 cm cũng "dời cứng được" về sát thân.
pub const PK_XA: f32 = 0.05;
pub const PK_XA_MAX: f32 = 0.10;
pub const PK_SAT: f32 = 0.20;
pub const PK_P10: f32 = 0.015;
/// Tỉ lệ đỉnh mẫu bị mảnh khác phủ ngoài → lớp Trong.
pub const TI_LE_TRONG: f32 = 0.8;
/// Tầm tia tìm lớp phủ ngoài (m).
pub const XA_TRONG: f32 = 0.15;

/// Hộp bao (nhỏ, lớn); rỗng → None.
pub fn hop(dinh: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let p0 = *dinh.first()?;
    Some(dinh.iter().fold((p0, p0), |(a, b), &p| (a.min(p), b.max(p))))
}

/// Mảnh có dáng giày so với thân (đáy y của thân = lòng bàn chân).
pub fn la_giay(m: &Manh, than: &ThanMac) -> bool {
    let (Some((lo, hi)), Some((tlo, thi))) = (hop(&m.dinh), hop(than.dinh)) else { return false };
    let de = tlo.y - lo.y;
    (DE_MIN..=DE_MAX).contains(&de) && hi.y <= tlo.y + CAO_GIAY * (thi.y - tlo.y)
}

/// Tỉ lệ đỉnh mẫu của mảnh `i` có mảnh KHÁC của bộ phủ bên ngoài (tia theo pháp tuyến trường kc).
pub fn ti_le_bi_phu(bo: &[Manh], i: usize, than_kc: &dyn TruongKc) -> f32 {
    let khac: Vec<TiaAo> =
        bo.iter().enumerate().filter(|(j, m)| *j != i && !m.tam.is_empty()).map(|(_, m)| TiaAo::dung(&m.dinh, &m.tam)).collect();
    let m = &bo[i];
    if khac.is_empty() || m.dinh.is_empty() {
        return 0.0;
    }
    let buoc = m.dinh.len().div_ceil(MAU_TOI_DA).max(1);
    let (mut phu, mut tong) = (0u32, 0u32);
    for &p in m.dinh.iter().step_by(buoc) {
        let n = than_kc.kc(p).1;
        tong += 1;
        if n.is_finite() && n != Vec3::ZERO {
            phu += khac.iter().any(|t| t.chan(p, n.normalize(), 0.001, XA_TRONG)) as u32;
        }
    }
    phu as f32 / tong as f32
}

/// Loại của mảnh đã đo so với thân (bước 3).
fn loai_theo_do(d: &DoHinh) -> LoaiManh {
    let lo_leng = d.ti_le_sat < TI_LE_OM;
    let xa = d.ti_le_sat < KHONG_SAT && d.kc_trung_vi >= XA_RONG;
    let duoi_long = d.y_cao <= QUAN_Y && d.kc_tuyet_doi >= XA_DUOI;
    if lo_leng && (d.y_thap <= RONG_Y || d.cheo >= RONG_CHEO || xa || duoi_long) { LoaiManh::Rong } else { LoaiManh::Om }
}

/// Mảnh lỏng nhưng thực chất là phụ kiện treo xa thân (xem `PK_*`).
fn la_phu_kien_treo(d: &DoHinh) -> bool {
    (PK_XA..=PK_XA_MAX).contains(&d.kc_tuyet_doi) && d.ti_le_sat < PK_SAT && d.kc_p10 >= PK_P10
}

/// (loại, lớp) theo hình học cho mảnh `i` của bộ; `than` = None → bỏ luật giày/dải/vị trí. None khi mảnh rỗng.
pub fn suy_hinh(bo: &[Manh], i: usize, than: Option<&ThanMac>, than_kc: &dyn TruongKc) -> Option<(LoaiManh, LopDo)> {
    let m = &bo[i];
    let (lo, hi) = hop(&m.dinh)?;
    let d = than.and_then(|t| do_hinh(m, t, than_kc));
    if let (Some(t), Some(d)) = (than, &d) {
        if la_giay(m, t) || (d.y_thap <= DAT_THAP && d.y_cao <= CAO_GIAY) {
            return Some((LoaiManh::Cung, LopDo::Giay));
        }
        if d.y_cao - d.y_thap <= DAI_MAX && d.ti_le_sat >= TI_LE_OM {
            return Some((LoaiManh::Om, LopDo::PhuKien));
        }
    }
    let om = ti_le_sat_than(m, than_kc).0 >= TI_LE_OM;
    if (hi - lo).length() < CHEO_CUNG {
        return Some(if om { (LoaiManh::Om, LopDo::PhuKien) } else { (LoaiManh::Cung, LopDo::PhuKien) });
    }
    let loai = match &d {
        Some(d) => loai_theo_do(d),
        None if om => LoaiManh::Om,
        None => LoaiManh::Rong,
    };
    if loai == LoaiManh::Om && d.as_ref().is_some_and(la_phu_kien_treo) {
        return Some((LoaiManh::Cung, LopDo::PhuKien));
    }
    let lop = if ti_le_bi_phu(bo, i, than_kc) >= TI_LE_TRONG { LopDo::Trong } else { LopDo::Ngoai };
    Some((loai, lop))
}

#[cfg(test)]
mod thu {
    use super::*;

    fn do_(y0: f32, y1: f32, sat: f32, kc: f32) -> DoHinh {
        DoHinh { cheo: 0.8, y_thap: y0, y_cao: y1, ti_le_sat: sat, kc_trung_vi: kc, kc_tuyet_doi: kc.abs(), ..Default::default() }
    }

    #[test]
    fn phu_kien_treo_chi_o_khoang_5_den_10cm_va_khong_dinh_than() {
        let mut d = DoHinh { kc_tuyet_doi: 0.067, ti_le_sat: 0.10, kc_p10: 0.03, ..Default::default() };
        assert!(la_phu_kien_treo(&d));
        d.kc_tuyet_doi = 0.13;
        assert!(!la_phu_kien_treo(&d), "xa > 10 cm: mảnh đặt sai chỗ, không phải phụ kiện");
        d.kc_tuyet_doi = 0.067;
        d.ti_le_sat = 0.30;
        assert!(!la_phu_kien_treo(&d), "còn chạm thân → áo lỏng");
        d.ti_le_sat = 0.10;
        d.kc_p10 = 0.010;
        assert!(!la_phu_kien_treo(&d), "có phần sát thân → áo lỏng");
    }

    #[test]
    fn nua_duoi_long_la_rong_ao_long_va_vai_sat_van_om() {
        assert_eq!(loai_theo_do(&do_(0.33, 0.66, 0.10, 0.12)), LoaiManh::Rong, "quần/váy rộng quanh hông–đùi");
        assert_eq!(loai_theo_do(&do_(0.60, 0.95, 0.10, 0.12)), LoaiManh::Om, "áo lỏng cao tới ngực");
        assert_eq!(loai_theo_do(&do_(0.33, 0.66, 0.10, 0.05)), LoaiManh::Om, "lỏng vừa (5 cm)");
        assert_eq!(loai_theo_do(&do_(0.33, 0.66, 0.90, 0.12)), LoaiManh::Om, "sát thân không bao giờ Rong");
    }
}
