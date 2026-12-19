//! Hàng điều hướng ở cột trái (thẻ và mục con của Dáng người): một ô bấm được, nền theo trạng thái chọn,
//! chữ bên trái, số/ghi chú bên phải, chấm cam nếu có thanh đã chỉnh. Chữ hiện cho kịch bản qua AccessKit (nút).
use egui::{pos2, vec2, Align2, Color32, Response, Sense, TextStyle, Ui, WidgetInfo};

const CAO: f32 = 30.0;
const HO_PHACH: Color32 = Color32::from_rgb(242, 168, 55);

/// Một hàng cao `CAO`, rộng hết chỗ trống; `thut` = lề trái thêm (mục con thụt vào).
pub fn hang_nav(ui: &mut Ui, chu: &str, phu: &str, chon: bool, cham: bool, thut: f32) -> Response {
    let (o, r) = ui.allocate_exact_size(vec2(ui.available_width(), CAO), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, chu));
    let vs = ui.visuals();
    let nen = if chon { Some(vs.selection.bg_fill) } else if r.hovered() { Some(vs.widgets.hovered.weak_bg_fill) } else { None };
    let (mau, mau_phu) = (if chon { vs.strong_text_color() } else { vs.text_color() }, vs.weak_text_color());
    let (p, phong) = (ui.painter(), TextStyle::Body.resolve(ui.style()));
    if let Some(n) = nen {
        p.rect_filled(o, 4.0, n);
    }
    p.text(pos2(o.left() + 8.0 + thut, o.center().y), Align2::LEFT_CENTER, chu, phong.clone(), mau);
    let g = p.layout_no_wrap(phu.to_owned(), phong.clone(), mau_phu);
    p.galley(pos2(o.right() - 8.0 - g.size().x, o.center().y - g.size().y * 0.5), g.clone(), mau_phu);
    if cham {
        p.circle_filled(pos2(o.right() - 16.0 - g.size().x, o.center().y), 3.5, HO_PHACH);
    }
    r
}
