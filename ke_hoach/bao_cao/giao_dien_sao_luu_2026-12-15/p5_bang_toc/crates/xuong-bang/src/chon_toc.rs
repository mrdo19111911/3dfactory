//! Bảng Chọn tóc (GD-3.4): lưới ô ảnh nhỏ các kiểu tóc; bấm ô → `Lenh::ChonToc { cu, moi }` (bấm ô đang chọn
//! không phát gì); nút "Bỏ tóc" → `moi: None`. Ảnh nhỏ được tải lên egui MỘT lần và giữ lại tới khi ảnh đổi
//! (không tải lại mỗi khung). Ô không có ảnh (hoặc ảnh sai cỡ) vẽ ô màu xám + chữ cái đầu.
//! `ve_mau`: ô màu tóc + thanh đậm nhạt → `Lenh::DatNgoaiHinh` (chỉ đổi vật liệu, không dựng lại tóc).
//! Thanh "Chân tóc" dưới lưới kiểu (GIAO_DIEN_CHAN_TOC.md C-3) → `Lenh::DatNangToc` (mm nguyên; một lần kéo = một bước).
use crate::kieu::{AnhRgba8, Bang, KieuTocXem, Lenh, NgoaiHinh, XemChonToc, TOC_NANG_KHOANG};
use crate::ngoai_hinh::{OMau, TOC_MAC_DINH};
use crate::thanh_keo::{hang_thanh, DangSo, TheoDoiKeo};
use crate::vi_tri::ViTri;
use egui::color_picker::{color_picker_color32, Alpha};
use egui::{pos2, vec2, Align2, Button, Color32, ColorImage, Id, Popup, PopupCloseBehavior, Rect, Rgba, Sense, TextStyle, TextureHandle, Ui, WidgetInfo};

/// Cạnh ô ảnh (điểm).
const CANH: f32 = 64.0;
/// Bề ngang ô (rộng hơn ảnh để tên tiếng Việt không bị cắt).
const RONG_O: f32 = 120.0;

/// Tên ngắn tiếng Việt của kiểu tóc: tra theo id rồi theo tên gốc (phần trước " — "; sau đó là ghi công).
fn ten_ngan(k: &KieuTocXem) -> String {
    let goc = k.ten.split(" — ").next().unwrap_or("");
    for khoa in [k.id.as_str(), goc] {
        let t = crate::ten_viet::ten(khoa);
        if t != khoa {
            return t.to_owned();
        }
    }
    goc.trim_end_matches(" (with bones)").to_owned()
}

fn sang_32(c: [f32; 3]) -> Color32 {
    Color32::from(Rgba::from_rgb(c[0], c[1], c[2]))
}

/// Ảnh nhỏ đã tải lên egui, kèm bản ảnh gốc để biết khi nào phải tải lại.
#[derive(Clone)]
struct AnhDaTai {
    id: String,
    anh: AnhRgba8,
    tex: TextureHandle,
}

impl std::fmt::Debug for AnhDaTai {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AnhDaTai({}, {}×{})", self.id, self.anh.rong, self.anh.cao)
    }
}

#[derive(Clone, Debug, Default)]
pub struct BangChonToc {
    /// Ô của từng kiểu (theo chỉ số trong `xem.kieu`) ở khung vừa rồi; `Rect::NOTHING` = không vẽ.
    pub o: Vec<Rect>,
    /// Ô nút "Bỏ tóc".
    pub vi_tri: ViTri,
    anh: Vec<AnhDaTai>,
    keo: TheoDoiKeo,
    /// Lần kéo của thanh "Chân tóc" (riêng: `ve` và `ve_mau` mỗi hàm một vòng `dau_khung … cuoi_khung`).
    keo_nang: TheoDoiKeo,
}

impl BangChonToc {
    /// Kết thúc lần kéo thanh đậm nhạt còn dở (thẻ không còn được vẽ).
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
        self.keo_nang.ket_thuc(ra);
    }

    /// Thanh "Chân tóc" (mờ khi không đội tóc) + nút "Đặt lại chân tóc" về 0.
    fn ve_nang(&mut self, ui: &mut Ui, xem: &XemChonToc, ra: &mut Vec<Lenh>) {
        self.keo_nang.dau_khung();
        let v = xem.nang_mm;
        ui.add_enabled_ui(xem.dang_chon.is_some(), |ui| {
            let r = hang_thanh(ui, Id::unique("nang_toc"), "Chân tóc", v, TOC_NANG_KHOANG, v != 0.0, DangSo::MM_DAU);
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

    /// Texture của ảnh nhỏ `a` (id `id`): dùng lại bản đã tải nếu ảnh không đổi. `None` = ảnh sai cỡ.
    fn texture(&mut self, ctx: &egui::Context, id: &str, a: &AnhRgba8) -> Option<egui::TextureId> {
        let co = crate::anh_nho::co_anh(a)?;
        if let Some(k) = self.anh.iter().position(|x| x.id == id) {
            if self.anh[k].anh == *a {
                return Some(self.anh[k].tex.id());
            }
            self.anh.swap_remove(k);
        }
        let mau = ColorImage::from_rgba_unmultiplied(co, &a.dl);
        let tex = ctx.load_texture(format!("toc_{id}"), mau, egui::TextureOptions::LINEAR);
        let tid = tex.id();
        self.anh.push(AnhDaTai { id: id.to_owned(), anh: a.clone(), tex });
        Some(tid)
    }

    /// Một ô: ảnh (hoặc ô xám), viền đậm nếu đang chọn, tên dưới ảnh. Trả ô + đã bấm chưa.
    fn ve_o(&mut self, ui: &mut Ui, id: &str, ten: &str, anh: Option<&AnhRgba8>, chon: bool) -> (Rect, bool) {
        let cao_chu = ui.text_style_height(&TextStyle::Small);
        let (o, r) = ui.allocate_exact_size(vec2(RONG_O, CANH + cao_chu + 2.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ten)); // kịch bản tìm ô theo chữ (AccessKit)
        if ui.is_rect_visible(o) {
            let tex = anh.and_then(|a| self.texture(ui.ctx(), id, a));
            let vs = ui.visuals();
            let o_anh = Rect::from_min_size(o.min + vec2((RONG_O - CANH) / 2.0, 0.0), vec2(CANH, CANH));
            let p = ui.painter();
            match tex {
                Some(t) => {
                    p.image(t, o_anh, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    p.rect_filled(o_anh, 4.0, vs.widgets.inactive.bg_fill);
                    // chưa có ảnh nhỏ: ghi cả tên kiểu tóc (xuống dòng) trong ô
                    let phong = TextStyle::Small.resolve(ui.style());
                    let g = p.layout(ten.to_owned(), phong, vs.text_color(), CANH - 8.0);
                    p.galley(o_anh.center() - g.size() * 0.5, g, vs.text_color());
                }
            }
            let vien = if chon {
                egui::Stroke::new(3.0, vs.selection.stroke.color)
            } else if r.hovered() {
                vs.widgets.hovered.bg_stroke
            } else {
                vs.widgets.noninteractive.bg_stroke
            };
            p.rect_stroke(o_anh, 4.0, vien, egui::StrokeKind::Inside);
            let phong = TextStyle::Small.resolve(ui.style());
            p.text(pos2(o.center().x, o.bottom()), Align2::CENTER_BOTTOM, ten, phong, vs.text_color());
        }
        (o, r.clicked())
    }
}

impl Bang for BangChonToc {
    type Xem = XemChonToc;

    fn ten(&self) -> &'static str {
        "chon_toc"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemChonToc, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o.clear();
        self.o.resize(xem.kieu.len(), Rect::NOTHING);
        ui.scope(|ui| {
            let r = ui.add_enabled(xem.dang_chon.is_some(), egui::Button::new("Không tóc"));
            self.vi_tri.ghi("Bỏ tóc", r.rect);
            if r.clicked() {
                ra.push(Lenh::ChonToc { cu: xem.dang_chon.clone(), moi: None });
            }
            if xem.kieu.is_empty() {
                ui.weak("Không có kiểu tóc nào.");
                return;
            }
            ui.horizontal_wrapped(|ui| {
                for (k, kt) in xem.kieu.iter().enumerate() {
                    let chon = xem.dang_chon.as_deref() == Some(kt.id.as_str());
                    let (o, bam) = self.ve_o(ui, &kt.id, &ten_ngan(kt), kt.anh_nho.as_ref(), chon);
                    self.o[k] = o;
                    if bam && !chon {
                        ra.push(Lenh::ChonToc { cu: xem.dang_chon.clone(), moi: Some(kt.id.clone()) });
                    }
                }
            });
            self.ve_nang(ui, xem, ra);
            // Ghi công (CC-BY) của kiểu đang chọn: phần sau " — " của tên.
            let ghi = xem.kieu.iter().find(|k| xem.dang_chon.as_deref() == Some(k.id.as_str())).and_then(|k| k.ten.split_once(" — "));
            if let Some((_, g)) = ghi {
                ui.add(egui::Label::new(egui::RichText::new(g).small().weak()).wrap());
            }
        });
        // Bỏ ảnh đã tải của kiểu không còn trong danh sách (giữ bộ nhớ gọn khi danh mục đổi).
        if self.anh.len() > xem.kieu.len() {
            self.anh.retain(|a| xem.kieu.iter().any(|k| k.id == a.id));
        }
    }
}
