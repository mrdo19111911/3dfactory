//! Phần "kết quả lần chạy cuối" của bảng Công cụ, kèm thẻ hỏi thay nhân vật (T-1) khi có lưới ra chờ quyết.
use super::{KetQuaCongCuXem, TheThayXem};
use crate::kieu::{Lenh, LenhXem};
use egui::accesskit::Role;
use egui::{Button, Checkbox, Label, RichText, ScrollArea, TextStyle, Ui, WidgetInfo};

/// Chữ trên nút / ô của thẻ (cũng là tên AccessKit).
pub const NUT_THAY: &str = "Thay nhân vật";
pub const NUT_GIU: &str = "Giữ nhân vật";
pub const O_SINH_XUONG: &str = "Sinh lại xương";
/// Dòng nhỏ dưới ô Sinh lại xương.
pub const DONG_SINH_XUONG: &str = "chép từ nhân vật trước khi chạy công cụ";

pub(super) fn ve(ui: &mut Ui, kq: &KetQuaCongCuXem, o: &mut Option<(String, bool)>, ra: &mut Vec<Lenh>) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("{} — {:.1} giây", kq.dung, kq.giay)).strong());
        if let Some(loi) = &kq.loi {
            ui.add(Label::new(RichText::new(loi).color(ui.visuals().warn_fg_color)).wrap());
            return;
        }
        if let Some(the) = &kq.the {
            ve_the(ui, the, o, ra);
        }
        for t in &kq.tep {
            ui.add(Label::new(RichText::new(t).text_style(TextStyle::Monospace)).selectable(true));
        }
        if !kq.van_ban.is_empty() {
            ScrollArea::vertical().id_salt("cong_cu_van_ban").max_height(200.0).show(ui, |ui| {
                ui.add(Label::new(RichText::new(&kq.van_ban).text_style(TextStyle::Monospace)).selectable(true));
            });
        }
    });
}

/// Thẻ "Kết quả": số liệu, chú thích, ô Sinh lại xương, nút Thay / Giữ nhân vật.
fn ve_the(ui: &mut Ui, the: &TheThayXem, o: &mut Option<(String, bool)>, ra: &mut Vec<Lenh>) {
    ui.label(RichText::new("Kết quả").strong());
    ui.add(Label::new(&the.so_lieu).wrap());
    for d in &the.chu_thich {
        ui.add(Label::new(RichText::new(d).small()).wrap());
    }
    let bat = !the.dang_thay;
    let mut sinh = false;
    if let Some(mac_dinh) = the.sinh_xuong {
        if o.as_ref().is_none_or(|(k, _)| k != &the.so_lieu) {
            *o = Some((the.so_lieu.clone(), mac_dinh));
        }
        let gia_tri = &mut o.as_mut().expect("vừa đặt").1;
        ui.add_enabled(bat, Checkbox::new(gia_tri, O_SINH_XUONG)); // tên AccessKit = chữ của ô
        ui.label(RichText::new(DONG_SINH_XUONG).small().weak());
        sinh = *gia_tri;
    }
    ui.horizontal(|ui| {
        let thay = ui.add_enabled(bat, Button::new(NUT_THAY));
        thay.widget_info(|| WidgetInfo::labeled(Role::Button, bat, NUT_THAY));
        if thay.clicked() {
            ra.push(Lenh::Xem(LenhXem::ThayNhanVat { sinh_xuong: sinh }));
        }
        let giu = ui.add_enabled(bat, Button::new(NUT_GIU));
        giu.widget_info(|| WidgetInfo::labeled(Role::Button, bat, NUT_GIU));
        if giu.clicked() {
            ra.push(Lenh::Xem(LenhXem::GiuNhanVat));
        }
    });
    if the.dang_thay {
        ui.label("Đang dựng nhân vật mới…");
    }
}
