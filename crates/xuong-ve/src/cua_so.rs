//! Cửa sổ winit 0.30 + vòng sự kiện (XEM-1.4, chuyển từ `xuong-xem/src/ve/cua_so.rs`): sự kiện cho egui trước,
//! phần egui không dùng mới tới `UngDung::chuot` / máy quay (`chuot.rs`). Mỗi khung xem `vong.rs`.

use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::chuot::Chuot;
use crate::kieu::UngDung;
use crate::man_hinh::ManHinh;
use crate::tat_dinh::cau_hinh;
use crate::vong::Vong;

struct TrinhXuLy {
    cho: Option<Box<dyn UngDung>>,
    vong: Option<Vong>,
    loi: Option<String>,
    chuot: Chuot,
}

impl TrinhXuLy {
    fn mo(&mut self, vl: &ActiveEventLoop) -> Result<(), String> {
        let Some(ung_dung) = self.cho.take() else {
            return Ok(());
        };
        let tieu_de = ung_dung.tieu_de();
        let bieu_tuong = ung_dung.bieu_tuong().and_then(|(d, w, h)| winit::window::Icon::from_rgba(d, w, h).ok());
        eprintln!("xuong-ve: biểu tượng cửa sổ: {}", if bieu_tuong.is_some() { "có" } else { "không" });
        let c = cau_hinh();
        let mut thuoc_tinh = Window::default_attributes().with_title(tieu_de.clone()).with_visible(!c.an_cua_so).with_window_icon(bieu_tuong.clone());
        thuoc_tinh = match c.co {
            // cỡ theo điểm ảnh VẬT LÝ, khoá đổi cỡ để ảnh chụp đúng W×H bất kể tỉ lệ DPI
            Some((w, h)) => thuoc_tinh.with_inner_size(winit::dpi::PhysicalSize::new(w, h)).with_resizable(false),
            None => thuoc_tinh.with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0)),
        };
        #[cfg(windows)]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            thuoc_tinh = thuoc_tinh.with_taskbar_icon(bieu_tuong);
        }
        #[cfg(windows)]
        if ngoai_man_hinh() {
            // kiểm đường cửa sổ THẬT (hiện, mặt vẽ thật, present thật) mà không lộ lên màn hình, không giành tiêu điểm
            use winit::platform::windows::WindowAttributesExtWindows;
            thuoc_tinh = thuoc_tinh.with_position(winit::dpi::PhysicalPosition::new(-32000, -32000)).with_active(false).with_skip_taskbar(true);
        }
        let cua_so = Arc::new(vl.create_window(thuoc_tinh).map_err(|e| format!("không mở được cửa sổ: {e}"))?);
        let (mh, gpu) = ManHinh::moi(cua_so, vl.owned_display_handle())?;
        eprintln!("xuong-ve: dùng {}", gpu.ten);
        if let Some((w, h)) = c.co.filter(|&co| co != mh.co()) {
            eprintln!("xuong-ve: CẢNH BÁO XUONG_XEM_CO={w}x{h} nhưng hệ điều hành cho cửa sổ {:?}", mh.co());
        }
        self.vong = Some(Vong::moi(mh, gpu, ung_dung, tieu_de));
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
        let cua_so = v.mh.cua_so.clone();
        let egui_dung = v.gd.su_kien(&cua_so, &sk);
        match sk {
            WindowEvent::CloseRequested => vl.exit(),
            WindowEvent::Resized(co) => v.mh.doi_co(&v.gpu.may, co.width, co.height),
            WindowEvent::RedrawRequested => self.ve_khung(vl),
            WindowEvent::MouseInput { state, button, .. } => self.chuot.bam(v, state, button, egui_dung),
            WindowEvent::CursorMoved { position, .. } => self.chuot.di(v, position.x, position.y),
            WindowEvent::CursorLeft { .. } => self.chuot.roi_cua_so(),
            WindowEvent::Focused(false) => self.chuot.mat_tieu_diem(),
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
        if cau_hinh().an_cua_so {
            // cửa sổ ẩn không nhận WM_PAINT chắc chắn → tự vẽ khung ở đây
            self.ve_khung(vl);
        } else if let Some(v) = &self.vong {
            v.mh.cua_so.request_redraw();
        }
    }
}

/// `XUONG_XEM_NGOAI_MAN_HINH=1` (chỉ Windows): cửa sổ thật đặt ở (-32000,-32000), không kích hoạt, không lên thanh tác vụ.
pub fn ngoai_man_hinh() -> bool {
    cfg!(windows) && std::env::var("XUONG_XEM_NGOAI_MAN_HINH").is_ok_and(|s| crate::tat_dinh::phan_tich_co_bat(&s))
}

/// Mở cửa sổ và chạy tới khi người dùng đóng (hoặc hết hẹn `XUONG_XEM_THOAT_SAU`).
/// Mỗi khung: `giao_dien` → `khung` → vẽ `Canh`. Phải gọi từ LUỒNG CHÍNH (winit đòi); gọi từ luồng khác
/// (ví dụ trong `cargo test`) → trả Err, không mở cửa sổ.
pub fn chay(u: Box<dyn UngDung>) -> Result<(), String> {
    if std::thread::current().name() != Some("main") {
        return Err("xuong_ve::chay phải gọi từ luồng chính (winit đòi; XEM-1.4) — bỏ qua, không mở cửa sổ".into());
    }
    let vong_lap = EventLoop::new().map_err(|e| format!("không khởi tạo được vòng sự kiện của cửa sổ: {e}"))?;
    vong_lap.set_control_flow(ControlFlow::Poll);
    let mut xu_ly = TrinhXuLy { cho: Some(u), vong: None, loi: None, chuot: Chuot::default() };
    vong_lap.run_app(&mut xu_ly).map_err(|e| format!("vòng sự kiện dừng vì lỗi: {e}"))?;
    if let Some(v) = &xu_ly.vong {
        eprintln!("{}", v.tom_tat());
    }
    match xu_ly.loi {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
