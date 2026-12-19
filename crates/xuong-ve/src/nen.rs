//! Nền + sàn của KIỂU MỚI (cảnh có đèn, XEM-4.3), shader `nen.wgsl` ghép sau `chung.wgsl` + `bong.wgsl`.
//! - Nền: `Nen::DaiMau(trên, dưới)` = dải dọc theo vùng nhìn, `Nen::Phang(c)` = màu đặc; màu TUYẾN TÍNH, ra ảnh qua
//!   cùng đường `ra_man` (phơi sáng → ACES → sRGB) như vật. Kiểu cũ (không đèn) vẫn dùng ống `NEN` gamma 2,2 cũ.
//! - Sàn (`Canh.san`): tấm vuông 4 m ở y = hop.0.y (tâm như lưới sàn cũ `duong::luoi_san`), vạch 10/50 cm, nhận
//!   đèn + ánh trời + bóng đổ (`he_so_bong`), mờ dần ở mép; `san = false` → không vẽ gì của sàn.
//! - Bóng tiếp xúc mềm: ảnh độ che sát sàn (`tiep_xuc.rs`: chiếu vật thẳng xuống, độ che theo độ cao), sàn lấy mẫu
//!   song tuyến + lọc lều 5×5 → mép vật sát sàn tối, nhạt dần ra ngoài. Chỉ vẽ khi có sàn. Không cấp phát mỗi khung.

use crate::kho_luoi::KhoLuoi;
use crate::kieu::{Canh, IdLuoi, Mat4, Nen, Vec3};
use crate::shader_nong::{bat_loi, chen_den, lay, NguonShader};
use crate::thiet_bi::{KIEU_SAU, SO_MAU};
use crate::tiep_xuc::{khung_tiep_xuc, BoTiepXuc, CO_TIEP};

/// Nửa cạnh sàn (m) và ô làm tròn tâm — trùng lưới sàn cũ.
pub const NUA_SAN: f32 = 2.0;
const O_SAN: f32 = 0.1;
/// Nền của các ẢNH CHUẨN CŨ (XEM-1.1/1.4/6.2, chụp trước XEM-4.3) — CHỈ cho test ảnh chuẩn cũ. Chọn đường cũ
/// TƯỜNG MINH bằng biến thể `Nen::TroiCu` (không so giá trị): màu trời cũ, lưới sàn vạch, không sàn đặc, không bóng
/// tiếp xúc; ánh trời của vật = `vat_lieu::TROI_CU`. (`Nen::default()` cũng là `TroiCu` để giữ test cũ.)
pub const NEN_KIEM_CU: Nen = Nen::TroiCu;
/// Nền của ỨNG DỤNG: dải màu tuyến tính (trên xanh trời nhạt, dưới gần đen) đi ĐƯỜNG MỚI (ACES + sRGB); bật
/// `Canh.san = true` để có sàn đặc + bóng tiếp xúc mềm. Tham số như ảnh ứng viên `xem_4_3_nen.png`.
pub const NEN_APP: Nen = Nen::DaiMau([0.36, 0.4, 0.5], [0.08, 0.08, 0.1]);
/// Tên cũ của `NEN_APP` (test nền/sàn mới).
pub const NEN_MOI: Nen = NEN_APP;
/// Số f32 của `NenGpu`.
pub const SO_NEN: usize = 32;

/// Hằng `NenGpu` (xem `nen.wgsl`): trên, dưới, sàn (tâm x, y, tâm z, nửa cạnh), tiếp xúc (cỡ ảnh px, bật, cỡ người k, 0),
/// ma trận ảnh tiếp xúc. `tiep` = ma trận ảnh tiếp xúc nếu có vẽ.
pub fn hang_nen(nen: &Nen, hop: (Vec3, Vec3), tiep: Option<&Mat4>) -> [f32; SO_NEN] {
    let (tren, duoi) = nen.tren_duoi();
    let sach = |c: [f32; 3]| c.map(|x| if x.is_finite() { x.max(0.0) } else { 0.0 });
    let mut ra = [0.0f32; SO_NEN];
    ra[..3].copy_from_slice(&sach(tren));
    ra[4..7].copy_from_slice(&sach(duoi));
    let lam_tron = |v: f32| (v / O_SAN).round() * O_SAN;
    ra[8..12].copy_from_slice(&[lam_tron((hop.0.x + hop.1.x) * 0.5), hop.0.y, lam_tron((hop.0.z + hop.1.z) * 0.5), NUA_SAN]);
    if let Some(m) = tiep {
        ra[12..14].copy_from_slice(&[CO_TIEP as f32, 1.0]);
        ra[16..32].copy_from_slice(&m.to_cols_array());
    }
    ra
}

/// Mã WGSL của ống nền/sàn.
pub fn ghep_wgsl() -> String {
    ghep_wgsl_nguon(&NguonShader::new())
}

/// Như `ghep_wgsl` nhưng tệp nào có trong `nguon` (nạp nóng, `shader_nong`) thì dùng bản đó thay bản nhúng.
pub(crate) fn ghep_wgsl_nguon(nguon: &NguonShader) -> String {
    chen_den(nguon, [lay(nguon, "chung"), lay(nguon, "bong"), lay(nguon, "nen")].join("\n"))
}

fn dung_ong(may: &wgpu::Device, bo_cuc: &wgpu::PipelineLayout, sh: &wgpu::ShaderModule, kieu: wgpu::TextureFormat, san: bool) -> wgpu::RenderPipeline {
    let (vs, fs) = if san { ("vs_san", "fs_san") } else { ("vs_nen", "fs_nen") };
    may.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(vs),
        layout: Some(bo_cuc),
        vertex: wgpu::VertexState { module: sh, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
        primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: KIEU_SAU,
            depth_write_enabled: Some(san),
            depth_compare: Some(if san { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::Always }),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState { count: SO_MAU, mask: !0, alpha_to_coverage_enabled: false },
        fragment: Some(wgpu::FragmentState {
            module: sh,
            entry_point: Some(fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: kieu, blend: san.then_some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Nền + sàn + bóng tiếp xúc trên GPU.
pub struct BoNen {
    hang: wgpu::Queue,
    ong_nen: wgpu::RenderPipeline,
    ong_san: wgpu::RenderPipeline,
    /// Bố cục ống + kiểu ảnh đích — giữ để dựng lại ống khi nạp nóng shader.
    bo_cuc: wgpu::PipelineLayout,
    kieu: wgpu::TextureFormat,
    u: wgpu::Buffer,
    nhom1: wgpu::BindGroup,
    tiep: BoTiepXuc,
    co_san: bool,
    co_tiep: bool,
    cu: bool,
}

impl BoNen {
    /// `nhom0` = bố cục nhóm 0 kiểu mới (`BoVatLieu::nhom0`).
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue, kieu: wgpu::TextureFormat, nhom0: &wgpu::BindGroupLayout) -> Self {
        let f = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let bo_cuc1 = may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("nen_nhom1"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: f, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let u = may.create_buffer(&wgpu::BufferDescriptor { label: Some("nen_u"), size: SO_NEN as u64 * 4, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let tiep = BoTiepXuc::moi(may);
        let nhom1 = may.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("nen_nhom1"),
            layout: &bo_cuc1,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&tiep.nhin) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&tiep.lay) },
            ],
        });
        let bo_cuc = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("nen"), bind_group_layouts: &[Some(nhom0), Some(&bo_cuc1)], immediate_size: 0 });
        let sh = may.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("nen"), source: wgpu::ShaderSource::Wgsl(ghep_wgsl().into()) });
        let (ong_nen, ong_san) = (dung_ong(may, &bo_cuc, &sh, kieu, false), dung_ong(may, &bo_cuc, &sh, kieu, true));
        BoNen { hang: hang.clone(), ong_nen, ong_san, bo_cuc, kieu, u, nhom1, tiep, co_san: false, co_tiep: false, cu: false }
    }

    /// Dựng ống nền + sàn bằng `nguon` (trong error scope, dùng lại bố cục cũ); CHƯA thay — xem `thay_ong`.
    pub(crate) fn dung_lai(&self, may: &wgpu::Device, nguon: &NguonShader) -> Result<(wgpu::RenderPipeline, wgpu::RenderPipeline), String> {
        bat_loi(may, nguon, &["chung", "den_kieu", "den_ham", "bong", "nen"], || {
            let sh = may.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("nen"), source: wgpu::ShaderSource::Wgsl(ghep_wgsl_nguon(nguon).into()) });
            (dung_ong(may, &self.bo_cuc, &sh, self.kieu, false), dung_ong(may, &self.bo_cuc, &sh, self.kieu, true))
        })
    }

    /// Thay ống nền + sàn bằng cặp đã dựng ở `dung_lai`.
    pub(crate) fn thay_ong(&mut self, (ong_nen, ong_san): (wgpu::RenderPipeline, wgpu::RenderPipeline)) {
        (self.ong_nen, self.ong_san) = (ong_nen, ong_san);
    }

    /// Ghi hằng nền/sàn + ma trận ảnh tiếp xúc của khung này. `co_vat` = có vật đổ bóng (để vẽ ảnh tiếp xúc).
    pub fn cap_nhat(&mut self, canh: &Canh, co_vat: bool) {
        self.cu = canh.nen.duong_cu();
        let co_vat = co_vat && !self.cu;
        // bóng tiếp xúc cần đèn: cảnh chỉ có ánh môi trường (`den` rỗng, `moi_truong` > 0) = không bóng nào
        let tiep = if canh.san && co_vat && !canh.den.is_empty() { khung_tiep_xuc(canh.hop).map(|(m, _)| m) } else { None };
        self.co_san = canh.san && canh.hop.0.is_finite() && canh.hop.1.is_finite();
        self.co_tiep = tiep.is_some();
        if let Some(m) = &tiep {
            self.tiep.dat(&self.hang, m, canh.hop.0.y);
        }
        let (k, mut h) = (canh.co(), hang_nen(&canh.nen, canh.hop, tiep.as_ref()));
        (h[11], h[14]) = (NUA_SAN / k, k); // sàn giữ cỡ thật: cảnh ở cỡ gốc, máy quay co k lần
        self.hang.write_buffer(&self.u, 0, bytemuck::cast_slice(&h));
    }

    /// Khung này vẽ nền/sàn đường cũ (`Nen::TroiCu`) — người gọi tự vẽ, `ve` không dùng.
    pub fn cu(&self) -> bool {
        self.cu
    }

    /// Lượt ảnh độ che sát sàn (gọi TRƯỚC lượt vẽ cảnh); không có sàn → không làm gì.
    pub fn ve_tiep_xuc(&self, lenh: &mut wgpu::CommandEncoder, kho: &KhoLuoi, ds: &[IdLuoi]) {
        if self.co_tiep {
            self.tiep.ve(lenh, kho, ds);
        }
    }

    /// Vẽ nền (+ sàn) vào lượt đang mở. Sau lời gọi nhóm 0 = `nhom0`, nhóm 1 = của nền.
    pub fn ve(&self, luot: &mut wgpu::RenderPass<'_>, nhom0: &wgpu::BindGroup) {
        luot.set_bind_group(0, nhom0, &[]);
        luot.set_bind_group(1, &self.nhom1, &[]);
        luot.set_pipeline(&self.ong_nen);
        luot.draw(0..3, 0..1);
        if self.co_san {
            luot.set_pipeline(&self.ong_san);
            luot.draw(0..6, 0..1);
        }
    }
}
