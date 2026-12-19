//! Bảng Dòng thời gian (GD-3.5): thanh giờ có vạch chia, đầu đọc, khung khoá (hình thoi), vùng lặp (dải mờ),
//! phóng (nút +/−/Vừa, Ctrl+cuộn quanh chuột; cuộn để dời khi đã phóng).
//! Kéo/bấm trên thanh → `Lenh::DatGiay` (bắt về khung; cả lần kéo bọc `BatDauKeo … KetThucKeo`);
//! Space (khi không ô nào giữ bàn phím) hoặc nút Phát → `Lenh::Phat(!dang_phat)`; nút khoá trước/sau → `DatGiay`.
//! Độ phóng + đầu cửa sổ là trạng thái XEM riêng của bảng (không phát lệnh). Toán ở `thoi_gian.rs`.
//! Mọi số đầu vào (dai, giay, fps) đi qua `SoLieu::chuan_hoa` MỘT lần đầu khung; số vạch chia ≤ O(bề rộng).
use crate::kieu::{Bang, Lenh, XemDongThoiGian};
use crate::thanh_keo::TheoDoiKeo;
use crate::thoi_gian::{buoc_vach, khoa_sau, khoa_truoc, CuaSo, SoLieu};
use crate::vi_tri::ViTri;
use egui::{pos2, vec2, Align2, Color32, Event, Id, Key, Rect, Sense, Shape, Stroke, TextStyle, Ui};

/// Cao thanh giờ (điểm) và cao dải vạch chia ở trên.
const CAO: f32 = 44.0;
const CAO_VACH: f32 = 14.0;
/// Khoảng cách tối thiểu giữa hai vạch chia (điểm ảnh).
const PX_VACH: f32 = 60.0;

#[derive(Clone, Debug)]
pub struct BangDongThoiGian {
    /// Ô thanh giờ ở khung vừa rồi (để test kéo đúng chỗ).
    pub o_thanh: Rect,
    /// Ô các nút: "Phát", "Khoá trước", "Khoá sau", "Phóng to", "Thu nhỏ", "Vừa".
    pub vi_tri: ViTri,
    /// Cửa sổ đang nhìn (độ phóng + đầu).
    pub cua_so: CuaSo,
    keo: TheoDoiKeo,
    /// Giây vừa phát trong lần kéo hiện tại (không phát lại cùng giá trị mỗi khung).
    giay_cuoi: Option<f32>,
}

impl Default for BangDongThoiGian {
    fn default() -> Self {
        let (o_thanh, vi_tri, cua_so) = (Rect::NOTHING, ViTri::default(), CuaSo::default());
        BangDongThoiGian { o_thanh, vi_tri, cua_so, keo: TheoDoiKeo::default(), giay_cuoi: None }
    }
}

/// Có lần NHẤN Space TRẦN thật trong khung (bỏ qua sự kiện lặp phím khi giữ; Ctrl/Alt/Shift/Cmd+Space không tính).
fn nhan_space(i: &egui::InputState) -> bool {
    i.events.iter().any(|e| matches!(e, Event::Key { key: Key::Space, pressed: true, repeat: false, modifiers, .. } if modifiers.is_none()))
}

/// Một nút nhỏ có ghi vị trí; trả đã bấm chưa.
fn nut(ui: &mut Ui, vt: &mut ViTri, ten: &'static str, chu: &str, bat: bool) -> bool {
    let r = ui.add_enabled(bat, egui::Button::new(chu).small());
    vt.ghi(ten, r.rect);
    r.clicked()
}

impl BangDongThoiGian {
    /// Hàng nút: Phát/Dừng, khoá trước/sau, giờ, phóng.
    fn ve_nut(&mut self, ui: &mut Ui, xem: &XemDongThoiGian, s: SoLieu, ra: &mut Vec<Lenh>) {
        let co = s.co();
        let vt = &mut self.vi_tri;
        let cs = &mut self.cua_so;
        ui.horizontal_wrapped(|ui| {
            if nut(ui, vt, "Phát", if xem.dang_phat { "Dừng" } else { "Phát" }, co) {
                ra.push(Lenh::Phat(!xem.dang_phat));
            }
            let (truoc, sau) = (khoa_truoc(&xem.khoa, s.giay), khoa_sau(&xem.khoa, s.giay));
            if nut(ui, vt, "Khoá trước", "< khoá", co && truoc.is_some()) {
                ra.extend(truoc.map(|k| Lenh::DatGiay(k.clamp(0.0, s.dai))));
            }
            if nut(ui, vt, "Khoá sau", "khoá >", co && sau.is_some()) {
                ra.extend(sau.map(|k| Lenh::DatGiay(k.clamp(0.0, s.dai))));
            }
            let khung = (s.giay * s.fps).round() as i64;
            ui.label(format!("{:.2} / {:.2} s · khung {khung}", s.giay, s.dai));
            let neo = s.giay;
            if nut(ui, vt, "Thu nhỏ", "−", co && cs.phong > 1.0) {
                cs.phong_quanh(cs.phong * 0.5, neo, s.dai);
            }
            if nut(ui, vt, "Phóng to", "+", co) {
                cs.phong_quanh(cs.phong * 2.0, neo, s.dai);
            }
            if nut(ui, vt, "Vừa", "Vừa", co && cs.phong > 1.0) {
                *cs = CuaSo::default();
            }
        });
    }

    /// Chuột trên thanh: kéo/bấm → DatGiay; Ctrl+cuộn → phóng; cuộn → dời.
    fn chuot(&mut self, ui: &Ui, r: &egui::Response, xem: &XemDongThoiGian, s: SoLieu, ra: &mut Vec<Lenh>) {
        let o = self.o_thanh;
        let giu = r.is_pointer_button_down_on();
        if giu {
            self.keo.giu();
        }
        if let Some(p) = r.interact_pointer_pos() {
            let t = self.cua_so.giay_tai(p.x, o.left(), o.width(), s.dai, s.fps);
            if t != xem.giay && self.giay_cuoi != Some(t) {
                self.keo.doi(giu, Lenh::DatGiay(t), ra);
                self.giay_cuoi = Some(t);
            }
        }
        if !giu {
            self.giay_cuoi = None;
        }
        if !r.hovered() {
            return;
        }
        let (zoom, cuon) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta));
        if zoom != 1.0 {
            let x = r.hover_pos().map_or(o.center().x, |p| p.x);
            let neo = self.cua_so.dau + ((x - o.left()) / o.width()).clamp(0.0, 1.0) * self.cua_so.tam(s.dai);
            self.cua_so.phong_quanh(self.cua_so.phong * zoom, neo, s.dai);
        } else if self.cua_so.phong > 1.0 {
            let d = if cuon.x != 0.0 { cuon.x } else { cuon.y };
            if d != 0.0 {
                self.cua_so.dau -= d / o.width() * self.cua_so.tam(s.dai);
                self.cua_so.ep(s.dai);
            }
        }
    }

    /// Vẽ thanh: nền, vùng lặp, vạch chia + số, khung khoá, đầu đọc.
    fn ve_thanh(&self, ui: &Ui, xem: &XemDongThoiGian, s: SoLieu) {
        let o = self.o_thanh;
        if !ui.is_rect_visible(o) {
            return;
        }
        let vs = ui.visuals();
        let p = ui.painter_at(o);
        p.rect_filled(o, 3.0, vs.extreme_bg_color);
        let (cs, dai) = (self.cua_so, s.dai);
        if !s.co() {
            p.text(o.center(), Align2::CENTER_CENTER, "Chưa chọn clip", TextStyle::Small.resolve(ui.style()), vs.weak_text_color());
            return;
        }
        let x = |t: f32| cs.x_cua(t, o.left(), o.width(), dai);
        let ray = Rect::from_min_max(pos2(o.left(), o.top() + CAO_VACH), o.max);
        if let Some((a, b)) = xem.lap {
            let vung = Rect::from_x_y_ranges(x(a).max(o.left())..=x(b).min(o.right()), ray.y_range());
            if vung.width() > 0.0 {
                p.rect_filled(vung, 0.0, vs.selection.bg_fill.gamma_multiply(0.35));
            }
        }
        let (tam, phong_chu) = (cs.tam(dai), TextStyle::Small.resolve(ui.style()));
        let buoc = buoc_vach(tam, o.width(), PX_VACH);
        // Số vạch chặn theo bề rộng điểm ảnh (không theo `dai`): tránh vòng không dừng khi số rất lớn.
        let (k0, cuoi) = ((cs.dau / buoc).ceil(), cs.dau + tam + 1e-6);
        let so_vach = (o.width() / PX_VACH).max(0.0) as usize + 2;
        for k in 0..so_vach {
            let t = (k0 + k as f32) * buoc;
            if !(t <= cuoi) {
                break;
            }
            let xt = x(t);
            p.line_segment([pos2(xt, o.top() + CAO_VACH - 4.0), pos2(xt, o.bottom())], vs.widgets.noninteractive.bg_stroke);
            p.text(pos2(xt + 2.0, o.top()), Align2::LEFT_TOP, format!("{t:.2}"), phong_chu.clone(), vs.weak_text_color());
        }
        let y = ray.center().y;
        for &k in xem.khoa.iter().filter(|k| k.is_finite()) {
            let xk = x(k);
            if xk >= o.left() - 5.0 && xk <= o.right() + 5.0 {
                let d = 5.0;
                let thoi = vec![pos2(xk, y - d), pos2(xk + d, y), pos2(xk, y + d), pos2(xk - d, y)];
                p.add(Shape::convex_polygon(thoi, Color32::from_rgb(235, 190, 60), Stroke::new(1.0, Color32::BLACK)));
            }
        }
        let xg = x(s.giay);
        let do_ = Color32::from_rgb(230, 70, 60);
        p.line_segment([pos2(xg, o.top()), pos2(xg, o.bottom())], Stroke::new(2.0, do_));
        p.rect_filled(Rect::from_center_size(pos2(xg, o.top() + 4.0), vec2(8.0, 8.0)), 2.0, do_);
    }
}

impl Bang for BangDongThoiGian {
    type Xem = XemDongThoiGian;

    fn ten(&self) -> &'static str {
        "dong_thoi_gian"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemDongThoiGian, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        self.vi_tri.xoa();
        let s = SoLieu::chuan_hoa(xem.dai, xem.giay, xem.fps);
        self.cua_so.ep(s.dai);
        if xem.dang_phat {
            self.cua_so.theo(s.giay, s.dai);
        }
        let co = s.co();
        if co && ui.memory(|m| m.focused().is_none()) && ui.input(nhan_space) {
            ra.push(Lenh::Phat(!xem.dang_phat));
        }
        self.ve_nut(ui, xem, s, ra);
        let (o, _) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), CAO), Sense::hover());
        self.o_thanh = o;
        let sense = if co { Sense::click_and_drag() } else { Sense::hover() };
        let r = ui.interact(o, Id::unique("dong_thoi_gian_thanh"), sense);
        if co {
            self.chuot(ui, &r, xem, s, ra);
        }
        self.ve_thanh(ui, xem, s);
        self.keo.cuoi_khung(ra);
    }
}
