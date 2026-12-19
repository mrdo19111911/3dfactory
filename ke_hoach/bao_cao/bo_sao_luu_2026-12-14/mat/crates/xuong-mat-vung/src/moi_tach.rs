//! Bước chiếu tách môi SAU khi trộn (MAT-5.6): hình sửa cộng tuyến tính làm hai môi (vốn đã xuyên nhau sẵn ở lưới
//! nghỉ) trượt lên nhau ở hệ số trung gian và ở tổ hợp (Press + jawOpen + Close), sinh cặp cắt mới. Bước này đẩy
//! từng đỉnh môi đang nằm SAU mặt môi kia ra tới khe `khe` (mỗi môi đi một nửa, lặp Jacobi vài vòng nên tất định
//! và không phụ thuộc thứ tự đỉnh), chỉ trên tập đỉnh/tam giác ứng viên dựng một lần ở lưới nghỉ.
//!
//! Chỉ bật khi núm ÉP môi đang kích (PressLeft/Right, jawOpen × mouthClose): cường độ `g` = em(kích / `MOC_BAT`),
//! kết quả = trộn + g · (chiếu − trộn), nên liên tục theo trọng số; mọi núm khác (và lưới nghỉ) không đổi.
//! Tắt: không gọi `ap` (hoặc dùng `xuong_mat::tron` thuần).

use crate::kieu::{NutArkit, TrongNut, Vec3};
use crate::moi_kieu::{em, HinhMoi};

/// Kích của núm ép mà từ đó bước chiếu bật đủ.
pub const MOC_BAT: f32 = 0.1;
/// Khe đích và độ xuyên lớn nhất còn chiếu (phần rộng miệng); số vòng Jacobi.
const KHE: f32 = 2.0e-4;
const SAU_MAX: f32 = 0.06;
const SO_VONG: usize = 4;

/// Dữ liệu chiếu: mép khép (`HinhMoi::mep`: đỉnh ↔ điểm trên tam giác môi kia, toạ độ trọng tâm lấy ở lưới nghỉ).
#[derive(Clone, Debug, Default)]
pub struct TachMoi {
    pub dinh: Vec<u32>,
    pub doi: Vec<[u32; 3]>,
    pub bary: Vec<[f32; 3]>,
    /// Khe đích và độ xuyên lớn nhất còn chiếu (m).
    pub khe: f32,
    pub sau_max: f32,
}

impl TachMoi {
    /// Dựng từ mép khép của `h`.
    pub fn dung(h: &HinhMoi) -> TachMoi {
        let m = &h.mep;
        TachMoi { dinh: m.dinh.clone(), doi: m.doi.clone(), bary: m.bary.clone(), khe: KHE * h.rong, sau_max: SAU_MAX * h.rong }
    }

    /// Cường độ bật ∈ [0, 1] theo núm ép.
    pub fn cuong_do(w: &TrongNut) -> f32 {
        use NutArkit::*;
        let k = |n: NutArkit| w[n.chi_so()].clamp(0.0, 1.0);
        let ep = k(MouthPressLeft).max(k(MouthPressRight)).max(k(JawOpen) * k(MouthClose));
        em(ep / MOC_BAT)
    }

    /// Chiếu tách trên `out` (lưới sau trộn) theo trọng số `w`. Không bật → không đổi gì.
    pub fn ap(&self, w: &TrongNut, out: &mut [Vec3]) {
        let g = Self::cuong_do(w);
        if g <= 0.0 || self.dinh.is_empty() || self.dinh.iter().chain(self.doi.iter().flatten()).any(|&i| i as usize >= out.len()) {
            return;
        }
        let goc: Vec<Vec3> = self.dinh.iter().map(|&i| out[i as usize]).collect();
        let mut day = vec![Vec3::ZERO; self.dinh.len()];
        for _ in 0..SO_VONG {
            for (k, &i) in self.dinh.iter().enumerate() {
                day[k] = self.day_mot(k, out[i as usize], out) * 0.5;
            }
            if day.iter().all(|d| *d == Vec3::ZERO) {
                break;
            }
            self.dinh.iter().zip(&day).for_each(|(&i, d)| out[i as usize] += *d);
        }
        for (k, &i) in self.dinh.iter().enumerate() {
            out[i as usize] = goc[k] + (out[i as usize] - goc[k]) * g;
        }
    }

    /// Dời cần để đỉnh thứ `k` (ở `p`) ra ngoài mặt môi kia (điểm tương ứng, pháp tuyến tam giác hiện tại) cách
    /// `khe`; 0 nếu đã ngoài hoặc xuyên quá `sau_max`.
    fn day_mot(&self, k: usize, p: Vec3, q: &[Vec3]) -> Vec3 {
        let [a, b, c] = self.doi[k].map(|i| q[i as usize]);
        let x = a * self.bary[k][0] + b * self.bary[k][1] + c * self.bary[k][2];
        let nm = (b - a).cross(c - a).normalize_or_zero();
        let d = (p - x).dot(nm);
        if d < self.khe && d > -self.sau_max { nm * (self.khe - d) } else { Vec3::ZERO }
    }
}
