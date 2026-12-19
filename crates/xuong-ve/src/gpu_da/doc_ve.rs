//! Nối `GanDaGpu` với bộ vẽ (XEM-8.3): đăng ký 2 bộ đệm kết quả làm lưới của `BoVe` (vẽ THẲNG, 0 lần chép về CPU) và đọc
//! kết quả về CPU chỉ để kiểm thử.

use xuong_kieu::kieu::{Vec2, Vec3};

use super::ong::GanDaGpu;
use crate::kho_luoi::LuoiGpuNgoai;
use crate::kieu::{BoVe, IdLuoi};

impl GanDaGpu {
    /// Đăng ký lưới này với bộ vẽ: bộ vẽ dùng `vi_tri`, `phap` của ta làm bộ đệm đỉnh (không chép). `uv`/`tam` là dữ liệu
    /// tĩnh của lưới (CPU, tải một lần). None nếu bộ vẽ không hỗ trợ (`BoVe::tai_luoi_gpu` mặc định) hoặc dữ liệu sai.
    /// Từ đó mỗi khung chỉ cần `gan(..)` rồi vẽ `VatVe { luoi: id, .. }` như lưới thường.
    pub fn dang_ky(&self, bv: &mut dyn BoVe, uv: Option<Vec<Vec2>>, tam: Vec<[u32; 3]>) -> Option<IdLuoi> {
        bv.tai_luoi_gpu(&LuoiGpuNgoai { vi_tri: self.vi_tri.clone(), phap: self.phap.clone(), so_dinh: self.so_dinh, uv, tam })
    }

    /// Đọc (vị trí, pháp tuyến) về CPU — CHỈ kiểm thử (chờ GPU xong, chép qua bộ đệm trung gian).
    pub fn doc_ket_qua(&self) -> Result<(Vec<Vec3>, Vec<Vec3>), String> {
        let (vt, ph) = (self.doc_bo(&self.vi_tri)?, self.doc_bo(&self.phap)?);
        Ok((vt, ph))
    }

    fn doc_bo(&self, nguon: &wgpu::Buffer) -> Result<Vec<Vec3>, String> {
        let byte = self.so_dinh as u64 * 12;
        if byte == 0 {
            return Ok(Vec::new());
        }
        let dich = self.may.create_buffer(&wgpu::BufferDescriptor { label: Some("gan_da_doc"), size: byte, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut lenh = self.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("gan_da_doc") });
        lenh.copy_buffer_to_buffer(nguon, 0, &dich, 0, byte);
        self.hang.submit([lenh.finish()]);
        let (gui, nhan) = std::sync::mpsc::channel();
        dich.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = gui.send(r);
        });
        self.may.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("đọc kết quả: chờ lỗi: {e}"))?;
        nhan.recv().map_err(|e| e.to_string())?.map_err(|e| format!("đọc kết quả: {e}"))?;
        let ra = {
            let v = dich.slice(..).get_mapped_range().map_err(|e| format!("đọc kết quả: {e}"))?;
            let f: &[f32] = bytemuck::cast_slice(&v);
            f.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect()
        };
        dich.unmap();
        Ok(ra)
    }
}
