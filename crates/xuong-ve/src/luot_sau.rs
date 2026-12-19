//! Lượt vẽ CHỈ độ sâu từ một ma trận chiếu cho trước (XEM-4.2): dùng cho bản đồ bóng đèn chính (`bong.rs`)
//! và ảnh độ sâu nhìn từ trên xuống cho bóng tiếp xúc của sàn (`nen.rs`). Shader `bong_sau.wgsl`.
//! Tài nguyên (ống, ảnh, bộ đệm) dựng MỘT lần; mỗi khung chỉ ghi ma trận + mở một lượt vẽ.

use crate::kho_luoi::KhoLuoi;
use crate::kieu::{IdLuoi, Mat4};
use crate::ong_dan::bo_cuc_vec3;

/// Kiểu ảnh độ sâu của các lượt này (đọc lại trong shader bằng `texture_depth_2d`).
pub const KIEU_BONG: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Ống vẽ độ sâu (không có bước tô màu) + bố cục nhóm 0 (một ma trận).
pub struct OngSau {
    bo_cuc: wgpu::BindGroupLayout,
    ong: wgpu::RenderPipeline,
}

impl OngSau {
    pub fn moi(may: &wgpu::Device) -> Self {
        let bo_cuc = may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bong_sau"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let bo_cuc_ong = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("bong_sau"), bind_group_layouts: &[Some(&bo_cuc)], immediate_size: 0 });
        let shader = may.create_shader_module(wgpu::include_wgsl!("bong_sau.wgsl"));
        let ong = may.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("bong_sau"),
            layout: Some(&bo_cuc_ong),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(bo_cuc_vec3(0))] },
            // không bỏ mặt sau: lưới hở (vải, tóc thẻ) vẫn đổ bóng
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: KIEU_BONG,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                // lệch theo độ dốc: mặt chếch so với đèn được đẩy lùi thêm (chống mụn bóng, phần còn lại ở shader)
                bias: wgpu::DepthBiasState { constant: 0, slope_scale: 1.5, clamp: 0.0 },
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });
        OngSau { bo_cuc, ong }
    }
}

/// Một ảnh độ sâu vuông `co × co` + bộ đệm ma trận của nó.
pub struct LuotSau {
    pub co: u32,
    mt: wgpu::Buffer,
    nhom: wgpu::BindGroup,
    /// Ảnh độ sâu để shader đọc.
    pub nhin: wgpu::TextureView,
}

impl LuotSau {
    pub fn moi(may: &wgpu::Device, ong: &OngSau, co: u32, nhan: &'static str) -> Self {
        let mt = may.create_buffer(&wgpu::BufferDescriptor { label: Some(nhan), size: 64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let nhom = may.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(nhan), layout: &ong.bo_cuc, entries: &[wgpu::BindGroupEntry { binding: 0, resource: mt.as_entire_binding() }] });
        let anh = may.create_texture(&wgpu::TextureDescriptor {
            label: Some(nhan),
            size: wgpu::Extent3d { width: co, height: co, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: KIEU_BONG,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let nhin = anh.create_view(&wgpu::TextureViewDescriptor::default());
        LuotSau { co, mt, nhom, nhin }
    }

    /// Ghi ma trận chiếu × nhìn cho lần vẽ kế tiếp.
    pub fn dat(&self, hang: &wgpu::Queue, mt: &Mat4) {
        hang.write_buffer(&self.mt, 0, bytemuck::cast_slice(&mt.to_cols_array()));
    }

    /// Xoá về 1 (xa nhất) rồi vẽ độ sâu các lưới `ds`.
    pub fn ve(&self, lenh: &mut wgpu::CommandEncoder, ong: &OngSau, kho: &KhoLuoi, ds: &[IdLuoi]) {
        let mut luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bong_sau"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.nhin,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        luot.set_pipeline(&ong.ong);
        luot.set_bind_group(0, &self.nhom, &[]);
        for l in ds.iter().filter_map(|id| kho.lay(*id)) {
            let Some(ch) = &l.chi_so else { continue };
            luot.set_vertex_buffer(0, l.vi_tri.slice(..));
            luot.set_index_buffer(ch.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..l.so_chi_so, 0, 0..1);
        }
    }
}
