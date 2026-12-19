//! Cửa sổ winit + vòng sự kiện: chuyển chuột cho egui trước, phần egui không dùng mới tới máy quay.

use super::thiet_bi::ThietBi;
use super::vong::Vong;
use crate::kieu::UngDung;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

#[derive(Clone, Copy, PartialEq)]
enum Keo {
    Xoay,
    Doi,
}

struct TrinhXuLy {
    cho: Option<Box<dyn UngDung>>,
    vong: Option<Vong>,
    loi: Option<String>,
    /// Đang kéo gì (và bằng nút nào) — chỉ bắt đầu khi egui không nhận cú bấm.
    keo: Option<(Keo, MouseButton)>,
    chuot: Option<(f64, f64)>,
}

impl TrinhXuLy {
    fn mo(&mut self, vl: &ActiveEventLoop) -> Result<(), String> {
        let Some(ung_dung) = self.cho.take() else {
            return Ok(());
        };
        let tieu_de = ung_dung.tieu_de();
        let c = super::tat_dinh::cau_hinh();
        let mut thuoc_tinh = Window::default_attributes().with_title(tieu_de.clone()).with_visible(!c.an_cua_so);
        thuoc_tinh = match c.co {
            // cỡ theo điểm ảnh VẬT LÝ, khoá đổi cỡ để ảnh chụp đúng W×H bất kể tỉ lệ DPI
            Some((w, h)) => thuoc_tinh.with_inner_size(winit::dpi::PhysicalSize::new(w, h)).with_resizable(false),
            None => thuoc_tinh.with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0)),
        };
        let cua_so = Arc::new(vl.create_window(thuoc_tinh).map_err(|e| format!("không mở được cửa sổ: {e}"))?);
        let tb = ThietBi::moi(cua_so, vl.owned_display_handle())?;
        eprintln!("xuong-xem: dùng {}", tb.ten);
        if let Some((w, h)) = c.co.filter(|&co| co != tb.co()) {
            eprintln!("xuong-xem: CẢNH BÁO XUONG_XEM_CO={w}x{h} nhưng hệ điều hành cho cửa sổ {:?}", tb.co());
        }
        self.vong = Some(Vong::moi(tb, ung_dung, tieu_de));
        Ok(())
    }

    /// Vẽ một khung; hết giờ hoặc lỗi thì thoát vòng sự kiện.
    fn ve_khung(&mut self, vl: &ActiveEventLoop) {
        let Some(v) = self.vong.as_mut() else { return };
        if vl.exiting() {
            return;
        }
        match v.khung() {
            Ok(true) => {}
            Ok(false) => vl.exit(),
            Err(e) => {
                self.loi = Some(e);
                vl.exit();
            }
        }
    }

    fn chuot_bam(&mut self, trang_thai: ElementState, nut: MouseButton, egui_dung: bool) {
        match trang_thai {
            ElementState::Pressed if !egui_dung && self.keo.is_none() => {
                let kieu = match nut {
                    MouseButton::Left => Some(Keo::Xoay),
                    MouseButton::Right | MouseButton::Middle => Some(Keo::Doi),
                    _ => None,
                };
                self.keo = kieu.map(|k| (k, nut));
            }
            ElementState::Released if self.keo.is_some_and(|(_, n)| n == nut) => self.keo = None,
            _ => {}
        }
    }

    fn chuot_di(&mut self, x: f64, y: f64) {
        let truoc = self.chuot.replace((x, y));
        let (Some((x0, y0)), Some((keo, _)), Some(v)) = (truoc, self.keo, self.vong.as_mut()) else {
            return;
        };
        let (dx, dy) = ((x - x0) as f32, (y - y0) as f32);
        match keo {
            Keo::Xoay => v.may_quay.xoay(dx, dy),
            Keo::Doi => v.may_quay.doi(dx, dy, v.vung[3] as f32),
        }
    }
}

impl ApplicationHandler for TrinhXuLy {
    fn resumed(&mut self, vl: &ActiveEventLoop) {
        if let Err(e) = self.mo(vl) {
            self.loi = Some(e);
            vl.exit();
        }
    }

    fn window_event(&mut self, vl: &ActiveEventLoop, _id: WindowId, sk: WindowEvent) {
        let Some(v) = self.vong.as_mut() else {
            return;
        };
        let cua_so = v.tb.cua_so.clone();
        let egui_dung = v.gd.su_kien(&cua_so, &sk);
        match sk {
            WindowEvent::CloseRequested => vl.exit(),
            WindowEvent::Resized(co) => v.tb.doi_co(co.width, co.height),
            WindowEvent::RedrawRequested => self.ve_khung(vl),
            WindowEvent::MouseInput { state, button, .. } => self.chuot_bam(state, button, egui_dung),
            WindowEvent::CursorMoved { position, .. } => self.chuot_di(position.x, position.y),
            WindowEvent::CursorLeft { .. } => self.chuot = None,
            WindowEvent::Focused(false) => self.keo = None,
            WindowEvent::MouseWheel { delta, .. } if !egui_dung => {
                let nac = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                };
                v.may_quay.phong(nac);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, vl: &ActiveEventLoop) {
        if super::tat_dinh::cau_hinh().an_cua_so {
            // cửa sổ ẩn không nhận WM_PAINT chắc chắn → tự vẽ khung ở đây
            self.ve_khung(vl);
        } else if let Some(v) = &self.vong {
            v.tb.cua_so.request_redraw();
        }
    }
}

pub fn chay(ung_dung: Box<dyn UngDung>) -> Result<(), String> {
    let vong_lap = EventLoop::new().map_err(|e| format!("không khởi tạo được vòng sự kiện của cửa sổ: {e}"))?;
    vong_lap.set_control_flow(ControlFlow::Poll);
    let mut xu_ly = TrinhXuLy { cho: Some(ung_dung), vong: None, loi: None, keo: None, chuot: None };
    vong_lap.run_app(&mut xu_ly).map_err(|e| format!("vòng sự kiện dừng vì lỗi: {e}"))?;
    if let Some(v) = &xu_ly.vong {
        eprintln!("{}", v.tom_tat());
    }
    match xu_ly.loi {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
