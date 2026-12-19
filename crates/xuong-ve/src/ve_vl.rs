//! Vẽ vật kiểu mới (XEM-4.1): mỗi vật bằng ống của vật liệu (`bang_vl`), nhiều đèn + ánh trời (`den`), tông ACES + sRGB.
//! Nhóm 0: gắn 0 = `Chung` (dùng chung bộ đệm với đường cũ), gắn 1 = `AnhSang`, gắn 2–4 = bóng (`bong.rs`). Nhóm 1: riêng vật liệu (nếu có).
//! Bộ đệm đỉnh: 0 = vị trí, 1 = pháp tuyến, 2 = tham số vật (thể hiện, 64 byte), 3 = uv.
//! Không cấp phát mỗi khung khi cảnh ổn định: danh sách, tham số, nhóm 1 đều dùng lại; ống dựng một lần theo `ten`.

use crate::bang_vl::{ghep_wgsl, mo_ta, MoTaVl, ThamSoVat, TAT_CA};
use crate::den::{dong_goi, ghi_moi_truong, CO_ANH_SANG, SO_THUC};
use crate::kho_luoi::KhoLuoi;
use crate::kieu::{Canh, IdAnh, IdLuoi};
use crate::thiet_bi::{KIEU_SAU, SO_MAU};
use std::thread::{spawn, JoinHandle};

/// Bố cục nhóm 0 kiểu mới: 2 bộ đệm uniform (Chung, AnhSang) + bóng (gắn 2, 3, 4 — `bong::muc_bo_cuc`, XEM-4.2).
pub fn bo_cuc_nhom0(may: &wgpu::Device) -> wgpu::BindGroupLayout {
    let muc = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    };
    let [b2, b3, b4] = crate::bong::muc_bo_cuc();
    may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("vl_nhom0"), entries: &[muc(0), muc(1), b2, b3, b4] })
}

fn bo_cuc_dinh() -> [wgpu::VertexBufferLayout<'static>; 4] {
    use wgpu::VertexStepMode::{Instance, Vertex};
    const P: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
    const N: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
    const T: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
    const UV: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![6 => Float32x2];
    let b = |array_stride, step_mode, attributes| wgpu::VertexBufferLayout { array_stride, step_mode, attributes };
    [b(12, Vertex, &P[..]), b(12, Vertex, &N[..]), b(64, Instance, &T[..]), b(8, Vertex, &UV[..])]
}

/// Ống đã dựng của một vật liệu (+ bố cục ống, bố cục nhóm 1 nếu có — giữ để dựng lại khi nạp nóng shader).
struct Ong {
    ten: &'static str,
    ong: wgpu::RenderPipeline,
    bo_cuc: wgpu::PipelineLayout,
    nhom1: Option<wgpu::BindGroupLayout>,
}

/// Lần dựng đầu (nguồn nhúng): bố cục nhóm 1 + bố cục ống + ống.
fn dung_ong(may: &wgpu::Device, nhom0: &wgpu::BindGroupLayout, kieu: wgpu::TextureFormat, m: &MoTaVl) -> Ong {
    let nhom1 = m.nhom_1.map(|n| (n.bo_cuc)(may));
    let ds_nhom: Vec<Option<&wgpu::BindGroupLayout>> = std::iter::once(Some(nhom0)).chain(nhom1.as_ref().map(Some)).collect();
    let bo_cuc = may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(m.ten), bind_group_layouts: &ds_nhom, immediate_size: 0 });
    let ong = dung_ong_ma(may, &bo_cuc, kieu, m, ghep_wgsl(m));
    crate::do_khung::moc(m.ten);
    Ong { ten: m.ten, ong, bo_cuc, nhom1 }
}

/// Shader module từ mã `ma` + ống của vật liệu `m` theo bố cục `bo_cuc` có sẵn.
fn dung_ong_ma(may: &wgpu::Device, bo_cuc: &wgpu::PipelineLayout, kieu: wgpu::TextureFormat, m: &MoTaVl, ma: String) -> wgpu::RenderPipeline {
    let shader = may.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(m.ten), source: wgpu::ShaderSource::Wgsl(ma.into()) });
    let dinh = bo_cuc_dinh();
    may.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(m.ten),
        layout: Some(bo_cuc),
        vertex: wgpu::VertexState { module: &shader, entry_point: Some(m.vs), compilation_options: Default::default(), buffers: &dinh.map(Some) },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: KIEU_SAU,
            depth_write_enabled: Some(m.ghi_sau),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            // như ống mặt cũ: đẩy mặt lùi một chút để cạnh khung dây vẽ đè rõ
            bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
        }),
        multisample: wgpu::MultisampleState { count: SO_MAU, mask: !0, alpha_to_coverage_enabled: m.alpha_phu },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(m.fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: kieu, blend: m.tron, write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Một vật sẽ vẽ: lưới, chỉ số ống, lớp, vị trí trong bộ đệm tham số (= thứ tự trong cảnh đã lọc).
#[derive(Clone, Copy)]
struct Muc {
    luoi: IdLuoi,
    ong: usize,
    lop: u8,
    the_hien: u32,
}

/// Khoá nhóm 1: (ống, id ảnh, thế hệ kho ảnh) — ảnh nạp/thay/bỏ SAU khi nhóm đã dựng cũng làm dựng lại.
type KhoaNhom = (usize, [Option<IdAnh>; 2], u64);
/// Nhóm 1 đã dựng của một vị trí vẽ, kèm khoá để biết khi nào dựng lại.
type NhomDaDung = Option<(KhoaNhom, wgpu::BindGroup)>;

pub struct BoVatLieu {
    may: wgpu::Device,
    hang: wgpu::Queue,
    kieu: wgpu::TextureFormat,
    nhom0_bo_cuc: wgpu::BindGroupLayout,
    nhom0: wgpu::BindGroup,
    anh_sang: wgpu::Buffer,
    ong: Vec<Ong>,
    /// Ống đang dựng sẵn ở luồng nền (`dung_san`).
    san: Vec<(&'static str, JoinHandle<Ong>)>,
    tham: Option<(wgpu::Buffer, usize)>,
    nhap_tham: Vec<ThamSoVat>,
    ds: Vec<Muc>,
    nhom1: Vec<NhomDaDung>,
    nhap_den: [f32; SO_THUC],
    /// Bản đồ bóng đèn chính (XEM-4.2) — gắn vào nhóm 0; `canh_ve` gọi `bong.ve` trước lượt vẽ cảnh.
    pub bong: crate::bong::BoBong,
}

impl BoVatLieu {
    /// `chung` = bộ đệm `Chung` của đường cũ (máy quay), dùng chung.
    pub fn moi(may: &wgpu::Device, hang: &wgpu::Queue, kieu: wgpu::TextureFormat, chung: &wgpu::Buffer) -> Self {
        let anh_sang = may.create_buffer(&wgpu::BufferDescriptor { label: Some("anh_sang"), size: CO_ANH_SANG, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let nhom0_bo_cuc = bo_cuc_nhom0(may);
        let bong = crate::bong::BoBong::moi(may);
        let [b2, b3, b4] = bong.muc_nhom0();
        let nhom0 = may.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vl_nhom0"),
            layout: &nhom0_bo_cuc,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: chung.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: anh_sang.as_entire_binding() }, b2, b3, b4],
        });
        let (may, hang) = (may.clone(), hang.clone());
        BoVatLieu { may, hang, kieu, nhom0_bo_cuc, nhom0, anh_sang, ong: Vec::new(), san: Vec::new(), tham: None, nhap_tham: Vec::new(), ds: Vec::new(), nhom1: Vec::new(), nhap_den: [0.0; SO_THUC], bong }
    }

    /// Bố cục + nhóm 0 kiểu mới (cho nền/sàn `nen.rs` dùng chung đèn, bóng, tông màu).
    pub fn nhom0(&self) -> (&wgpu::BindGroupLayout, &wgpu::BindGroup) {
        (&self.nhom0_bo_cuc, &self.nhom0)
    }

    /// Dựng sẵn mọi ống vật liệu, mỗi ống một luồng nền, để khung đầu và lúc tóc/áo mới lên hình không phải chờ.
    /// Ống lượt 2 (`toc_mep`) KHÔNG dựng sẵn: nó phải dùng bố cục ống của lượt 1 (`chi_so_ong_2`).
    pub fn dung_san(&mut self) {
        self.san.extend(TAT_CA.into_iter().chain([&crate::toc_the::MO_TA_DAC]).map(|m| {
            let (may, nhom0, kieu) = (self.may.clone(), self.nhom0_bo_cuc.clone(), self.kieu);
            (m.ten, spawn(move || dung_ong(&may, &nhom0, kieu, m)))
        }));
    }

    fn chi_so_ong(&mut self, m: &'static MoTaVl) -> usize {
        if let Some(i) = self.ong.iter().position(|o| o.ten == m.ten) {
            return i;
        }
        let san = self.san.iter().position(|s| s.0 == m.ten).and_then(|i| self.san.swap_remove(i).1.join().ok());
        self.ong.push(san.unwrap_or_else(|| dung_ong(&self.may, &self.nhom0_bo_cuc, self.kieu, m)));
        self.ong.len() - 1
    }

    /// Ống lượt 2 `m2` của ống `cha`: dựng bằng CÙNG bố cục ống (và bố cục nhóm 1) của `cha` ⇒ nhóm 1 của vật dùng chung.
    fn chi_so_ong_2(&mut self, m2: &'static MoTaVl, cha: usize) -> usize {
        if let Some(i) = self.ong.iter().position(|o| o.ten == m2.ten) {
            return i;
        }
        let (bo_cuc, nhom1) = (self.ong[cha].bo_cuc.clone(), self.ong[cha].nhom1.clone());
        let ong = dung_ong_ma(&self.may, &bo_cuc, self.kieu, m2, ghep_wgsl(m2));
        crate::do_khung::moc(m2.ten);
        self.ong.push(Ong { ten: m2.ten, ong, bo_cuc, nhom1 });
        self.ong.len() - 1
    }

    /// Đưa đèn, tham số vật, nhóm 1 của khung này lên GPU.
    pub fn cap_nhat(&mut self, canh: &Canh, kho: &KhoLuoi, phoi_sang: f32) {
        dong_goi(canh.den, &canh.nen, phoi_sang, &mut self.nhap_den);
        ghi_moi_truong(canh.moi_truong, &mut self.nhap_den);
        self.hang.write_buffer(&self.anh_sang, 0, bytemuck::cast_slice(&self.nhap_den));
        self.bong.cap_nhat(&self.hang, canh, kho);
        self.ds.clear();
        self.nhap_tham.clear();
        for v in canh.vat.iter().filter(|v| v.hien && kho.lay(v.luoi).is_some()) {
            let m = mo_ta(&v.vat_lieu);
            let ong = self.chi_so_ong(m);
            let the_hien = self.nhap_tham.len() as u32;
            self.nhap_tham.push((m.dong_goi)(&v.vat_lieu));
            self.ds.push(Muc { luoi: v.luoi, ong, lop: m.lop, the_hien });
            if let Some(m2) = m.luot_2 {
                let ong = self.chi_so_ong_2(m2, ong);
                self.ds.push(Muc { luoi: v.luoi, ong, lop: m2.lop, the_hien });
            }
            // nhóm 1 theo vật (`the_hien`), không theo vị trí mục: các lượt của một vật dùng chung
            let i = the_hien as usize;
            if self.nhom1.len() <= i {
                self.nhom1.push(None);
            }
            self.nhom1[i] = match (m.nhom_1, &self.ong[ong].nhom1) {
                (Some(n), Some(bc)) => {
                    let khoa = (ong, v.vat_lieu.cac_anh(), kho.anh().the_he());
                    match self.nhom1[i].take() {
                        Some((k, g)) if k == khoa => Some((k, g)),
                        _ => Some((khoa, (n.nhom)(&self.may, bc, &v.vat_lieu, kho.anh()))),
                    }
                }
                _ => None,
            };
        }
        // lớp nhỏ trước, cùng lớp giữ thứ tự cảnh (sắp ổn định, không cấp phát với số vật nhỏ)
        if !self.ds.is_sorted_by_key(|m| m.lop) {
            self.ds.sort_by_key(|m| m.lop);
        }
        if self.nhap_tham.is_empty() {
            return;
        }
        if self.tham.as_ref().is_none_or(|(_, cap)| *cap < self.nhap_tham.len()) {
            let cap = self.nhap_tham.len().max(16).next_power_of_two();
            let b = self.may.create_buffer(&wgpu::BufferDescriptor { label: Some("tham_vat"), size: cap as u64 * 64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.tham = Some((b, cap));
        }
        if let Some((b, _)) = &self.tham {
            self.hang.write_buffer(b, 0, bytemuck::cast_slice(&self.nhap_tham));
        }
    }

    /// Vẽ các vật vào lượt vẽ đang mở. Sau lời gọi, nhóm 0 là của kiểu mới (người gọi tự đặt lại nếu cần).
    pub fn ve(&self, luot: &mut wgpu::RenderPass<'_>, kho: &KhoLuoi) {
        let Some((tham, _)) = &self.tham else { return };
        luot.set_bind_group(0, &self.nhom0, &[]);
        luot.set_vertex_buffer(2, tham.slice(..));
        let mut ong_dang = usize::MAX;
        for m in &self.ds {
            let (Some(l), o) = (kho.lay(m.luoi), &self.ong[m.ong]) else { continue };
            let Some(ch) = &l.chi_so else { continue };
            if m.ong != ong_dang {
                luot.set_pipeline(&o.ong);
                ong_dang = m.ong;
            }
            if let Some((_, g)) = &self.nhom1[m.the_hien as usize] {
                luot.set_bind_group(1, g, &[]);
            }
            luot.set_vertex_buffer(0, l.vi_tri.slice(..));
            luot.set_vertex_buffer(1, l.phap.slice(..));
            luot.set_vertex_buffer(3, l.uv.slice(..));
            luot.set_index_buffer(ch.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..l.so_chi_so, 0, m.the_hien..m.the_hien + 1);
        }
    }
}

#[path = "ve_vl_nong.rs"]
mod nong;
