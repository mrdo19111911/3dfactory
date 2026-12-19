//! `GanDaGpu`: ống compute gắn da tuyến tính (XEM-8.3, shader `gan.wgsl`). Xem `mod.rs` cho tiêu chuẩn và giới hạn.
//! Dữ liệu nghỉ + da lên GPU một lần (`moi`); mỗi khung `gan` ghi ma trận da rồi chạy compute — KHÔNG đọc gì về CPU.

use glam::Mat4;
use wgpu::util::DeviceExt;
use xuong_kieu::da::Da;
use xuong_kieu::kieu::Vec3;

const NHOM: u32 = 64;
const NHOM_X_TOI_DA: u32 = 4096;

/// Bộ gắn da GPU cho MỘT lưới.
pub struct GanDaGpu {
    pub(crate) may: wgpu::Device,
    pub(crate) hang: wgpu::Queue,
    ong: wgpu::ComputePipeline,
    nhom_gan: wgpu::BindGroup,
    ma_tran: wgpu::Buffer,
    /// Vị trí đã gắn da: 3 × f32 mỗi đỉnh (dùng làm bộ đệm đỉnh vị trí được: STORAGE | VERTEX | COPY_SRC).
    pub vi_tri: wgpu::Buffer,
    /// Pháp tuyến đã gắn da (như trên).
    pub phap: wgpu::Buffer,
    pub so_dinh: u32,
    /// Số ma trận da tối thiểu `gan` cần (= xương lớn nhất được tham chiếu + 1).
    pub so_xuong: usize,
    chia: [u32; 2],
}

fn bo_dem(may: &wgpu::Device, nhan: &str, du_lieu: &[u8], dung: wgpu::BufferUsages) -> wgpu::Buffer {
    // bộ đệm rỗng vẫn cần ≥ 4 byte
    let pad = [0u8; 16];
    may.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(nhan), contents: if du_lieu.is_empty() { &pad } else { du_lieu }, usage: dung })
}

fn muc(b: u32, ghi: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: b,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: !ghi }, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }
}

impl GanDaGpu {
    /// `dinh_nghi`, `phap_nghi` = lưới nghỉ (đã cộng nút gạt nếu có; pháp tuyến đơn vị), cùng độ dài `n`; `da` CSR có `n + 1`
    /// con trỏ. Lỗi (Err, không panic): độ dài lệch, CSR hỏng, vượt giới hạn bộ đệm của thiết bị.
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue, dinh_nghi: &[Vec3], phap_nghi: &[Vec3], da: &Da) -> Result<Self, String> {
        let n = dinh_nghi.len();
        if phap_nghi.len() != n {
            return Err(format!("GanDaGpu: {} pháp tuyến cho {n} đỉnh", phap_nghi.len()));
        }
        if da.con_tro.len() != n + 1 || da.xuong.len() != da.trong_so.len() || da.con_tro.last().copied().unwrap_or(0) as usize != da.xuong.len() || da.con_tro.windows(2).any(|w| w[0] > w[1]) {
            return Err("GanDaGpu: da (CSR) không khớp số đỉnh".into());
        }
        let toi_da = may.limits().max_storage_buffer_binding_size as u64;
        let (b_vt, b_ah) = (n as u64 * 12, da.xuong.len() as u64 * 8);
        if b_vt.max(b_ah) > toi_da || n as u64 > u32::MAX as u64 / 3 {
            return Err(format!("GanDaGpu: {n} đỉnh / {} ảnh hưởng vượt giới hạn bộ đệm {toi_da} byte của thiết bị", da.xuong.len()));
        }
        let so_xuong = da.xuong.iter().max().map_or(0, |&m| m as usize + 1);
        let (b_mt, toi_da_bo) = (so_xuong.max(1) as u64 * 64, (may.limits().max_buffer_size).min(toi_da));
        if b_mt > toi_da_bo {
            return Err(format!("GanDaGpu: chỉ số xương lớn nhất {} đòi {so_xuong} ma trận ({b_mt} byte) vượt giới hạn bộ đệm {toi_da_bo} byte của thiết bị", so_xuong - 1));
        }
        let anh_huong: Vec<[u32; 2]> = da.xuong.iter().zip(&da.trong_so).map(|(&x, &w)| [x, w.to_bits()]).collect();
        let doc = wgpu::BufferUsages::STORAGE;
        let ra_dung = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC;
        let chia = {
            let nhom = (n as u32).div_ceil(NHOM).max(1);
            let gx = nhom.min(NHOM_X_TOI_DA);
            [gx, nhom.div_ceil(gx)]
        };
        let tham = bo_dem(may, "gan_da_tham", bytemuck::cast_slice(&[n as u32, 0, 0, 0]), wgpu::BufferUsages::UNIFORM);
        let b_con_tro = bo_dem(may, "gan_da_con_tro", bytemuck::cast_slice(&da.con_tro), doc);
        let b_ah = bo_dem(may, "gan_da_anh_huong", bytemuck::cast_slice(&anh_huong), doc);
        let b_dinh = bo_dem(may, "gan_da_dinh", bytemuck::cast_slice(dinh_nghi), doc);
        let b_phap = bo_dem(may, "gan_da_phap", bytemuck::cast_slice(phap_nghi), doc);
        let ma_tran = may.create_buffer(&wgpu::BufferDescriptor { label: Some("gan_da_ma_tran"), size: (so_xuong.max(1) * 64) as u64, usage: doc | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ra = |nhan| may.create_buffer(&wgpu::BufferDescriptor { label: Some(nhan), size: (n as u64 * 12).max(16), usage: ra_dung, mapped_at_creation: false });
        let (vi_tri, phap) = (ra("gan_da_ra_vi_tri"), ra("gan_da_ra_phap"));
        let mut mo = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }];
        mo.extend((1..=7).map(|b| muc(b, b >= 6)));
        let bo_cuc = may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("gan_da"), entries: &mo });
        let bo_cuc_ong = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("gan_da"), bind_group_layouts: &[Some(&bo_cuc)], immediate_size: 0 });
        let shader = may.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("gan_da"), source: wgpu::ShaderSource::Wgsl(include_str!("gan.wgsl").into()) });
        let ong = may.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("gan_da"), layout: Some(&bo_cuc_ong), module: &shader, entry_point: Some("gan"), compilation_options: Default::default(), cache: None });
        let bs = [&tham, &b_con_tro, &b_ah, &b_dinh, &b_phap, &ma_tran, &vi_tri, &phap];
        let entries: Vec<_> = bs.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
        let nhom_gan = may.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("gan_da"), layout: &bo_cuc, entries: &entries });
        Ok(GanDaGpu { may: may.clone(), hang: hang.clone(), ong, nhom_gan, ma_tran, vi_tri, phap, so_dinh: n as u32, so_xuong, chia })
    }

    /// Ghi các lệnh gắn da (không nộp) vào `lenh`, nếu cần kèm cặp truy vấn thời điểm (đầu, cuối).
    pub(crate) fn ghi_lenh(&self, lenh: &mut wgpu::CommandEncoder, thoi_diem: Option<(&wgpu::QuerySet, u32)>) {
        let tw = thoi_diem.map(|(q, i)| wgpu::ComputePassTimestampWrites { query_set: q, beginning_of_pass_write_index: Some(i), end_of_pass_write_index: Some(i + 1) });
        let mut luot = lenh.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("gan_da"), timestamp_writes: tw });
        luot.set_pipeline(&self.ong);
        luot.set_bind_group(0, &self.nhom_gan, &[]);
        luot.dispatch_workgroups(self.chia[0], self.chia[1], 1);
    }

    pub(crate) fn ghi_ma_tran(&self, ma_tran_da: &[Mat4]) -> Result<(), String> {
        if ma_tran_da.len() < self.so_xuong {
            return Err(format!("GanDaGpu::gan: {} ma trận da, cần ≥ {}", ma_tran_da.len(), self.so_xuong));
        }
        self.hang.write_buffer(&self.ma_tran, 0, bytemuck::cast_slice(&ma_tran_da[..self.so_xuong]));
        Ok(())
    }

    /// Gắn da một khung: ghi `ma_tran_da` (= `dong_hoc::ma_tran_da`, ≥ `so_xuong` ma trận) rồi nộp lệnh compute.
    /// Kết quả nằm ở `vi_tri`/`phap` (GPU). Không đọc về CPU, không cấp phát bộ đệm.
    pub fn gan(&self, ma_tran_da: &[Mat4]) -> Result<(), String> {
        self.ghi_ma_tran(ma_tran_da)?;
        let mut lenh = self.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("gan_da") });
        self.ghi_lenh(&mut lenh, None);
        self.hang.submit([lenh.finish()]);
        Ok(())
    }
}
