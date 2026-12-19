//! `impl BoVe for BoVeGpu` — con của `canh_ve` để dùng được các trường riêng (`kho`, `vl`, `bo_nen`).

use super::*;
use crate::kho_luoi::LuoiGpuNgoai;
use crate::kieu::{AnhRgba8, BoVe, IdAnh, LuoiVe};
use crate::shader_nong::NguonShader;

/// `BoVe` của bộ vẽ đủ: mọi việc lưới/ảnh chuyển cho `kho`; riêng `dung_lai_shader` dựng lại ống vật liệu + nền.
/// Cửa sổ (`vong`) và ngoài màn hình (`ngoai_man`) đưa `&mut bv` này cho `UngDung::khung`.
impl BoVe for BoVeGpu {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        self.kho.tai_luoi(l)
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]) {
        self.kho.ghi_dinh(id, dau, vi_tri, phap)
    }
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh {
        self.kho.tai_anh(a)
    }
    fn tai_anh_san(&mut self, a: &AnhRgba8, nho: &[AnhRgba8]) -> IdAnh {
        self.kho.tai_anh_san(a, nho)
    }
    fn tai_luoi_gpu(&mut self, l: &LuoiGpuNgoai) -> Option<IdLuoi> {
        BoVe::tai_luoi_gpu(&mut self.kho, l)
    }
    fn bo(&mut self, id: IdLuoi) {
        self.kho.bo(id)
    }
    fn bo_anh(&mut self, id: IdAnh) {
        self.kho.bo_anh(id)
    }

    /// Ống dựng sẵn ở luồng nền chưa xong → `Ok(false)`. Dựng đủ 6 ống vật liệu + nền/sàn trong error scope rồi
    /// mới thay (tất cả hoặc không); lỗi → `Err`, ống cũ giữ nguyên.
    fn dung_lai_shader(&mut self, nguon: &NguonShader) -> Result<bool, String> {
        if !self.vl.san_xong() {
            return Ok(false);
        }
        let vl = self.vl.dung_lai(nguon)?;
        let nen = self.bo_nen.dung_lai(&self.may, nguon)?;
        self.vl.thay_ong(vl);
        self.bo_nen.thay_ong(nen);
        Ok(true)
    }
}
