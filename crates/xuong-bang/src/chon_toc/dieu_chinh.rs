//! Mục "Điều chỉnh" của bảng Tóc (P-5): thanh "Chân tóc" + "Đặt lại chân tóc" rồi hàng "Màu tóc". Mục con đóng / mở dùng
//! `CollapsingHeader` như các bảng khác; trạng thái mở chỉ là trạng thái giao diện (không phát lệnh).
use super::BangChonToc;
use crate::kieu::{Lenh, NgoaiHinh, XemChonToc, TOC_NANG_KHOANG};
use crate::ngoai_hinh::{OMau, TOC_MAC_DINH};
use crate::thanh_keo::{hang_thanh, DangSo};
use egui::color_picker::{color_picker_color32, Alpha};
use egui::{vec2, Button, CollapsingHeader, Color32, Id, Popup, PopupCloseBehavior, Rgba, Sense, Ui, WidgetInfo};

/// Chú thích khi rê chuột lên thanh "Chân tóc".
pub const GOI_Y_CHAN_TOC: &str = "0 = mặc định: chân tóc cao hơn lông mày 5 cm";

fn sang_32(c: [f32; 3]) -> Color32 {
    Color32::from(Rgba::from_rgb(c[0], c[1], c[2]))
}

impl BangChonToc {
    /// Mục "Điều chỉnh" (mở mặc định): "Chân tóc" rồi, nếu có `mau`, hàng "Màu tóc".
    pub fn ve_dieu_chinh(&mut self, ui: &mut Ui, xem: &XemChonToc, mau: Option<(&NgoaiHinh, &[OMau])>, ra: &mut Vec<Lenh>) {
        CollapsingHeader::new("Điều chỉnh").id_salt("toc_dieu_chinh").default_open(true).show(ui, |ui| {
            self.ve_nang(ui, xem, ra);
            if let Some((n, san)) = mau {
                self.ve_mau(ui, n, san, ra);
            }
        });
    }

    /// Thanh "Chân tóc" (mờ khi không đội tóc) + nút "Đặt lại chân tóc" về 0.
    pub(super) fn ve_nang(&mut self, ui: &mut Ui, xem: &XemChonToc, ra: &mut Vec<Lenh>) {
        self.keo_nang.dau_khung();
        let v = xem.nang_mm;
        ui.add_enabled_ui(xem.dang_chon.is_some(), |ui| {
            let r = hang_thanh(ui, Id::unique("nang_toc"), "Chân tóc", v, TOC_NANG_KHOANG, v != 0.0, DangSo::MM_DAU);
            ui.interact(r.o_ten, Id::unique("nang_toc_goi_y"), Sense::hover()).on_hover_text(GOI_Y_CHAN_TOC).on_disabled_hover_text(GOI_Y_CHAN_TOC);
            let nhan = ui.input(|i| i.pointer.primary_down());
            if r.giu || (nhan && self.keo_nang.dang_keo()) {
                self.keo_nang.giu();
            }
            // bước 1 mm; + 0.0 để -0 thành 0
            if let Some(moi) = r.moi.map(|m| m.round() + 0.0).filter(|m| *m != v) {
                self.keo_nang.doi(nhan, Lenh::DatNangToc { cu: v, moi }, ra);
            }
            if ui.add_enabled(v != 0.0, Button::new("Đặt lại chân tóc").small()).clicked() {
                ra.push(Lenh::DatNangToc { cu: v, moi: 0.0 });
            }
        });
        self.keo_nang.cuoi_khung(ra);
    }

    /// Hàng ô màu tóc (màu gốc, các ô `san` (gói `mau/toc`), "Tự chọn…": thanh R G B + mã hex + ô HSV) và thanh đậm nhạt ngay dưới.
    pub fn ve_mau(&mut self, ui: &mut Ui, n: &NgoaiHinh, san: &[OMau], ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        let (mut m, mut giu_rgb) = (*n, false);
        ui.add_space(6.0);
        ui.label("Màu tóc");
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(m.mau_toc.is_none(), "Màu gốc").clicked() {
                m.mau_toc = None;
            }
            for (ten, c) in san {
                let c = *c;
                let mut b = Button::new("").fill(sang_32(c)).min_size(vec2(30.0, 24.0));
                if n.mau_toc == Some(c) {
                    b = b.stroke(egui::Stroke::new(2.5, ui.visuals().selection.stroke.color));
                }
                let r = ui.add(b);
                r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Màu tóc: {ten}")));
                if r.on_hover_text(ten.as_str()).clicked() {
                    m.mau_toc = Some(c);
                }
            }
            let r = ui.button("Tự chọn…");
            Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                let kq = crate::mau_rgb::ve(ui, Id::unique("rgb_toc"), n.mau_toc.unwrap_or(TOC_MAC_DINH), false);
                giu_rgb = kq.giu;
                m.mau_toc = kq.moi.or(m.mau_toc);
                let c = sang_32(n.mau_toc.unwrap_or(TOC_MAC_DINH));
                let mut t = c;
                if color_picker_color32(ui, &mut t, Alpha::Opaque) && t != c {
                    let t = Rgba::from(t);
                    m.mau_toc = Some([t.r(), t.g(), t.b()]);
                }
            });
        });
        let r = hang_thanh(ui, Id::unique("muc_toc"), "Đậm nhạt", m.muc.toc, 0.0..=1.0, m.muc.toc != 0.5, DangSo::HAI_SO);
        m.muc.toc = r.moi.unwrap_or(m.muc.toc);
        let nhan = ui.input(|i| i.pointer.primary_down());
        if r.giu || giu_rgb || (nhan && self.keo.dang_keo()) {
            self.keo.giu();
        }
        if m != *n {
            self.keo.doi(nhan, Lenh::DatNgoaiHinh(m), ra);
        }
        self.keo.cuoi_khung(ra);
    }
}
