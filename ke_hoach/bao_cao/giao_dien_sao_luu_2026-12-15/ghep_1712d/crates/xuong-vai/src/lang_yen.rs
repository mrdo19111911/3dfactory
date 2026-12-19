//! Vải LẮNG khi thân đứng yên (ma trận da y nguyên từng bit giữa các bước): rơi tự do `TU_DO` giây, rồi tắt dần tăng đều cho
//! thôi đung đưa, rồi NGHỈ hẳn (bộ giải không chạy nữa tới khi thân đổi tư thế). Thân đổi tư thế → về 0 ngay.
//! ĐO 2026-12-17 (áo khoác công sở, 8 tư thế ngồi): không tắt dần thì sau 3,5 s vẫn còn đỉnh chạy > 10 cm/s; có → nghỉ sau
//! 1,1-1,9 s, vạt cao như nhau (trung bình 44,4 / 45,0 cm).

use crate::kieu::Vec3;

/// Giây đứng yên đầu chưa tắt dần; sau đó hệ số tắt dần tăng `TAT_DAN_MOI_GIAY` (1/s) mỗi giây.
pub const TU_DO: f32 = 0.75;
pub const TAT_DAN_MOI_GIAY: f32 = 20.0;
/// Nghỉ khi 99 % đỉnh chậm hơn mức này (m/s), sau ít nhất / nhiều nhất từng này giây đứng yên.
pub const V_NGHI: f32 = 0.05;
pub const NGAN_NHAT: f32 = 0.25;
pub const DAI_NHAT: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct LangYen {
    giay: f32,
    pub nghi: bool,
}

impl LangYen {
    /// Trước một bước dài `dt`; `yen` = thân không đổi so với bước trước. Trả hệ số tắt dần (1/s) cộng thêm cho bước này.
    pub fn truoc(&mut self, yen: bool, dt: f32) -> f32 {
        self.giay = if yen { self.giay + dt } else { 0.0 };
        TAT_DAN_MOI_GIAY * (self.giay - TU_DO).max(0.0)
    }

    /// Sau bước: đã nghỉ được chưa theo vận tốc đỉnh `v`; nghỉ thì xoá vận tốc (thân đi tiếp thì vải bắt đầu từ đứng yên).
    pub fn sau(&mut self, v: &mut [Vec3]) {
        let nhanh = v.iter().filter(|v| v.length_squared() > V_NGHI * V_NGHI).count();
        self.nghi = self.giay > DAI_NHAT || self.giay > NGAN_NHAT && nhanh * 100 < v.len();
        if self.nghi {
            v.fill(Vec3::ZERO);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn nghi_khi_cham_hoac_het_gio_thuc_khi_than_doi() {
        let (nhanh, cham) = (Vec3::X, Vec3::X * 0.01);
        let mut l = LangYen::default();
        let mut v = vec![nhanh; 10];
        let mut so = 0;
        while !l.nghi {
            assert!(l.truoc(true, 0.1) <= TAT_DAN_MOI_GIAY * (DAI_NHAT + 0.2 - TU_DO));
            l.sau(&mut v);
            so += 1;
        }
        assert!((20..=21).contains(&so) && v.iter().all(|v| *v == Vec3::ZERO), "hết giờ mới nghỉ: {so}");
        assert_eq!(l.truoc(false, 0.1), 0.0);
        v.fill(cham);
        l.sau(&mut v);
        assert!(!l.nghi, "thân vừa đổi tư thế thì chưa nghỉ");
        for _ in 0..3 {
            l.truoc(true, 0.1);
        }
        l.sau(&mut v);
        assert!(l.nghi, "chậm hết thì nghỉ sớm");
    }
}
