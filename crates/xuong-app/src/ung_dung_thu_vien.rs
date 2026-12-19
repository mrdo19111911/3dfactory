//! Thư viện mẫu THẬT trong app (nối GD-5.1): lúc khởi động quét thư mục mẫu (`thu_vien::quet_ghi`, mẫu hỏng →
//! bảng lỗi), đưa danh mục + ảnh nhỏ (giải mã PNG bằng `xuong-anh`, nạp lười một lần/ảnh) vào bảng Thư viện;
//! áp mẫu = `thu_vien::ap` = MỘT bước hoàn tác.
//!
//! Thư mục mẫu: đối số `--thu-vien <thư mục>`, không có thì biến môi trường `XUONG_THU_VIEN`; không có cả hai →
//! bỏ qua êm (bảng giữ danh mục đang có). Có chỉ định mà không phải thư mục → một dòng bảng lỗi.
use crate::kieu::LoiApp;
use xuong_bang::kieu::AnhRgba8;
use crate::thu_vien;
use crate::thu_vien_anh::xem_kem_anh;
use crate::ung_dung::UngDungXuong;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Biến môi trường chỉ thư mục thư viện mẫu.
pub const BIEN_THU_VIEN: &str = "XUONG_THU_VIEN";

/// Thư mục thư viện: đối số thắng, rồi biến môi trường (chuỗi rỗng = không có).
pub fn chon_thu_muc(doi_so: Option<&Path>, bien: Option<OsString>) -> Option<PathBuf> {
    doi_so.map(Path::to_path_buf).or_else(|| bien.filter(|s| !s.is_empty()).map(PathBuf::from))
}

/// Giải mã ảnh nhỏ PNG bằng `xuong-anh` (lỗi → chữ, không panic).
pub fn giai_ma_png(byte: &[u8]) -> Result<AnhRgba8, String> {
    xuong_anh::png::doc_png(byte).map_err(|e| e.to_string())
}

impl UngDungXuong {
    /// Quét thư viện ở `goc`, thay danh mục bảng Thư viện (kèm ảnh nhỏ). Trả số mẫu đọc được.
    pub fn nap_thu_vien(&mut self, goc: &Path) -> usize {
        if !goc.is_dir() {
            let noi_dung = "không phải thư mục thư viện mẫu".to_string();
            self.nhat_ky.ghi(&LoiApp::Tep { duong: goc.display().to_string(), noi_dung });
            return 0;
        }
        self.thu_vien = thu_vien::quet_ghi(goc, &mut self.nhat_ky);
        self.goc_thu_vien = Some(goc.to_path_buf());
        self.xem.thu_vien = xem_kem_anh(&self.thu_vien, &self.du_an, &mut self.kho_anh_nho, &giai_ma_png, &mut self.nhat_ky);
        self.thu_vien.len()
    }

    /// Áp mẫu có `id` (vd "than/cao") qua `thu_vien::ap`: một bước hoàn tác, đánh dấu tầng đổi, gửi thợ.
    /// false = không có mẫu đó hoặc mẫu không đổi gì.
    pub fn ap_mau(&mut self, id: &str) -> bool {
        let Some(m) = self.thu_vien.iter().find(|m| m.id == id) else { return false };
        let cu = self.du_an.clone();
        thu_vien::ap(m, &mut self.du_an, &mut self.lich_su);
        let doi = self.du_an != cu;
        crate::nhat_ky_app::ly_do(|| format!("áp mẫu thư viện {id}"));
        if xuong_nhat_ky::dang_bat() {
            xuong_nhat_ky::buoc!("lenh", "áp mẫu thư viện {id}: {}", crate::nhat_ky_nguon::khac_du_an(&cu, &self.du_an));
        }
        self.danh_dau_khac(&cu);
        self.gui_tho();
        doi
    }
}
