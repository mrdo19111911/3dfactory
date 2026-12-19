//! Đo thời gian gắn da trên GPU (XEM-8.3): truy vấn thời điểm đầu/cuối của lượt compute nếu thiết bị có
//! `wgpu::Features::TIMESTAMP_QUERY` (thiết bị dùng chung `gpu_chung` KHÔNG bật; test tự mở thiết bị có bật).
//! Không có → trả `None` ở `do_gpu_ms`; `do_cpu_ms` là đồng hồ CPU quanh (nộp + chờ GPU xong) — CẬN TRÊN của thời gian GPU.

use std::time::Instant;

use glam::Mat4;

use super::ong::GanDaGpu;

impl GanDaGpu {
    /// Thiết bị có đo được thời gian GPU không.
    pub fn co_truy_van_thoi_diem(&self) -> bool {
        self.may.features().contains(wgpu::Features::TIMESTAMP_QUERY)
    }

    /// Gắn da một khung và đo thời gian GPU (ms) của lượt compute. `Ok(None)` nếu thiết bị không có truy vấn thời điểm.
    /// Chờ GPU xong + đọc 16 byte — CHỈ để đo, không dùng trên đường vẽ.
    pub fn do_gpu_ms(&self, ma_tran_da: &[Mat4]) -> Result<Option<f64>, String> {
        if !self.co_truy_van_thoi_diem() {
            return self.gan(ma_tran_da).map(|_| None);
        }
        self.ghi_ma_tran(ma_tran_da)?;
        let q = self.may.create_query_set(&wgpu::QuerySetDescriptor { label: Some("gan_da_tg"), ty: wgpu::QueryType::Timestamp, count: 2 });
        let kich = |dung| self.may.create_buffer(&wgpu::BufferDescriptor { label: Some("gan_da_tg"), size: 16, usage: dung, mapped_at_creation: false });
        let (giai, doc) = (kich(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC), kich(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ));
        let mut lenh = self.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("gan_da_do") });
        self.ghi_lenh(&mut lenh, Some((&q, 0)));
        lenh.resolve_query_set(&q, 0..2, &giai, 0);
        lenh.copy_buffer_to_buffer(&giai, 0, &doc, 0, 16);
        self.hang.submit([lenh.finish()]);
        let (gui, nhan) = std::sync::mpsc::channel();
        doc.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = gui.send(r);
        });
        self.may.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("đo GPU: chờ lỗi: {e}"))?;
        nhan.recv().map_err(|e| e.to_string())?.map_err(|e| format!("đo GPU: {e}"))?;
        let t: [u64; 2] = {
            let v = doc.slice(..).get_mapped_range().map_err(|e| format!("đo GPU: {e}"))?;
            let s: &[u64] = bytemuck::cast_slice(&v);
            [s[0], s[1]]
        };
        doc.unmap();
        Ok(Some(t[1].saturating_sub(t[0]) as f64 * self.hang.get_timestamp_period() as f64 / 1e6))
    }

    /// Gắn da `lan` khung liên tiếp, chờ GPU xong, trả ms/khung theo đồng hồ CPU (cận trên thời gian GPU).
    pub fn do_cpu_ms(&self, ma_tran_da: &[Mat4], lan: u32) -> Result<f64, String> {
        let t = Instant::now();
        for _ in 0..lan.max(1) {
            self.gan(ma_tran_da)?;
        }
        self.may.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("đo CPU: chờ lỗi: {e}"))?;
        Ok(t.elapsed().as_secs_f64() * 1000.0 / lan.max(1) as f64)
    }
}
