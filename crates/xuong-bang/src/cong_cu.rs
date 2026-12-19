//! Bảng "Công cụ" (chặng C2): liệt kê các lệnh plugin nhận một lưới, ô gõ tham số, nút Chạy / Huỷ, kết quả lần chạy cuối.
//! Bảng chỉ đọc `XemCongCu` và phát `LenhXem::ChayCongCu` / `LenhXem::HuyCongCu`; thẻ kết quả lưới phát
//! `ThayNhanVat` / `GiuNhanVat` (`GIAO_DIEN_THAY_NHAN_VAT.md` T-1: hỏi rồi mới thay).
mod ket_qua;
pub use ket_qua::{DONG_SINH_XUONG, NUT_GIU, NUT_THAY, O_SINH_XUONG};
use crate::kieu::{Bang, Lenh, LenhXem};
use egui::{Button, RichText, ScrollArea, TextEdit, Ui, WidgetInfo};
use std::collections::HashMap;

/// Một lệnh công cụ chạy được.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CongCuXem {
    /// "plugin.lenh".
    pub dung: String,
    pub mo_ta: String,
    /// (tên, mặc định); mặc định "" = bắt buộc gõ.
    pub tham_so: Vec<(String, String)>,
    /// Kết quả là lưới (hỏi trước khi thay nhân vật đang xem).
    pub ra_luoi: bool,
}

/// Kết quả lần chạy công cụ gần nhất.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaCongCuXem {
    pub dung: String,
    pub loi: Option<String>,
    /// Đường dẫn các tệp ra.
    pub tep: Vec<String>,
    pub van_ban: String,
    pub giay: f32,
    /// Có lưới ra chờ người dùng quyết thay hay giữ (`None` = không có gì để quyết).
    pub the: Option<TheThayXem>,
}

/// Thẻ "Kết quả" chờ quyết: số liệu, những gì sẽ mất nếu thay, ô Sinh lại xương, nút Thay / Giữ nhân vật.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TheThayXem {
    /// "<tên tệp>: N đỉnh, M tam giác, X xương".
    pub so_lieu: String,
    /// Các dòng chú thích (tính từ phép so nhân vật trước khi chạy với kết quả).
    pub chu_thich: Vec<String>,
    /// `None` = không hiện ô Sinh lại xương; `Some(b)` = hiện, mặc định `b`.
    pub sinh_xuong: Option<bool>,
    /// Đang dựng nhân vật mới (nút mờ).
    pub dang_thay: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemCongCu {
    pub ds: Vec<CongCuXem>,
    /// `dung` của lệnh đang chạy (`None` = rảnh).
    pub dang_chay: Option<String>,
    pub ket_qua: Option<KetQuaCongCuXem>,
}

/// Dòng gợi ý dưới nút Chạy của lệnh ra lưới.
pub const GOI_Y_RA_LUOI: &str = "Kết quả hiện ở đây; bạn chọn có thay nhân vật đang xem hay không.";

/// Chữ người dùng đã gõ, theo khoá (`dung`, tên tham số); giữ cả khi thẻ bị ẩn rồi hiện lại.
#[derive(Clone, Debug, Default)]
pub struct BangCongCu {
    chu: HashMap<(String, String), String>,
    /// Ô "Sinh lại xương" của thẻ đang hiện: (khoá thẻ = số liệu, đang bật). Thẻ khác ⇒ về mặc định của thẻ.
    o_sinh_xuong: Option<(String, bool)>,
}

impl BangCongCu {
    fn ve_lenh(&mut self, ui: &mut Ui, c: &CongCuXem, xem: &XemCongCu, ra: &mut Vec<Lenh>) {
        ui.push_id(&c.dung, |ui| {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&c.dung).strong());
                if !c.mo_ta.is_empty() {
                    ui.label(RichText::new(&c.mo_ta).small());
                }
                for (ten, mac_dinh) in &c.tham_so {
                    let chu = self.chu.entry((c.dung.clone(), ten.clone())).or_insert_with(|| mac_dinh.clone());
                    ui.horizontal(|ui| {
                        ui.label(ten);
                        let mut o = TextEdit::singleline(chu).desired_width(ui.available_width().clamp(60.0, 300.0));
                        if mac_dinh.is_empty() {
                            o = o.hint_text("(bắt buộc)");
                        }
                        let r = ui.add_enabled(xem.dang_chay.is_none(), o);
                        let nhan = format!("{} {ten}", c.dung);
                        ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(nhan));
                    });
                }
                self.ve_nut(ui, c, xem, ra);
            });
        });
    }

    fn ve_nut(&self, ui: &mut Ui, c: &CongCuXem, xem: &XemCongCu, ra: &mut Vec<Lenh>) {
        if xem.dang_chay.as_deref() == Some(c.dung.as_str()) {
            ui.horizontal(|ui| {
                ui.label("Đang chạy…");
                let huy = ui.button("Huỷ");
                huy.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Huỷ {}", c.dung)));
                if huy.clicked() {
                    ra.push(Lenh::Xem(LenhXem::HuyCongCu));
                }
            });
            return;
        }
        let gia_tri = |ten: &String| self.chu.get(&(c.dung.clone(), ten.clone())).cloned().unwrap_or_default();
        let du = c.tham_so.iter().all(|(t, m)| !m.is_empty() || !gia_tri(t).trim().is_empty());
        let bat = xem.dang_chay.is_none() && du;
        let nut = ui.add_enabled(bat, Button::new("Chạy"));
        nut.widget_info(|| WidgetInfo::labeled(egui::Role::Button, bat, format!("Chạy {}", c.dung)));
        if nut.clicked() {
            let tham_so = c.tham_so.iter().map(|(t, _)| (t.clone(), gia_tri(t))).collect();
            ra.push(Lenh::Xem(LenhXem::ChayCongCu { dung: c.dung.clone(), tham_so }));
        }
        if c.ra_luoi {
            ui.label(RichText::new(GOI_Y_RA_LUOI).small());
        }
    }
}

impl Bang for BangCongCu {
    type Xem = XemCongCu;

    fn ten(&self) -> &'static str {
        "cong_cu"
    }

    fn ve(&mut self, ui: &mut Ui, xem: &XemCongCu, ra: &mut Vec<Lenh>) {
        ScrollArea::vertical().id_salt("cong_cu_cuon").auto_shrink([false, true]).show(ui, |ui| {
            if let Some(kq) = &xem.ket_qua {
                ket_qua::ve(ui, kq, &mut self.o_sinh_xuong, ra);
            }
            if xem.ds.is_empty() {
                ui.label("Không tìm thấy công cụ nào (thư mục plugins).");
            }
            for c in &xem.ds {
                self.ve_lenh(ui, c, xem, ra);
            }
        });
    }
}
