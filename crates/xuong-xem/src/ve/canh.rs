//! Cảnh 3D: hằng chung (máy quay, đèn), bốn ống dẫn, lưới da, sàn, đoạn xương. Vẽ theo thứ tự sàn → mặt → cạnh → đoạn.

use super::duong::{luoi_san, tu_doan, BoDuong, DinhDuong};
use super::luoi::Luoi;
use super::may_quay::MayQuay;
use super::ong_dan::{bo_cuc_duong_mau, bo_cuc_vec3, tao_ong, ThamSo};
use super::thiet_bi::ThietBi;
use crate::kieu::KhungHinh;
use glam::Vec3;

pub const MAU_TROI: wgpu::Color = wgpu::Color { r: 0.875, g: 0.902, b: 0.918, a: 1.0 };
const MAU_CANH: [f32; 4] = [0.16, 0.12, 0.11, 1.0];

pub struct Canh {
    chung: wgpu::Buffer,
    nhom: wgpu::BindGroup,
    ong_mat: wgpu::RenderPipeline,
    ong_canh: wgpu::RenderPipeline,
    ong_san: wgpu::RenderPipeline,
    ong_doan: wgpu::RenderPipeline,
    luoi: Luoi,
    san: BoDuong,
    doan: BoDuong,
    hop_san: Option<(Vec3, Vec3)>,
    khung_day: bool,
    nhap: Vec<DinhDuong>,
}

/// 32 số thực của `Chung` trong shader: ma trận, mắt, đèn chính, đèn phụ, màu cạnh.
fn hang_chung(m: &MayQuay) -> [f32; 32] {
    let (phai, len, lui) = m.truc();
    let den_chinh = (phai * 0.5 + len * 0.8 + lui * 0.6).normalize();
    let den_phu = (-phai * 0.8 + len * 0.15 + lui * 0.35).normalize();
    let mut ra = [0.0f32; 32];
    ra[..16].copy_from_slice(&m.nhin_chieu().to_cols_array());
    ra[16..19].copy_from_slice(&m.mat().to_array());
    ra[20..23].copy_from_slice(&den_chinh.to_array());
    ra[24..27].copy_from_slice(&den_phu.to_array());
    ra[28..32].copy_from_slice(&MAU_CANH);
    ra
}

impl Canh {
    pub fn moi(tb: &ThietBi) -> Self {
        let may = &tb.may;
        let chung = may.create_buffer(&wgpu::BufferDescriptor { label: Some("chung"), size: 128, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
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
        let ong = |ts: ThamSo| tao_ong(may, &bo_cuc, tb.kieu(), ts);
        let duong_mau = [Some(bo_cuc_duong_mau())];
        Canh {
            ong_mat: ong(ThamSo { nhan: "mat", shader: &sh_luoi, vs: "vs", bo_dem: &[Some(bo_cuc_vec3(0)), Some(bo_cuc_vec3(1))], hinh: H::TriangleList, so_sanh: S::Less, ghi_sau: true, lech_sau: true }),
            ong_canh: ong(ThamSo { nhan: "canh", shader: &sh_duong, vs: "vs_canh", bo_dem: &[Some(bo_cuc_vec3(0))], hinh: H::LineList, so_sanh: S::LessEqual, ghi_sau: false, lech_sau: false }),
            ong_san: ong(ThamSo { nhan: "san", shader: &sh_duong, vs: "vs_mau", bo_dem: &duong_mau, hinh: H::LineList, so_sanh: S::Less, ghi_sau: true, lech_sau: false }),
            // đoạn xương: tắt kiểm độ sâu để luôn nhìn thấy xuyên qua da
            ong_doan: ong(ThamSo { nhan: "doan", shader: &sh_duong, vs: "vs_mau", bo_dem: &duong_mau, hinh: H::LineList, so_sanh: S::Always, ghi_sau: false, lech_sau: false }),
            chung,
            nhom,
            luoi: Luoi::default(),
            san: BoDuong::default(),
            doan: BoDuong::default(),
            hop_san: None,
            khung_day: false,
            nhap: Vec::new(),
        }
    }

    /// Đưa dữ liệu khung hình này lên GPU.
    pub fn cap_nhat(&mut self, tb: &ThietBi, k: &KhungHinh, may_quay: &MayQuay) {
        tb.hang.write_buffer(&self.chung, 0, bytemuck::cast_slice(&hang_chung(may_quay)));
        self.luoi.cap_nhat(&tb.may, &tb.hang, k);
        self.khung_day = k.khung_day;
        if self.hop_san != Some(k.hop) {
            self.san.ghi(&tb.may, &tb.hang, &luoi_san(k.hop));
            self.hop_san = Some(k.hop);
        }
        tu_doan(k.doan, &mut self.nhap);
        self.doan.ghi(&tb.may, &tb.hang, &self.nhap);
    }

    pub fn ve(&self, luot: &mut wgpu::RenderPass<'_>) {
        luot.set_bind_group(0, &self.nhom, &[]);
        luot.set_pipeline(&self.ong_san);
        self.san.ve(luot);
        luot.set_pipeline(&self.ong_mat);
        self.luoi.ve_mat(luot);
        if self.khung_day {
            luot.set_pipeline(&self.ong_canh);
            self.luoi.ve_canh(luot);
        }
        luot.set_pipeline(&self.ong_doan);
        self.doan.ve(luot);
    }
}
