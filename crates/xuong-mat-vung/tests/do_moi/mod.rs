//! Đo một núm môi trên lưới sau biến dạng, ĐỘC LẬP với hàm tạo hình: dời đỉnh mốc, khe cột 1 mm (`do_cat`), ảnh
//! nhìn thẳng (`moi_anh`: lỗ miệng theo hộp bao, môi đỏ còn thấy). Môi đỏ (để đo Roll) = tam giác THẤY ĐƯỢC ở lưới
//! nghỉ, |u| ≤ 1, cao trên đường miệng trong (0, 1,3 × cao của mốc giữa môi] (môi dưới: đối xứng xuống).
//! `ca` = dựng + trộn.

pub mod ca;
pub mod quet;

use crate::do_cat::DoCat;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::NutArkit;
use xuong_mat_vung::moi_anh::{chup, dien_tich_thay, lo_mieng, thay_duoc, AnhThang};
use xuong_mat_vung::moi_kieu::HinhMoi;

/// Số đo một núm (mm, mm², %) + số phụ (Press: dẹt mm; Funnel: rộng/cao hộp bao; Roll: diện tích nghỉ mm²).
#[derive(Clone, Copy, Debug)]
pub struct SoDo {
    pub chinh: f32,
    pub phu: Option<f32>,
}

pub struct BoDo<'a> {
    pub nen: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    pub h: &'a HinhMoi,
    pub dc: DoCat,
    khung: [f32; 4],
    chon: Vec<u32>,
    thay0: Vec<bool>,
    do_tren: Vec<bool>,
    do_duoi: Vec<bool>,
}

const BUOC: f32 = 1e-4;

impl<'a> BoDo<'a> {
    pub fn moi(nen: &'a [Vec3], tam: &'a [[u32; 3]], h: &'a HinhMoi) -> Self {
        let dc = DoCat::moi(nen, tam, h.khoe, [h.giua_tren, h.giua_duoi]);
        let c = h.tam;
        let khung = [c.x - 0.6 * h.rong, c.y - 0.018, c.x + 0.6 * h.rong, c.y + 0.018];
        let chon: Vec<u32> = (0..tam.len() as u32)
            .filter(|&k| {
                let g = tam[k as usize].iter().map(|&i| nen[i as usize]).sum::<Vec3>() / 3.0;
                (g.x - c.x).abs() < 0.045 && (g.y - c.y).abs() < 0.03 && g.z > c.z - 0.03
            })
            .collect();
        let thay0 = thay_duoc(&chup(nen, tam, &chon, khung, BUOC), tam.len());
        let (s_t, s_d) = (h.s[h.giua_tren as usize], h.s[h.giua_duoi as usize]);
        let la = |k: usize, tren: bool| {
            thay0[k]
                && tam[k].iter().all(|&i| {
                    let (u, s) = (h.u[i as usize], h.s[i as usize]);
                    u.abs() <= 1.0 && if tren { s > 0.0 && s <= 1.3 * s_t } else { s < 0.0 && s >= 1.3 * s_d }
                })
        };
        let do_tren = (0..tam.len()).map(|k| la(k, true)).collect();
        let do_duoi = (0..tam.len()).map(|k| la(k, false)).collect();
        BoDo { nen, tam, h, dc, khung, chon, thay0, do_tren, do_duoi }
    }

    fn anh(&self, p: &[Vec3]) -> AnhThang {
        chup(p, self.tam, &self.chon, self.khung, BUOC)
    }

    /// Đo núm `n` trên lưới `p` (đã biến dạng). MouthClose: `p` phải là dáng jawOpen = 1 + mouthClose = 1.
    pub fn do_nut(&self, n: NutArkit, p: &[Vec3]) -> SoDo {
        use NutArkit::*;
        let h = self.h;
        let [ex, ey, _] = h.truc;
        let d = |i: u32| p[i as usize] - self.nen[i as usize];
        let mm = 1e3;
        let (chinh, phu) = match n {
            MouthUpperUpLeft => (d(h.nua_tren[0]).dot(ey) * mm, None),
            MouthUpperUpRight => (d(h.nua_tren[1]).dot(ey) * mm, None),
            MouthLowerDownLeft => (-d(h.nua_duoi[0]).dot(ey) * mm, None),
            MouthLowerDownRight => (-d(h.nua_duoi[1]).dot(ey) * mm, None),
            MouthShrugUpper => (d(h.giua_tren).dot(ey) * mm, None),
            MouthShrugLower => (d(h.giua_duoi).dot(ey) * mm, None),
            MouthLeft | MouthRight => {
                let dau = if n == MouthLeft { 1.0 } else { -1.0 };
                let vong = [h.khoe[0], h.khoe[1], h.giua_tren, h.giua_duoi, h.nua_tren[0], h.nua_tren[1], h.nua_duoi[0], h.nua_duoi[1]];
                (vong.iter().map(|&i| dau * d(i).dot(ex)).fold(f32::INFINITY, f32::min) * mm, None)
            }
            MouthPucker => ((-d(h.khoe[0]).dot(ex)).min(d(h.khoe[1]).dot(ex)) * mm, None),
            MouthPressLeft | MouthPressRight => {
                let (k, (a, b)) = if n == MouthPressLeft { (0, (0.15, 0.75)) } else { (1, (-0.75, -0.15)) };
                let cao = |q: &[Vec3]| (q[h.nua_tren[k] as usize] - q[h.nua_duoi[k] as usize]).dot(ey);
                (self.dc.khe(p, a, b) * mm, Some((cao(self.nen) - cao(p)) * mm))
            }
            MouthClose => (self.dc.khe(p, -0.7, 0.7) * mm, None),
            MouthFunnel => {
                let giua = (h.tam.x, 0.5 * (p[h.giua_tren as usize].y + p[h.giua_duoi as usize].y));
                match lo_mieng(&self.anh(p), &self.thay0, giua) {
                    Some(l) if l.cao > 0.0 => (l.dien_tich * mm * mm, Some(l.rong_tren_cao)),
                    _ => (0.0, None),
                }
            }
            MouthRollUpper | MouthRollLower => {
                let chon = if n == MouthRollUpper { &self.do_tren } else { &self.do_duoi };
                let (a0, a1) = (dien_tich_thay(&self.anh(self.nen), chon), dien_tich_thay(&self.anh(p), chon));
                (100.0 * (1.0 - a1 / a0), Some(a0 * mm * mm))
            }
            _ => (f32::NAN, None),
        };
        SoDo { chinh, phu }
    }
}
