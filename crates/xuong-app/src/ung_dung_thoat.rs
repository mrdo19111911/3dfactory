//! Móc lúc thoát của vỏ app (GD-7.0): `UngDungXuong` bị bỏ (đóng cửa sổ, `main` trả về, test ra khỏi tầm) →
//! chờ luồng xuất nền (≤ 10 s) + ghi nốt dòng log trễ còn dở (mẫu của ≤ `CHU_KY_LOG_TRE` cuối) + tự lưu lần cuối nếu dự án bẩn.
//! Lỗi tệp → `NhatKy` (đã có tệp log thì vào tệp); không bao giờ panic trong `drop`.
use crate::ung_dung::UngDungXuong;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Hạn chờ luồng xuất nền xong lúc thoát (để không để lại tệp `.tam` dở).
pub const HAN_CHO_XUAT: Duration = Duration::from_secs(10);

/// Kết quả của `thoat`: có ghi log trễ không, tệp tự lưu lần cuối (nếu có).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaThoat {
    pub ghi_log_tre: bool,
    pub tu_luu: Option<PathBuf>,
}

impl UngDungXuong {
    /// Việc lúc thoát: ghi log trễ còn dở + tự lưu lần cuối nếu bẩn. Gọi nhiều lần vô hại (lần sau không còn gì
    /// để ghi). `Drop` gọi hàm này; gọi tay được khi muốn biết kết quả.
    pub fn thoat(&mut self) -> KetQuaThoat {
        xuong_nhat_ky::buoc!("dong_app", "thoát: dọn công cụ / xuất nền / log trễ / tự lưu lần cuối");
        // công cụ đang chạy: huỷ + chờ giết tiến trình con (đường `kich_ban_cua_so` gọi `process::exit` ngay sau, không drop)
        self.cong_cu.huy_va_cho(crate::cong_cu::HAN_HUY_KHI_THOAT);
        if !self.cho_xuat_nen_xong(HAN_CHO_XUAT) {
            let noi_dung = format!("thoát khi lượt xuất nền chưa xong sau {} s: có thể còn tệp .tam dở", HAN_CHO_XUAT.as_secs());
            self.nhat_ky.ghi(&crate::kieu::LoiApp::Tep { duong: "luồng xuất".into(), noi_dung });
        }
        let ghi_log_tre = self.ghi_log_tre();
        let tu_luu = match self.tu_luu.as_mut().map(|tl| tl.luu_ngay(Instant::now(), &self.du_an)) {
            Some(Ok(p)) => p,
            Some(Err(e)) => {
                self.nhat_ky.ghi(&e);
                None
            }
            None => None,
        };
        if let Some(p) = &tu_luu {
            xuong_nhat_ky::buoc!("tep", "tự lưu lần cuối lúc thoát → {}", p.display());
        }
        xuong_nhat_ky::buoc!("dong_app", "đã dọn xong (ghi log trễ: {ghi_log_tre})");
        xuong_nhat_ky::xa_lap();
        KetQuaThoat { ghi_log_tre, tu_luu }
    }
}

impl Drop for UngDungXuong {
    fn drop(&mut self) {
        xuong_nhat_ky::buoc!("dong_app", "lý do thoát: app được huỷ (đóng cửa sổ / hết kịch bản){}", if std::thread::panicking() { " khi đang PANIC" } else { "" });
        // panic trong drop lúc đang unwind sẽ huỷ tiến trình → chặn mọi panic ở đây
        let _ = catch_unwind(AssertUnwindSafe(|| self.thoat()));
    }
}
