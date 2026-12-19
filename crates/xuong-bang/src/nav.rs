//! Hàng điều hướng ở cột trái (thẻ và mục con của Dáng người): một ô bấm được, nền theo trạng thái chọn,
//! chữ bên trái, số/ghi chú bên phải, chấm cam nếu có thanh đã chỉnh. Chữ hiện cho kịch bản qua AccessKit (nút).
use egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Response, Sense, TextStyle, Ui, WidgetInfo};

const CAO: f32 = 30.0;
pub const HO_PHACH: Color32 = Color32::from_rgb(242, 168, 55);
/// Chữ thường / chữ phụ (số, ghi chú) trên nền tối của bảng (27,27,27): tương phản ≥ 4,5 (xem `thu` dưới).
pub const CHU: Color32 = Color32::from_rgb(222, 226, 232);
pub const CHU_PHU: Color32 = Color32::from_rgb(176, 182, 192);
/// Chữ phụ trên nền hàng đang chọn (xanh đậm của `selection.bg_fill`).
const CHU_PHU_CHON: Color32 = Color32::from_rgb(232, 240, 248);

/// Chấm "đã chỉnh": hình vuông bo tròn 8×8 đặt đúng ô điểm ảnh → luôn tròn đủ, kể cả khi vẽ không khử răng cưa.
pub fn cham_cam(p: &Painter, tam: Pos2) -> Pos2 {
    let t = pos2(tam.x.round(), tam.y.round());
    p.rect_filled(Rect::from_center_size(t, vec2(8.0, 8.0)), 4.0, HO_PHACH);
    t
}

/// Một hàng cao `CAO`, rộng hết chỗ trống; `thut` = lề trái thêm (mục con thụt vào).
pub fn hang_nav(ui: &mut Ui, chu: &str, phu: &str, chon: bool, cham: bool, thut: f32) -> Response {
    let (o, r) = ui.allocate_exact_size(vec2(ui.available_width(), CAO), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, chu));
    let vs = ui.visuals();
    let nen = if chon { Some(vs.selection.bg_fill) } else if r.hovered() { Some(vs.widgets.hovered.weak_bg_fill) } else { None };
    let (mau, mau_phu) = if chon { (Color32::WHITE, CHU_PHU_CHON) } else { (CHU, CHU_PHU) };
    let (p, phong) = (ui.painter(), TextStyle::Body.resolve(ui.style()));
    if let Some(n) = nen {
        p.rect_filled(o, 4.0, n);
    }
    p.text(pos2(o.left() + 8.0 + thut, o.center().y), Align2::LEFT_CENTER, chu, phong.clone(), mau);
    let g = p.layout_no_wrap(phu.to_owned(), phong.clone(), mau_phu);
    p.galley(pos2(o.right() - 8.0 - g.size().x, o.center().y - g.size().y * 0.5), g.clone(), mau_phu);
    if cham {
        cham_cam(p, pos2(o.right() - 16.0 - g.size().x, o.center().y));
    }
    r
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Độ chói tương đối (WCAG) của màu sRGB.
    fn choi(c: Color32) -> f32 {
        let k = |v: u8| {
            let x = v as f32 / 255.0;
            if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * k(c.r()) + 0.7152 * k(c.g()) + 0.0722 * k(c.b())
    }

    fn tuong_phan(a: Color32, b: Color32) -> f32 {
        let (x, y) = (choi(a), choi(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn chu_du_tuong_phan() {
        let nen = egui::Visuals::dark().panel_fill;
        let chon = egui::Visuals::dark().selection.bg_fill;
        for (ten, a, b) in [("chữ", CHU, nen), ("chữ phụ", CHU_PHU, nen), ("chữ chọn", Color32::WHITE, chon), ("phụ chọn", CHU_PHU_CHON, chon)] {
            let t = tuong_phan(a, b);
            assert!(t >= 4.5, "{ten}: {t:.2}:1");
        }
    }
}
