//! Lưới do BÊN NGOÀI giữ bộ đệm đỉnh (XEM-8.3: bộ đệm kết quả của gắn da GPU) — con của `kho_luoi` để dùng được các
//! trường riêng của `KhoLuoi`/`LuoiGpu`. Bộ vẽ chỉ GIỮ tay cầm (`wgpu::Buffer` đếm tham chiếu), không chép, không ghi.

use super::*;

/// Lưới có bộ đệm đỉnh sẵn trên GPU. `vi_tri`, `phap`: 3 × f32 mỗi đỉnh, dùng được làm bộ đệm đỉnh (`VERTEX`).
/// `uv`/`tam` là dữ liệu tĩnh trên CPU (tải một lần như `tai_luoi`).
#[derive(Clone, Debug)]
pub struct LuoiGpuNgoai {
    pub vi_tri: wgpu::Buffer,
    pub phap: wgpu::Buffer,
    pub so_dinh: u32,
    pub uv: Option<Vec<crate::kieu::Vec2>>,
    pub tam: Vec<[u32; 3]>,
}

impl KhoLuoi {
    /// Đăng ký lưới ngoài. None (cảnh báo) nếu bộ đệm thiếu cờ `VERTEX` hoặc nhỏ hơn `so_dinh × 12` byte.
    /// `ghi_dinh` lên lưới này bị bỏ qua (chủ bộ đệm tự cập nhật).
    pub fn tai_luoi_gpu(&mut self, l: &LuoiGpuNgoai) -> Option<IdLuoi> {
        let n = l.so_dinh as usize;
        for (ten, b) in [("vi_tri", &l.vi_tri), ("phap", &l.phap)] {
            if !b.usage().contains(wgpu::BufferUsages::VERTEX) || b.size() < n as u64 * 12 {
                eprintln!("xuong-ve: CẢNH BÁO tai_luoi_gpu: bộ đệm {ten} thiếu VERTEX hoặc nhỏ hơn {n} × 12 byte — bỏ qua");
                return None;
            }
        }
        let tam = tam_hop_le(&l.tam, n).into_owned();
        let uv = bo_dem(&self.may, "dinh_uv", n as u64 * 8, wgpu::BufferUsages::VERTEX);
        let chi_so = (!tam.is_empty()).then(|| bo_dem(&self.may, "chi_so_tam", tam.len() as u64 * 12, wgpu::BufferUsages::INDEX));
        if let Some(t) = l.uv.as_deref().filter(|t| !t.is_empty() && n > 0) {
            self.ghi(&uv, 0, bytemuck::cast_slice(&t[..t.len().min(n)]), false);
        }
        if let Some(b) = &chi_so {
            self.ghi(b, 0, bytemuck::cast_slice(&tam), false);
        }
        let id = self.cap_id();
        let lg = LuoiGpu { vi_tri: l.vi_tri.clone(), phap: l.phap.clone(), uv, chi_so, so_dinh: n as u32, so_chi_so: tam.len() as u32 * 3, canh: None, tam, ban: None, ngoai: true };
        self.luoi.insert(id, lg);
        Some(id)
    }
}
