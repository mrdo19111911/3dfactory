//! Dựng các ống dẫn vẽ (render pipeline). Mọi ống dùng chung một bộ đệm hằng `Chung` ở nhóm 0.

use crate::thiet_bi::{KIEU_SAU, SO_MAU};

/// Bố cục bộ đệm đỉnh: chỉ vị trí (hoặc chỉ pháp tuyến) — 3 số thực, ở `location` cho trước.
pub fn bo_cuc_vec3(vi_tri: u32) -> wgpu::VertexBufferLayout<'static> {
    const A0: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
    const A1: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
    wgpu::VertexBufferLayout { array_stride: 12, step_mode: wgpu::VertexStepMode::Vertex, attributes: if vi_tri == 0 { &A0 } else { &A1 } }
}

/// Màu của từng vật: 4 số thực ở `location(2)`, đổi theo THỂ HIỆN (vẽ vật i bằng thể hiện i..i+1).
pub fn bo_cuc_mau_vat() -> wgpu::VertexBufferLayout<'static> {
    const A: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![2 => Float32x4];
    wgpu::VertexBufferLayout { array_stride: 16, step_mode: wgpu::VertexStepMode::Instance, attributes: &A }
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

/// Cỡ bộ đệm hằng `Chung` (40 số thực, xem `luoi.wgsl`).
pub const CO_CHUNG: u64 = 160;
/// Chỉ số ống trong mảng `tao_bo_ong`.
pub const MAT: usize = 0;
pub const CANH: usize = 1;
pub const SAN: usize = 2;
pub const DOAN: usize = 3;
pub const NEN: usize = 4;

/// Bộ đệm hằng `Chung` + nhóm gắn + 5 ống: mặt vật, cạnh khung dây, sàn, đoạn (xuyên da), nền dải.
pub fn tao_bo_ong(may: &wgpu::Device, kieu: wgpu::TextureFormat) -> (wgpu::Buffer, wgpu::BindGroup, [wgpu::RenderPipeline; 5]) {
    let chung = may.create_buffer(&wgpu::BufferDescriptor { label: Some("chung"), size: CO_CHUNG, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let bo_cuc_nhom = may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("chung"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let nhom = may.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("chung"), layout: &bo_cuc_nhom, entries: &[wgpu::BindGroupEntry { binding: 0, resource: chung.as_entire_binding() }] });
    let bo_cuc = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("chung"), bind_group_layouts: &[Some(&bo_cuc_nhom)], immediate_size: 0 });
    let sh_luoi = may.create_shader_module(wgpu::include_wgsl!("luoi.wgsl"));
    let sh_duong = may.create_shader_module(wgpu::include_wgsl!("duong.wgsl"));
    use wgpu::{CompareFunction as S, PrimitiveTopology as H};
    let ong = |ts: ThamSo| tao_ong(may, &bo_cuc, kieu, ts);
    let duong_mau = [Some(bo_cuc_duong_mau())];
    let ds = [
        ong(ThamSo { nhan: "mat", shader: &sh_luoi, vs: "vs", bo_dem: &[Some(bo_cuc_vec3(0)), Some(bo_cuc_vec3(1)), Some(bo_cuc_mau_vat())], hinh: H::TriangleList, so_sanh: S::Less, ghi_sau: true, lech_sau: true }),
        ong(ThamSo { nhan: "canh", shader: &sh_duong, vs: "vs_canh", bo_dem: &[Some(bo_cuc_vec3(0))], hinh: H::LineList, so_sanh: S::LessEqual, ghi_sau: false, lech_sau: false }),
        ong(ThamSo { nhan: "san", shader: &sh_duong, vs: "vs_mau", bo_dem: &duong_mau, hinh: H::LineList, so_sanh: S::Less, ghi_sau: true, lech_sau: false }),
        // đoạn (xương, trục): tắt kiểm độ sâu để luôn nhìn thấy xuyên qua da
        ong(ThamSo { nhan: "doan", shader: &sh_duong, vs: "vs_mau", bo_dem: &duong_mau, hinh: H::LineList, so_sanh: S::Always, ghi_sau: false, lech_sau: false }),
        ong(ThamSo { nhan: "nen", shader: &sh_duong, vs: "vs_nen", bo_dem: &[], hinh: H::TriangleList, so_sanh: S::Always, ghi_sau: false, lech_sau: false }),
    ];
    (chung, nhom, ds)
}
