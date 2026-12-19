//! Lái vùng lưỡi: ghi thiết kế vào bảng lái (bố cục ở `luoi_kieu`) và đọc lại thành tư thế xương theo
//! (tongueOut, jawOpen). Lưỡi KHÔNG tuyến tính theo một núm: cổng theo độ há hàm (khép → chỉ ra g0 × quãng),
//! dẹt + nâng trước rồi mới thè tới (`MONG_TRUOC`), sau `jo_du` cộng độ dốc theo hàm (bù lưỡi cưỡi hàm há thêm).

use crate::kieu::{BangLai, NutArkit, TrongNut, Trs, Vec3};
use crate::luoi_kieu::{DichLuoi, SO_DOT, XUONG_CONG};

/// Pha dẹt + nâng xong ở tongueOut × cổng = 1/MONG_TRUOC; sau đó lưỡi mới dời tới.
pub const MONG_TRUOC: f32 = 4.0;

/// Ghi thiết kế thành bảng lái.
pub fn ma_hoa(d: &DichLuoi) -> BangLai {
    let mut bang = BangLai::default();
    let doc = (1.0 - d.jo_du).max(1e-3);
    for k in 1..SO_DOT {
        let b = k as u16 + 1;
        bang.dong.push((NutArkit::TongueOut, b, Trs { t: d.du.t[k], s: d.du.s[k], ..Trs::DON_VI }));
        let t = (d.mot.t[k] - d.du.t[k]) / doc;
        let s = Vec3::ONE + (d.mot.s[k] - d.du.s[k]) / doc;
        bang.dong.push((NutArkit::JawOpen, b, Trs { t, s, ..Trs::DON_VI }));
    }
    bang.dong.push((NutArkit::JawOpen, XUONG_CONG, Trs { t: Vec3::new(d.jo_bat_dau, d.jo_du, d.g0), ..Trs::DON_VI }));
    bang
}

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cổng thè (0..1) theo jawOpen: g0 khi khép, lên 1 ở `jo_du` (smoothstep từ `jo_bat_dau`).
pub fn cong(jo: f32, jo_bat_dau: f32, jo_du: f32, g0: f32) -> f32 {
    let m = em((jo - jo_bat_dau) / (jo_du - jo_bat_dau).max(1e-6));
    g0 + (1.0 - g0) * m
}

/// Tư thế các xương vùng lưỡi; `tu_the.len()` = số xương. Xương không có dòng giữ nguyên.
pub fn lai_luoi(bang: &BangLai, w: &TrongNut, tu_the: &mut [Trs]) {
    let (to, jo) = (w[NutArkit::TongueOut.chi_so()].clamp(0.0, 1.0), w[NutArkit::JawOpen.chi_so()].clamp(0.0, 1.0));
    let Some(c) = bang.dong.iter().find(|d| d.0 == NutArkit::JawOpen && d.1 == XUONG_CONG).map(|d| d.2.t) else {
        return;
    };
    let m = cong(jo, c.x, c.y, 0.0);
    // Hai pha khi há: (1) dẹt + nâng (y) tới đủ ở to·m = 1/MONG_TRUOC, (2) sau đó mới dời tới (x, z).
    // Khi khép chỉ còn phần g0, co đều (giữ đúng khoảng trống đã đo).
    let a = to * m;
    let pha2 = ((a * MONG_TRUOC - 1.0) / (MONG_TRUOC - 1.0)).max(0.0);
    let g = to * c.z * (1.0 - m) + (c.z * to + (1.0 - c.z) * pha2) * m;
    let mong = g.max((MONG_TRUOC * a).min(1.0));
    let e = (jo - c.y).max(0.0);
    for b in 1..=SO_DOT as u16 {
        let Some(tt) = tu_the.get_mut(b as usize) else { continue };
        let du = bang.dong.iter().find(|d| d.0 == NutArkit::TongueOut && d.1 == b).map(|d| d.2);
        let doc = bang.dong.iter().find(|d| d.0 == NutArkit::JawOpen && d.1 == b).map(|d| d.2);
        let (Some(du), Some(doc)) = (du, doc) else { continue };
        let s = Vec3::ONE + (du.s - Vec3::ONE) * mong + (doc.s - Vec3::ONE) * (mong * e);
        let t = Vec3::new(du.t.x + doc.t.x * e, 0.0, du.t.z + doc.t.z * e) * g + Vec3::Y * ((du.t.y + doc.t.y * e) * mong);
        *tt = Trs { t, r: du.r, s: s.max(Vec3::splat(0.02)) };
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::luoi_kieu::TuTheDot;

    fn dich() -> DichLuoi {
        let mut du = TuTheDot::default();
        let mut mot = TuTheDot::default();
        for k in 0..SO_DOT {
            du.t[k] = Vec3::Z * 0.01 * k as f32;
            mot.t[k] = Vec3::new(0.0, 0.002, 0.01) * k as f32;
            du.s[k] = Vec3::new(0.6, 0.3, 1.0);
            mot.s[k] = Vec3::new(0.6, 0.8, 1.0);
        }
        DichLuoi { du, mot, jo_bat_dau: 0.2, jo_du: 0.3, g0: 0.05 }
    }

    #[test]
    fn cong_va_bang() {
        let bang = ma_hoa(&dich());
        let mut w = [0.0f32; 52];
        let mut tt = vec![Trs::DON_VI; 7];
        lai_luoi(&bang, &w, &mut tt);
        assert!(tt.iter().all(|t| *t == Trs::DON_VI), "tongueOut = 0 → đứng yên");
        w[NutArkit::TongueOut.chi_so()] = 1.0;
        lai_luoi(&bang, &w, &mut tt);
        assert!((tt[5].t.z - 0.04 * 0.05).abs() < 1e-6, "khép: chỉ g0: {:?}", tt[5]);
        w[NutArkit::JawOpen.chi_so()] = 0.3;
        lai_luoi(&bang, &w, &mut tt);
        assert!((tt[5].t - Vec3::Z * 0.04).length() < 1e-6 && (tt[5].s - Vec3::new(0.6, 0.3, 1.0)).length() < 1e-6);
        w[NutArkit::JawOpen.chi_so()] = 1.0;
        lai_luoi(&bang, &w, &mut tt);
        assert!((tt[5].t - Vec3::new(0.0, 0.008, 0.04)).length() < 1e-5 && (tt[5].s.y - 0.8).abs() < 1e-5, "{:?}", tt[5]);
        assert_eq!(tt[0], Trs::DON_VI);
        assert_eq!(tt[6], Trs::DON_VI);
        assert!((cong(0.25, 0.2, 0.3, 0.0) - 0.5).abs() < 1e-6);
    }
}
