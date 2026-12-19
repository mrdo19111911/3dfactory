//! Phát hoạt ảnh trong app: mỗi khung tiến `giay` của dự án theo đồng hồ khung (`dt` × tốc độ), lặp trong vùng lặp.
//!
//! Quy ước:
//! - Bật/tắt bằng `Lenh::Phat` (Space ở bảng dòng thời gian, nút Phát/Dừng); trạng thái phát KHÔNG nằm trong dự án.
//! - Giờ tiến khi phát GHI THẲNG `du_an.giay` (KHÔNG vào lịch sử hoàn tác — phát 10 s không sinh 600 bước) và
//!   đánh dấu bẩn tầng `Dong` (+ các tầng sau) → thợ nền lấy mẫu tư thế mới. Kéo đầu đọc (`DatGiay`) vẫn qua lịch sử.
//! - Vùng lặp = `xem.dong_thoi_gian.lap` nếu hợp lệ trong [0, dài clip], không thì [0, dài clip].
//! - Không có clip (hoặc clip dài 0) → tự tắt phát, không đổi gì.
//! - `dt` lạ (âm, NaN) coi là 0; `dt` lớn bị chặn `DT_TOI_DA` (khung bị treo lâu không làm nhảy cóc nhiều vòng).
use crate::kieu::TangId;
use crate::ung_dung::UngDungXuong;

/// Bước thời gian tối đa một khung (giây).
pub const DT_TOI_DA: f32 = 0.25;

/// Vùng lặp hợp lệ trong [0, dai]: `lap` nếu hữu hạn và 0 ≤ đầu < cuối ≤ dai, không thì (0, dai).
pub fn vung_lap(dai: f32, lap: Option<(f32, f32)>) -> (f32, f32) {
    match lap {
        Some((a, b)) if a.is_finite() && b.is_finite() && 0.0 <= a && a < b && b <= dai => (a, b),
        _ => (0.0, dai.max(0.0)),
    }
}

/// Giờ mới sau khi tiến `dt` giây với tốc độ `toc_do`, gói vào [đầu, cuối) của vùng lặp. Vùng rỗng → giữ `giay`.
/// Giờ đang nằm ngoài vùng (vd người dùng kéo ra ngoài) cũng được gói vào vùng.
pub fn tien_giay(giay: f32, dt: f32, toc_do: f32, (dau, cuoi): (f32, f32)) -> f32 {
    let dai = cuoi - dau;
    if !(dai > 0.0) || !giay.is_finite() {
        return giay;
    }
    let dt = if dt.is_finite() { dt.clamp(0.0, DT_TOI_DA) } else { 0.0 };
    let v = if toc_do.is_finite() { toc_do } else { 1.0 };
    let t = dau + (giay + dt * v - dau).rem_euclid(dai);
    // rem_euclid có thể trả đúng `dai` do làm tròn → ép về [đầu, cuối)
    if t >= cuoi { dau } else { t }
}

impl UngDungXuong {
    /// Độ dài clip đang chọn (0 = không có clip hoặc clip không có trong danh mục).
    pub fn dai_clip(&self) -> f32 {
        let ten = self.du_an.clip.as_ref();
        self.xem.chuyen_dong.clip.iter().find(|c| Some(&c.ten) == ten).map_or(0.0, |c| c.dai)
    }

    /// Một bước phát (gọi đầu `khung`). Trả true nếu giờ dự án đã đổi.
    pub fn buoc_phat(&mut self, dt: f32) -> bool {
        if !self.dang_phat {
            return false;
        }
        let dai = self.dai_clip();
        if !(dai > 0.0) {
            self.dang_phat = false;
            return false;
        }
        let vung = vung_lap(dai, self.xem.dong_thoi_gian.lap);
        let moi = tien_giay(self.du_an.giay, dt, self.toc_do, vung);
        if moi == self.du_an.giay {
            return false;
        }
        self.du_an.giay = moi;
        crate::nhat_ky_app::ly_do_lap(|| "phát clip (mỗi khung)".into());
        self.do_thi.danh_dau_tang(TangId::Dong);
        true
    }
}
