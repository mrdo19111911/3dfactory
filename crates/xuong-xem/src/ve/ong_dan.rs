//! Dựng các ống dẫn vẽ (render pipeline). Mọi ống dùng chung một bộ đệm hằng `Chung` ở nhóm 0.

use super::thiet_bi::{KIEU_SAU, SO_MAU};

/// Bố cục bộ đệm đỉnh: chỉ vị trí (hoặc chỉ pháp tuyến) — 3 số thực, ở `location` cho trước.
pub fn bo_cuc_vec3(vi_tri: u32) -> wgpu::VertexBufferLayout<'static> {
    const A0: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
    const A1: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
    wgpu::VertexBufferLayout { array_stride: 12, step_mode: wgpu::VertexStepMode::Vertex, attributes: if vi_tri == 0 { &A0 } else { &A1 } }
}

/// Bố cục đỉnh của đường có màu: vị trí + màu xen kẽ (24 byte).
pub fn bo_cuc_duong_mau() -> wgpu::VertexBufferLayout<'static> {
    const A: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &A }
}

pub struct ThamSo<'a> {
    pub nhan: &'a str,
    pub shader: &'a wgpu::ShaderModule,
    pub vs: &'a str,
    pub bo_dem: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub hinh: wgpu::PrimitiveTopology,
    pub so_sanh: wgpu::CompareFunction,
    pub ghi_sau: bool,
    /// Đẩy mặt lùi ra sau một chút (để cạnh khung dây vẽ đè lên không bị răng cưa độ sâu).
    pub lech_sau: bool,
}

pub fn tao_ong(may: &wgpu::Device, bo_cuc: &wgpu::PipelineLayout, kieu: wgpu::TextureFormat, ts: ThamSo) -> wgpu::RenderPipeline {
    let lech = if ts.lech_sau { wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 } } else { wgpu::DepthBiasState::default() };
    may.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(ts.nhan),
        layout: Some(bo_cuc),
        vertex: wgpu::VertexState { module: ts.shader, entry_point: Some(ts.vs), compilation_options: Default::default(), buffers: ts.bo_dem },
        primitive: wgpu::PrimitiveState { topology: ts.hinh, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: KIEU_SAU,
            depth_write_enabled: Some(ts.ghi_sau),
            depth_compare: Some(ts.so_sanh),
            stencil: Default::default(),
            bias: lech,
        }),
        multisample: wgpu::MultisampleState { count: SO_MAU, mask: !0, alpha_to_coverage_enabled: false },
        fragment: Some(wgpu::FragmentState {
            module: ts.shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: kieu, blend: None, write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
