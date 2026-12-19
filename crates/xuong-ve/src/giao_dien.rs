//! Ghép egui: nhận sự kiện cửa sổ, chạy `UngDung::giao_dien`, vẽ đè lên cảnh 3D.

use crate::do_khung;
use crate::man_hinh::ManHinh;
use crate::thiet_bi::Gpu;
use crate::kieu::UngDung;
use winit::window::Window;

pub struct GiaoDien {
    pub ctx: egui::Context,
    trang_thai: egui_winit::State,
    bo_ve: egui_wgpu::Renderer,
    viec: Vec<egui::ClippedPrimitive>,
    man: egui_wgpu::ScreenDescriptor,
    /// Ảnh egui báo bỏ ở khung trước, giải phóng đầu khung sau (sau khi đã vẽ xong).
    can_bo: Vec<egui::TextureId>,
    /// Phần cửa sổ còn trống sau các bảng egui (điểm egui) — chỗ để vẽ cảnh 3D.
    vung: egui::Rect,
}

/// Đổi vùng theo điểm egui sang (x, y, rộng, cao) điểm ảnh vật lý, kẹp trong khung `rong × cao`.
/// Vùng hỏng hoặc rỗng thì lấy cả khung.
pub fn vung_px(r: egui::Rect, ppp: f32, rong: u32, cao: u32) -> [u32; 4] {
    let (rong, cao) = (rong.max(1), cao.max(1));
    let ca = [0, 0, rong, cao];
    if !(r.is_finite() && ppp.is_finite() && ppp > 0.0) {
        return ca;
    }
    let kep = |v: f32, lon: u32| (v * ppp).round().clamp(0.0, lon as f32) as u32;
    let (x0, y0, x1, y1) = (kep(r.min.x, rong), kep(r.min.y, cao), kep(r.max.x, rong), kep(r.max.y, cao));
    if x1 <= x0 || y1 <= y0 {
        return ca;
    }
    [x0, y0, x1 - x0, y1 - y0]
}

impl GiaoDien {
    pub fn moi(gpu: &Gpu, mh: &ManHinh) -> Self {
        let ctx = egui::Context::default();
        // egui 0.38 không kèm phông: nạp phông hệ thống có dấu tiếng Việt (không có thì chữ không hiện)
        if !crate::phong::cai_phong_chu(&ctx) {
            eprintln!("xuong-ve: CẢNH BÁO không tìm thấy phông chữ (đặt XUONG_PHONG=<file .ttf>) — chữ trên bảng sẽ trống");
        }
        let canh_lon = gpu.may.limits().max_texture_dimension_2d as usize;
        let trang_thai = egui_winit::State::new(ctx.clone(), egui::ViewportId::ROOT, &*mh.cua_so, Some(mh.cua_so.scale_factor() as f32), None, Some(canh_lon));
        let bo_ve = egui_wgpu::Renderer::new(&gpu.may, mh.kieu(), egui_wgpu::RendererOptions::default());
        let man = egui_wgpu::ScreenDescriptor { size_in_pixels: [1, 1], pixels_per_point: 1.0 };
        GiaoDien { ctx, trang_thai, bo_ve, viec: Vec::new(), man, can_bo: Vec::new(), vung: egui::Rect::NOTHING }
    }

    /// Đưa sự kiện cho egui. Trả true nếu egui đã dùng nó (không được chuyển tiếp cho máy quay).
    pub fn su_kien(&mut self, cua_so: &Window, sk: &winit::event::WindowEvent) -> bool {
        self.trang_thai.on_window_event(cua_so, sk).consumed
    }

    /// Chạy một lượt egui (gọi `giao_dien` của ứng dụng, trừ khi `an_bang`) và đưa lưới giao diện lên GPU.
    pub fn chay(&mut self, gpu: &Gpu, mh: &ManHinh, ung_dung: &mut dyn UngDung, lenh: &mut wgpu::CommandEncoder, an_bang: bool) -> Vec<wgpu::CommandBuffer> {
        for id in self.can_bo.drain(..) {
            self.bo_ve.free_texture(&id);
        }
        let vao = self.trang_thai.take_egui_input(&mh.cua_so);
        self.ctx.begin_pass(vao);
        if !an_bang {
            let t0 = std::time::Instant::now();
            ung_dung.giao_dien(&self.ctx);
            do_khung::cong(do_khung::GIAO_DIEN, t0);
        }
        // các bảng đã chiếm chỗ của Ui gốc → phần còn lại là vùng nhìn 3D
        self.vung = self.ctx.root_ui(|ui| ui.available_rect_before_wrap());
        let mut ra = self.ctx.end_pass();
        self.trang_thai.handle_platform_output(&mh.cua_so, ra.platform_output);
        self.viec = self.ctx.tessellate(ra.shapes, ra.pixels_per_point);
        for (id, cac_thay) in &ra.textures_delta.set {
            for thay in cac_thay {
                self.bo_ve.update_texture(&gpu.may, &gpu.hang, *id, thay);
            }
        }
        self.can_bo = ra.textures_delta.free.iter().copied().collect();
        ra.textures_delta.clear(); // báo epaint là đã xử lý xong (không thì nó báo lỗi lúc huỷ)
        let (rong, cao) = mh.co();
        self.man = egui_wgpu::ScreenDescriptor { size_in_pixels: [rong, cao], pixels_per_point: ra.pixels_per_point };
        self.bo_ve.update_buffers(&gpu.may, &gpu.hang, lenh, &self.viec, &self.man)
    }

    /// Vùng nhìn 3D của lượt `chay` gần nhất: (x, y, rộng, cao) điểm ảnh vật lý trong khung `rong × cao`.
    pub fn vung_3d(&self, rong: u32, cao: u32) -> [u32; 4] {
        vung_px(self.vung, self.man.pixels_per_point, rong, cao)
    }

    /// Vẽ giao diện của lượt `chay` gần nhất (gọi được nhiều lần: màn hình và ảnh chụp).
    pub fn ve(&self, luot: &mut wgpu::RenderPass<'static>) {
        self.bo_ve.render(luot, &self.viec, &self.man);
    }
}

#[cfg(test)]
mod thu {
    use super::vung_px;
    use egui::{pos2, Rect};

    #[test]
    fn vung_tru_bang_trai_theo_ti_le_diem() {
        // bảng trái 300 điểm, màn 1,5 điểm ảnh mỗi điểm: cửa sổ 1920×1200 điểm ảnh
        let r = Rect::from_min_max(pos2(300.0, 0.0), pos2(1280.0, 800.0));
        assert_eq!(vung_px(r, 1.5, 1920, 1200), [450, 0, 1470, 1200]);
    }

    #[test]
    fn vung_hong_hoac_rong_thi_lay_ca_khung() {
        assert_eq!(vung_px(Rect::NOTHING, 1.0, 800, 600), [0, 0, 800, 600]);
        assert_eq!(vung_px(Rect::from_min_max(pos2(900.0, 0.0), pos2(1000.0, 600.0)), 1.0, 800, 600), [0, 0, 800, 600]);
        assert_eq!(vung_px(Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 10.0)), f32::NAN, 0, 0), [0, 0, 1, 1]);
        // tràn ra ngoài thì kẹp lại
        assert_eq!(vung_px(Rect::from_min_max(pos2(-5.0, -5.0), pos2(900.0, 700.0)), 1.0, 800, 600), [0, 0, 800, 600]);
    }
}
