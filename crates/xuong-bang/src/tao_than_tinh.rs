//! Bảng Dáng người khi nhân vật đang xem là lưới tĩnh (`GIAO_DIEN_THAY_NHAN_VAT.md` T-2, T-4): lời giải thích thay cho
//! "Không có thanh nào.", nút "Sinh lại xương" và "Quay lại nhân vật cũ".
use crate::kieu::{Lenh, LenhXem, LuoiTinhXem};
use egui::accesskit::Role;
use egui::{Button, Label, RichText, Ui, WidgetInfo};

pub const CHU_LUOI_TINH: &str =
    "Nhân vật này là một lưới tĩnh (kết quả công cụ hoặc tệp GLB) nên không có thanh dáng người và màu sắc.";
pub const NUT_SINH_XUONG: &str = "Sinh lại xương";
pub const KHONG_CO_GOC: &str = "Không có nhân vật gốc để chép xương.";
pub const NUT_QUAY_LAI: &str = "Quay lại nhân vật cũ";

pub fn ve(ui: &mut Ui, t: LuoiTinhXem, ra: &mut Vec<Lenh>) {
    ui.add(Label::new(RichText::new(CHU_LUOI_TINH).weak()).wrap());
    if let Some(bat) = t.sinh_xuong {
        nut(ui, NUT_SINH_XUONG, bat, LenhXem::SinhLaiXuong, ra);
        if !bat {
            ui.label(RichText::new(KHONG_CO_GOC).small().weak());
        }
    }
    if t.co_nhan_vat_cu {
        nut(ui, NUT_QUAY_LAI, true, LenhXem::QuayLaiNhanVatCu, ra);
    }
}

fn nut(ui: &mut Ui, chu: &str, bat: bool, lenh: LenhXem, ra: &mut Vec<Lenh>) {
    let r = ui.add_enabled(bat, Button::new(chu));
    r.widget_info(|| WidgetInfo::labeled(Role::Button, bat, chu));
    if r.clicked() {
        ra.push(Lenh::Xem(lenh));
    }
}
