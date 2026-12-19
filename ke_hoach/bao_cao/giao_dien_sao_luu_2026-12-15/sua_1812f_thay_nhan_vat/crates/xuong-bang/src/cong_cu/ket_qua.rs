//! Phần "kết quả lần chạy cuối" của bảng Công cụ.
use super::KetQuaCongCuXem;
use egui::{Label, RichText, ScrollArea, TextStyle, Ui};

pub(super) fn ve(ui: &mut Ui, kq: &KetQuaCongCuXem) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("{} — {:.1} giây", kq.dung, kq.giay)).strong());
        if let Some(loi) = &kq.loi {
            ui.add(Label::new(RichText::new(loi).color(ui.visuals().warn_fg_color)).wrap());
            return;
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
