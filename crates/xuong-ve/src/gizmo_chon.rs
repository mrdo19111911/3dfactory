//! Gizmo xoay (XEM-6.2) — chọn vòng bằng px chuột (chỉ nửa vòng quay về máy, hoà → gần mắt hơn).

use std::f32::consts::TAU;

use super::{ban_kinh_the_gioi, chieu, Gizmo, Truc, SO_DOAN_VONG};
use crate::chon::HOA_PX;
use crate::kieu::{MayQuay, Vec2};

impl Gizmo {
    /// Điểm gần con trỏ nhất trên NỬA TRƯỚC của vòng `truc` (đo trên màn hình, vòng chia `SO_DOAN_VONG` đoạn):
    /// (khoảng cách px, khoảng cách tới mắt m, góc trên vòng). None nếu vòng không chiếu được.
    pub(crate) fn do_vong(&self, truc: Truc, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<(f32, f32, f32)> {
        let r = ban_kinh_the_gioi(may, self.tam, self.ban_kinh_px, vung[3])?;
        let (vp, gan, mat) = (may.nhin_chieu(), may.gan_xa().0, may.mat());
        let ve_mat = (mat - self.tam).normalize_or_zero();
        let buoc = TAU / SO_DOAN_VONG as f32;
        let mut tot = None::<(f32, f32, f32)>;
        let p = self.diem_vong(truc, 0.0, r);
        let mut truoc = (p, chieu(vp, gan, p, vung));
        for k in 1..=SO_DOAN_VONG {
            let p1 = self.diem_vong(truc, k as f32 * buoc, r);
            let sau = (p1, chieu(vp, gan, p1, vung));
            if let ((p0, Some(a)), (_, Some(b))) = (truoc, sau) {
                if self.phia_truoc((p0 + p1) * 0.5, ve_mat, r) {
                    let ab = b - a;
                    let s = if ab.length_squared() > 0.0 { ((px - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                    let kc = (a + ab * s - px).length();
                    if kc.is_finite() && tot.is_none_or(|t| kc < t.0) {
                        tot = Some((kc, (p0.lerp(p1, s) - mat).length(), (k as f32 - 1.0 + s) * buoc));
                    }
                }
            }
            truoc = sau;
        }
        tot
    }

    /// Vòng gần con trỏ nhất trên màn hình: (trục, khoảng cách px, góc trên vòng của điểm gần nhất).
    /// Chỉ xét nửa vòng quay về máy; hoà (chênh ≤ `HOA_PX`) → điểm gần mắt hơn thắng.
    pub(crate) fn do_chon(&self, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<(Truc, f32, f32)> {
        let tot = Truc::CA.map(|t| self.do_vong(t, px, may, vung)); // (kc px, độ sâu, góc) từng vòng
        let kc_min = tot.iter().flatten().map(|t| t.0).fold(f32::INFINITY, f32::min);
        if !(kc_min <= self.nguong_px) {
            return None;
        }
        let han = (kc_min + HOA_PX).min(self.nguong_px);
        let mut chon: Option<(Truc, f32, f32, f32)> = None;
        for truc in Truc::CA {
            if let Some((kc, do_sau, goc)) = tot[truc as usize] {
                if kc <= han && chon.is_none_or(|c| do_sau < c.2) {
                    chon = Some((truc, kc, do_sau, goc));
                }
            }
        }
        chon.map(|c| (c.0, c.1, c.3))
    }

    /// Vòng dưới con trỏ (trong ngưỡng `nguong_px`), None nếu không trúng vòng nào.
    pub fn chon_vong(&self, px: Vec2, may: &MayQuay, vung: [u32; 4]) -> Option<Truc> {
        self.do_chon(px, may, vung).map(|c| c.0)
    }
}
