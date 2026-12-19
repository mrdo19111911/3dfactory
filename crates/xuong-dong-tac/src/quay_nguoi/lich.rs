//! Lịch pha của `quay_nguoi` theo tiến độ u ∈ [0, 1] của đoạn quay.
//!
//! u chia thành n bước, mỗi bước = [DỒN `TI_DOI`·d][VUNG d], thêm một pha DỒN cuối: d = 1/(n(1 + κ) + κ), κ = `TI_DOI`.
//! - DỒN i (hai chân chạm): trọng tâm dời từ chân trụ của bước i − 1 (bước 0: tư thế trung tính) sang chân trụ bước i
//!   (pha cuối: về trung tính). Chân không nhúc nhích.
//! - VUNG i: chân bước i nhấc `NHAC`·sin²(πs) và quay từ hướng cũ sang hướng mới (dạng S5); chân kia trụ, trọng tâm
//!   đã nằm trên nó.
//! Hướng mới bước i = hướng hông ở giữa pha VUNG của bước kế (hai bước cuối = góc) ⇒ chân luân phiên lùi/vượt hông đều.

use std::f64::consts::PI;

use super::NHAC;
use crate::kieu::{Ben, TenVrm};
use xuong_dong::gioi_han_bang::tra_gioi_han;

/// Tỉ lệ thời lượng pha dồn trọng tâm (hai chân) / pha vung (một chân).
pub const TI_DOI: f64 = 1.25;
/// Số khung vung tối thiểu của mỗi bước (ít hơn thì nhấc/đặt chân thành xung gia tốc).
pub const KHUNG_VUNG: f64 = 5.0;
/// Thời lượng vung tối thiểu (s) — kéo theo pha dồn ≥ `TI_DOI` × số này (≈ 0,31 s) cho trọng tâm đi hết bề ngang hai
/// chân. Chọn để gia tốc đỉnh (bàn chân vung, hông dồn) ≈ 30 m/s² như bản cũ (0,2 s / 1,25 ⇒ ≈ 45 m/s²).
pub const GIAY_VUNG: f64 = 0.25;
/// Phần biên xoắn đùi (bảng giới hạn) được dùng tối đa cho lệch hướng hông – bàn chân.
const TI_XOAN_DUI: f64 = 0.8;

/// Dạng trơn C² trên [0, 1].
pub fn s5(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 + u * (6.0 * u - 15.0))
}

/// Pha tại một u: `Don { i, s }` = đang dồn trọng tâm vào chân trụ bước i (i = n: về trung tính), `Vung { i, s }` = bước i
/// đang vung; s ∈ [0, 1] tiến độ trong pha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pha {
    Don { i: usize, s: f64 },
    Vung { i: usize, s: f64 },
}

/// Lịch bước: (bên vung, hướng trước, hướng sau) — rad.
#[derive(Clone, Debug)]
pub struct Lich {
    pub buoc: Vec<(Ben, f64, f64)>,
}

/// Độ dài (theo u) một pha vung với n bước.
fn d_vung(n: usize) -> f64 {
    1.0 / (n as f64 * (1.0 + TI_DOI) + TI_DOI)
}

impl Lich {
    /// Lịch n = max(so_buoc, 2) bước luân phiên, chân phía quay bước trước.
    pub fn moi(goc: f64, so_buoc: usize) -> Lich {
        let n = so_buoc.max(2);
        let dau = if goc >= 0.0 { Ben::Trai } else { Ben::Phai };
        let d = d_vung(n);
        let giua = |j: usize| (j as f64 * (1.0 + TI_DOI) + TI_DOI + 0.5) * d;
        let mut cu = [0.0f64; 2];
        let buoc = (0..n)
            .map(|i| {
                let ben = if i % 2 == 0 { dau } else { khac(dau) };
                let j = (ben == Ben::Phai) as usize;
                let moi = if i + 2 >= n { goc } else { goc * s5(giua(i + 1)) };
                let ra = (ben, cu[j], moi);
                cu[j] = moi;
                ra
            })
            .collect();
        Lich { buoc }
    }

    pub fn n(&self) -> usize {
        self.buoc.len()
    }

    /// Pha tại tiến độ u (kẹp [0, 1]).
    pub fn pha(&self, u: f64) -> Pha {
        let n = self.n();
        let x = u.clamp(0.0, 1.0) / d_vung(n);
        let i = ((x / (1.0 + TI_DOI)).floor() as usize).min(n);
        let r = x - i as f64 * (1.0 + TI_DOI);
        if i >= n {
            Pha::Don { i: n, s: (r / TI_DOI).clamp(0.0, 1.0) }
        } else if r < TI_DOI {
            Pha::Don { i, s: r / TI_DOI }
        } else {
            Pha::Vung { i, s: (r - TI_DOI).min(1.0) }
        }
    }

    /// Hướng (rad), độ nhấc (m) của chân `ben` tại tiến độ u, + đang vung không.
    pub fn chan_tai(&self, ben: Ben, u: f64) -> (f64, f64, bool) {
        let d = d_vung(self.n());
        let mut phi = 0.0;
        for (i, &(b, cu, moi)) in self.buoc.iter().enumerate() {
            if b != ben {
                continue;
            }
            let s = (u - (i as f64 * (1.0 + TI_DOI) + TI_DOI) * d) / d;
            if s <= 0.0 {
                return (phi, 0.0, false);
            }
            if s < 1.0 {
                return (cu + (moi - cu) * s5(s), NHAC * (PI * s).sin().powi(2), true);
            }
            phi = moi;
        }
        (phi, 0.0, false)
    }
}

/// Bên kia.
pub fn khac(b: Ben) -> Ben {
    if b == Ben::Trai { Ben::Phai } else { Ben::Trai }
}

/// Lệch hướng lớn nhất (rad) giữa hông (góc·S(u)) và bàn chân — ≈ độ xoắn đùi — với `so_buoc` bước.
fn xoan_dui(goc: f64, so_buoc: usize) -> f64 {
    let lich = Lich::moi(goc, so_buoc);
    (0..=400)
        .map(|i| i as f64 / 400.0)
        .flat_map(|u| [Ben::Trai, Ben::Phai].map(|b| (goc * s5(u) - lich.chan_tai(b, u).0).abs()))
        .fold(0.0, f64::max)
}

/// (số bước thực, số khung quay tối thiểu) từ số bước xin, số khung quay `n_quay` đã đủ cho gia tốc/đầu dẫn và fps:
/// số bước ≥ mức để xoắn đùi ≤ `TI_XOAN_DUI` × biên xoắn đùi trong bảng; bớt số bước xin nếu pha vung
/// < max(`KHUNG_VUNG`, `GIAY_VUNG`·fps) khung (không bớt dưới mức xoắn); còn thiếu thì kéo dài đoạn quay.
pub fn ke_hoach_buoc(goc: f64, xin: usize, n_quay: usize, fps: f64) -> (usize, usize) {
    let bien = tra_gioi_han(TenVrm::LeftUpperLeg).map_or(45.0, |g| (-g.xoan.0).min(g.xoan.1)).to_radians() * TI_XOAN_DUI;
    let can = (2..=64).find(|&b| xoan_dui(goc, b) <= bien).unwrap_or(64);
    let v_min = KHUNG_VUNG.max(GIAY_VUNG * fps);
    let vua = (((n_quay as f64 / v_min - TI_DOI) / (1.0 + TI_DOI)).floor().max(0.0) as usize).max(2);
    let so = xin.max(2).min(vua).max(can);
    let can_khung = (v_min * (so as f64 * (1.0 + TI_DOI) + TI_DOI)).ceil() as usize;
    (so, n_quay.max(can_khung))
}
