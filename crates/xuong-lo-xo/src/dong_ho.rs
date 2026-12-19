//! Đồng hồ bước cố định: tích dt thực → số bước 1/60 s — mục TOC-2.5.
//!
//! Lựa chọn:
//! - Phần dư tích luỹ f64; số bước = ⌊dư/dt + 1e-6⌋ (dung sai nhỏ để 144 khung × f32(1/144) = 1 s vẫn ra
//!   đúng 60 bước dù làm tròn f32); dư âm cỡ 1e-8 s sau phép trừ bị kẹp về 0.
//! - `dt_that` âm/0/NaN/vô cực → 0 bước, KHÔNG đổi dư.
//! - Trần `TRAN_BUOC` bước/khung (khung giật, tab ngủ…): phần BƯỚC NGUYÊN thừa bị BỎ (thời gian mô
//!   phỏng chậm lại so với thực), chỉ giữ phần lẻ < dt để pha bước không nhảy.

use crate::kieu::{DongHo, DT_CHUAN};

/// Số bước tối đa mỗi khung.
pub const TRAN_BUOC: u32 = 8;
/// Dung sai (đơn vị: bước) khi lấy phần nguyên.
const DUNG_SAI: f64 = 1e-6;

impl DongHo {
    /// Đồng hồ bước `dt` giây (dt > 0), dư = 0. `dt` ≤ 0 hoặc không hữu hạn → dùng `DT_CHUAN`.
    pub fn moi(dt: f32) -> DongHo {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { DT_CHUAN };
        DongHo { dt, du: 0.0 }
    }

    /// Cộng `dt_that` (≥ 0) vào phần dư, trả số bước `dt` cần chạy và giữ phần dư sang khung sau.
    /// 1 s chạy ở 30/60/144 khung thực phải cho đúng 60 bước khi dt = 1/60. Tối đa `TRAN_BUOC`.
    pub fn so_buoc(&mut self, dt_that: f32) -> u32 {
        if !dt_that.is_finite() || dt_that <= 0.0 {
            return 0;
        }
        let dt = self.dt as f64;
        self.du += dt_that as f64;
        let n = (self.du / dt + DUNG_SAI).floor();
        if n > TRAN_BUOC as f64 {
            // Bỏ các bước nguyên thừa, giữ phần lẻ.
            self.du = self.du.rem_euclid(dt);
            if self.du >= dt - DUNG_SAI * dt {
                self.du = 0.0;
            }
            return TRAN_BUOC;
        }
        self.du = (self.du - n * dt).max(0.0);
        n as u32
    }

    /// Thời gian dư hiện tại (giây).
    pub fn du(&self) -> f32 {
        self.du as f32
    }
}

impl Default for DongHo {
    fn default() -> Self {
        DongHo::moi(DT_CHUAN)
    }
}
