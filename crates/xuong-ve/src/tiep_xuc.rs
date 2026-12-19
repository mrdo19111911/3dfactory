//! Ảnh "độ che sát sàn" cho bóng tiếp xúc mềm của sàn kiểu mới (XEM-4.3), shader `tiep_xuc.wgsl`.
//! Chiếu thẳng đứng mọi vật đục xuống mặt sàn: mỗi mảnh ghi 1 − smoothstep(0, CAO_TIEP, độ cao trên sàn), trộn MAX
//! (mặt thấp nhất thắng), MSAA 4 rồi gộp → ảnh R8 mềm sẵn ở mép (tỉ lệ phủ). Sàn lấy mẫu song tuyến + lọc lều 5×5.
//! Ô ảnh cố định theo mét (≥ `O_TOI_THIEU`, tâm bám ô) → ổn định, không phụ thuộc máy quay. Không cấp phát mỗi khung.

use crate::kho_luoi::KhoLuoi;
use crate::kieu::{IdLuoi, Mat4, Vec3};
use crate::ong_dan::bo_cuc_vec3;
use glam::Vec4;

/// Cạnh ảnh (px).
pub const CO_TIEP: u32 = 128;
/// Cỡ ô nhỏ nhất (m) — quyết định độ mềm của bóng tiếp xúc (lọc lều 5×5 ≈ ±2 ô).
pub const O_TOI_THIEU: f32 = 0.025;
/// Vật cao hơn sàn từ mức này (m) trở lên không che.
pub const CAO_TIEP: f32 = 0.2;
const LE: f32 = 0.1;
const KIEU: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// Ma trận chiếu thẳng đứng (x → clip x, z → clip y, clip z = 0,5) phủ hộp `hop` (+10 cm), và cỡ ô (m).
pub fn khung_tiep_xuc(hop: (Vec3, Vec3)) -> Option<(Mat4, f32)> {
    let (a, b) = hop;
    if !(a.is_finite() && b.is_finite() && a.cmple(b).all()) {
        return None;
    }
    let nua = (b.x - a.x).max(b.z - a.z) * 0.5 + LE;
    let o = O_TOI_THIEU.max(2.0 * nua / CO_TIEP as f32);
    let (cx, cz) = (((a.x + b.x) * 0.5 / o).round() * o, ((a.z + b.z) * 0.5 / o).round() * o);
    let k = 2.0 / (o * CO_TIEP as f32);
    let m = Mat4::from_cols(Vec4::new(k, 0.0, 0.0, 0.0), Vec4::ZERO, Vec4::new(0.0, k, 0.0, 0.0), Vec4::new(-cx * k, -cz * k, 0.5, 1.0));
    Some((m, o))
}

pub struct BoTiepXuc {
    ong: wgpu::RenderPipeline,
    u: wgpu::Buffer,
    nhom: wgpu::BindGroup,
    msaa: wgpu::TextureView,
    /// Ảnh độ che (đã gộp MSAA) + bộ lấy mẫu song tuyến cho sàn.
    pub nhin: wgpu::TextureView,
    pub lay: wgpu::Sampler,
}

fn anh(may: &wgpu::Device, so_mau: u32) -> wgpu::TextureView {
    let usage = if so_mau > 1 { wgpu::TextureUsages::RENDER_ATTACHMENT } else { wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING };
    let size = wgpu::Extent3d { width: CO_TIEP, height: CO_TIEP, depth_or_array_layers: 1 };
    let t = may.create_texture(&wgpu::TextureDescriptor { label: Some("tiep_xuc"), size, mip_level_count: 1, sample_count: so_mau, dimension: wgpu::TextureDimension::D2, format: KIEU, usage, view_formats: &[] });
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

impl BoTiepXuc {
    pub fn moi(may: &wgpu::Device) -> Self {
        let bo_cuc = may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tiep_xuc"),
            entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }],
        });
        let u = may.create_buffer(&wgpu::BufferDescriptor { label: Some("tiep_xuc"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let nhom = may.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("tiep_xuc"), layout: &bo_cuc, entries: &[wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() }] });
        let bo_cuc_ong = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("tiep_xuc"), bind_group_layouts: &[Some(&bo_cuc)], immediate_size: 0 });
        let sh = may.create_shader_module(wgpu::include_wgsl!("tiep_xuc.wgsl"));
        let max = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
        let ong = may.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tiep_xuc"),
            layout: Some(&bo_cuc_ong),
            vertex: wgpu::VertexState { module: &sh, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(bo_cuc_vec3(0))] },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState { count: 4, mask: !0, alpha_to_coverage_enabled: false },
            fragment: Some(wgpu::FragmentState {
                module: &sh,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: KIEU, blend: Some(wgpu::BlendState { color: max, alpha: max }), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let lay = may.create_sampler(&wgpu::SamplerDescriptor { label: Some("tiep_xuc"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        BoTiepXuc { ong, u, nhom, msaa: anh(may, 4), nhin: anh(may, 1), lay }
    }

    /// Ghi ma trận + mặt sàn `y_san` cho lần vẽ kế tiếp.
    pub fn dat(&self, hang: &wgpu::Queue, mt: &Mat4, y_san: f32) {
        let mut h = [0.0f32; 20];
        h[..16].copy_from_slice(&mt.to_cols_array());
        h[16..18].copy_from_slice(&[y_san, CAO_TIEP]);
        hang.write_buffer(&self.u, 0, bytemuck::cast_slice(&h));
    }

    /// Xoá về 0 rồi chiếu các lưới `ds` xuống ảnh độ che.
    pub fn ve(&self, lenh: &mut wgpu::CommandEncoder, kho: &KhoLuoi, ds: &[IdLuoi]) {
        let mut luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tiep_xuc"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.msaa,
                depth_slice: None,
                resolve_target: Some(&self.nhin),
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard },
            })],
            ..Default::default()
        });
        luot.set_pipeline(&self.ong);
        luot.set_bind_group(0, &self.nhom, &[]);
        for l in ds.iter().filter_map(|id| kho.lay(*id)) {
            let Some(ch) = &l.chi_so else { continue };
            luot.set_vertex_buffer(0, l.vi_tri.slice(..));
            luot.set_index_buffer(ch.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..l.so_chi_so, 0, 0..1);
        }
    }
}
