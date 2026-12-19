//! Phần tệp của `UngDungXuong`: lưu / mở dự án (qua `tep`, GD-4.1) và tự lưu theo đồng hồ (`tu_luu`, GD-4.2).
//! Lỗi luôn vào nhật ký (bảng lỗi) và dự án đang mở giữ nguyên.
use crate::kieu::LoiApp;
use crate::lich_su::LichSu;
use crate::tep;
use crate::tu_luu::TuLuu;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

impl UngDungXuong {
    /// Bật tự lưu vào `thu_muc` mỗi `chu_ky` (dự án hiện tại coi là "đã lưu").
    pub fn bat_tu_luu(&mut self, thu_muc: PathBuf, chu_ky: Duration) {
        let mut tl = TuLuu::moi(thu_muc, chu_ky);
        tl.dat_da_luu(&self.du_an);
        self.tu_luu = Some(tl);
    }

    /// Một bước tự lưu theo đồng hồ `bay_gio` (app gọi mỗi khung; test đưa đồng hồ giả). Lỗi → nhật ký.
    pub fn buoc_tu_luu(&mut self, bay_gio: Instant) -> Option<PathBuf> {
        let tl = self.tu_luu.as_mut()?;
        match tl.buoc(bay_gio, &self.du_an) {
            Ok(p) => p,
            Err(e) => {
                self.nhat_ky.ghi(&e);
                None
            }
        }
    }

    /// Lưu dự án ra `duong` (ghi nguyên tử). Lỗi → nhật ký + trả lỗi.
    pub fn luu(&mut self, duong: &Path) -> Result<(), LoiApp> {
        let kq = tep::luu(&self.du_an, duong);
        match &kq {
            Ok(()) => {
                self.duong_du_an = Some(duong.to_path_buf());
                if let Some(tl) = &mut self.tu_luu {
                    tl.dat_da_luu(&self.du_an);
                }
            }
            Err(e) => self.nhat_ky.ghi(e),
        }
        kq
    }

    /// Ctrl+S: lưu vào tệp dự án đang mở; chưa có tệp → tệp mới tên tự sinh trong thư mục dự án mặc định
    /// (`ung_dung_luu.rs`, không mở hộp thoại). Lỗi đã vào nhật ký.
    pub fn luu_nhanh(&mut self) {
        match self.duong_du_an.clone() {
            Some(p) => {
                let _ = self.luu(&p);
            }
            None => {
                let _ = self.luu_moi();
            }
        }
    }

    /// Mở dự án `duong`: đọc trọn vẹn mới thay (lỗi → giữ dự án cũ + nhật ký). Lịch sử bắt đầu lại;
    /// tầng có tham số khác dự án cũ bị đánh dấu bẩn rồi gửi thợ nền.
    pub fn mo(&mut self, duong: &Path) -> Result<(), LoiApp> {
        let moi = tep::mo(duong).inspect_err(|e| self.nhat_ky.ghi(e))?;
        let cu = std::mem::replace(&mut self.du_an, moi);
        self.lich_su = LichSu::moi();
        self.so_lan_mo += 1;
        self.duong_du_an = Some(duong.to_path_buf());
        if let Some(tl) = &mut self.tu_luu {
            tl.dat_da_luu(&self.du_an);
        }
        self.danh_dau_khac(&cu);
        self.gui_tho();
        Ok(())
    }
}
