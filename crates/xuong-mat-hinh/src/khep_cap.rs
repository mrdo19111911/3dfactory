//! Giá trị trường khép tại hai đỉnh của một cặp (dùng trong `khep_lan`). Hai kiểu:
//! - không dấu (MAT-2.4): kéo hai đỉnh lại gần tới dây cung `khe` — cặp đã vượt qua nhau (bờ trên nằm dưới bờ
//!   dưới) chỉ bị kéo sát lại, VẪN còn đè;
//! - có dấu (MAT-2.5): chiều "trên" lấy từ dáng mở tham chiếu, nên cặp đè được kéo xuyên trở lại về khe dương.

use crate::khep_lan::CauHinhKhep;
use crate::kieu::Vec3;

const KHONG: (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);

/// Góc ở tâm để dây cung giữa hai bán kính `ra`, `rb` bằng `khe` (định lý cos); None khi bán kính suy biến.
fn goc_dich(ra: f32, rb: f32, khe: f32) -> Option<f32> {
    if ra * rb <= 0.0 {
        return None;
    }
    Some(((ra * ra + rb * rb - khe * khe) / (2.0 * ra * rb)).clamp(-1.0, 1.0).acos())
}

/// Không dấu: giá trị trường (tịnh tiến, hoặc véc-tơ quay quanh `tam_xoay`) để khe còn `khe`.
pub(crate) fn gia_tri_cap(pa: Vec3, pb: Vec3, ch: &CauHinhKhep) -> (Vec3, Vec3) {
    let ty = ch.ty_le_tren.clamp(0.0, 1.0);
    match ch.tam_xoay {
        None => {
            let khe0 = pa.distance(pb);
            if khe0 <= ch.khe || khe0 <= 0.0 {
                return KHONG;
            }
            let thieu = (pb - pa) / khe0 * (khe0 - ch.khe);
            (thieu * ty, -thieu * (1.0 - ty))
        }
        Some(c) => {
            let (ua, ub) = (pa - c, pb - c);
            let Some(truc) = ua.cross(ub).try_normalize() else { return KHONG };
            let Some(dich) = goc_dich(ua.length(), ub.length(), ch.khe) else { return KHONG };
            let thieu = ua.angle_between(ub) - dich;
            if thieu <= 0.0 {
                return KHONG;
            }
            (truc * (thieu * ty), -truc * (thieu * (1.0 - ty)))
        }
    }
}

/// Có dấu: `mo_a`, `mo_b` là vị trí cặp ở dáng MỞ tham chiếu (bờ trên = phía `mo_a`). Cặp còn đúng chiều và
/// khe ≤ `khe`: không dời. Cặp đúng chiều khe lớn hoặc đã đè: dời để sau khép bờ trên lại nằm trên, cách `khe`.
/// Tham chiếu suy biến (hai đỉnh trùng / thẳng hàng với tâm): lùi về kiểu không dấu.
pub(crate) fn gia_tri_cap_dau(pa: Vec3, pb: Vec3, mo_a: Vec3, mo_b: Vec3, ch: &CauHinhKhep) -> (Vec3, Vec3) {
    let ty = ch.ty_le_tren.clamp(0.0, 1.0);
    match ch.tam_xoay {
        None => {
            let Some(len) = (mo_a - mo_b).try_normalize() else { return gia_tri_cap(pa, pb, ch) };
            if (pa - pb).dot(len) >= 0.0 && pa.distance(pb) <= ch.khe {
                return KHONG;
            }
            // Sau dời: pa − pb = len · khe.
            let thieu = (pb - pa) + len * ch.khe;
            (thieu * ty, -thieu * (1.0 - ty))
        }
        Some(c) => {
            let (ua, ub) = (pa - c, pb - c);
            let Some(truc_mo) = (mo_a - c).cross(mo_b - c).try_normalize() else { return gia_tri_cap(pa, pb, ch) };
            let Some(dich) = goc_dich(ua.length(), ub.length(), ch.khe) else { return KHONG };
            // Quay trong mặt phẳng thật của (ua, ub) (để khử cả lệch ngang); dấu theo trục tham chiếu:
            // ngược chiều = đã đè → góc âm, thiếu âm: bờ trên quay ngược lên qua bờ dưới rồi dừng ở `dich`.
            let Some(truc) = ua.cross(ub).try_normalize() else { return KHONG };
            let goc = ua.angle_between(ub);
            let (truc, goc) = if truc.dot(truc_mo) >= 0.0 { (truc, goc) } else { (-truc, -goc) };
            if (0.0..=dich).contains(&goc) {
                return KHONG;
            }
            let thieu = goc - dich;
            (truc * (thieu * ty), -truc * (thieu * (1.0 - ty)))
        }
    }
}

/// Quãng dời lớn nhất của hai bờ (mét; quay: góc × bán kính).
pub(crate) fn quang_doi(pa: Vec3, pb: Vec3, va: Vec3, vb: Vec3, ch: &CauHinhKhep) -> f32 {
    match ch.tam_xoay {
        Some(c) => (va.length() * (pa - c).length()).max(vb.length() * (pb - c).length()),
        None => va.length().max(vb.length()),
    }
}
