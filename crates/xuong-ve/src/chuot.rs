//! Chuột trong cửa sổ: phần egui không dùng → hỏi `UngDung::chuot` trước (kèm `Tia` qua con trỏ); ứng dụng
//! không nhận thì kéo trái = xoay, phải/giữa = dời máy quay. Cú bấm ứng dụng đã nhận thì các sự kiện `Keo`/`Tha`
//! tiếp theo của nút đó cũng đi tới ứng dụng (máy quay đứng yên).

use winit::event::{ElementState, MouseButton};

use crate::chon::tia;
use crate::kieu::{LoaiChuot, NutChuot, SuKienChuot, Vec2};
use crate::vong::Vong;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Keo {
    Xoay,
    Doi,
    UngDung(NutChuot),
}

#[derive(Default)]
pub struct Chuot {
    /// Đang kéo gì (và bằng nút nào) — chỉ bắt đầu khi egui không nhận cú bấm.
    keo: Option<(Keo, MouseButton)>,
    vi_tri: Option<(f64, f64)>,
}

fn nut(b: MouseButton) -> Option<NutChuot> {
    match b {
        MouseButton::Left => Some(NutChuot::Trai),
        MouseButton::Right => Some(NutChuot::Phai),
        MouseButton::Middle => Some(NutChuot::Giua),
        _ => None,
    }
}

/// Điểm `px` có nằm trong vùng [x, y, rộng, cao] không.
pub fn trong_vung(px: Vec2, vung: [u32; 4]) -> bool {
    let [x, y, w, h] = vung.map(|v| v as f32);
    px.x >= x && px.y >= y && px.x < x + w && px.y < y + h
}

/// Gửi một sự kiện cho ứng dụng. Trả true nếu ứng dụng nhận.
fn gui(v: &mut Vong, px: Vec2, loai: LoaiChuot, n: NutChuot) -> bool {
    let t = tia(&v.may_quay, px, v.vung);
    let sk = SuKienChuot { loai, nut: n, px, vung: v.vung, may: v.may_quay.clone() };
    v.ung_dung.chuot(t, sk)
}

impl Chuot {
    fn px(&self) -> Option<Vec2> {
        self.vi_tri.map(|(x, y)| Vec2::new(x as f32, y as f32))
    }

    pub fn bam(&mut self, v: &mut Vong, trang_thai: ElementState, b: MouseButton, egui_dung: bool) {
        match trang_thai {
            ElementState::Pressed if !egui_dung && self.keo.is_none() => {
                let Some(n) = nut(b) else { return };
                let ung_dung_nhan = self.px().filter(|&p| trong_vung(p, v.vung)).is_some_and(|p| gui(v, p, LoaiChuot::Nhan, n));
                let kieu = match (ung_dung_nhan, n) {
                    (true, _) => Keo::UngDung(n),
                    (false, NutChuot::Trai) => Keo::Xoay,
                    (false, _) => Keo::Doi,
                };
                self.keo = Some((kieu, b));
            }
            ElementState::Released if self.keo.is_some_and(|(_, n)| n == b) => {
                if let (Some((Keo::UngDung(n), _)), Some(p)) = (self.keo, self.px()) {
                    gui(v, p, LoaiChuot::Tha, n);
                }
                self.keo = None;
            }
            _ => {}
        }
    }

    pub fn di(&mut self, v: &mut Vong, x: f64, y: f64) {
        let truoc = self.vi_tri.replace((x, y));
        let (Some((x0, y0)), Some((keo, _))) = (truoc, self.keo) else {
            return;
        };
        let (dx, dy) = ((x - x0) as f32, (y - y0) as f32);
        match keo {
            Keo::Xoay => v.may_quay.xoay(dx, dy),
            Keo::Doi => v.may_quay.doi(dx, dy, v.vung[3] as f32),
            Keo::UngDung(n) => {
                gui(v, Vec2::new(x as f32, y as f32), LoaiChuot::Keo, n);
            }
        }
    }

    pub fn roi_cua_so(&mut self) {
        self.vi_tri = None;
    }

    pub fn mat_tieu_diem(&mut self) {
        self.keo = None;
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn diem_trong_vung_3d() {
        let vung = [300, 0, 500, 400];
        assert!(trong_vung(Vec2::new(300.0, 0.0), vung));
        assert!(trong_vung(Vec2::new(799.5, 399.5), vung));
        assert!(!trong_vung(Vec2::new(299.0, 10.0), vung), "trên bảng egui");
        assert!(!trong_vung(Vec2::new(800.0, 10.0), vung));
    }
}
