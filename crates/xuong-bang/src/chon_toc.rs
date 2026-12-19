//! Bảng Chọn tóc (GD-3.4): lưới ô ảnh nhỏ các kiểu tóc; bấm ô → `Lenh::ChonToc { cu, moi }` (bấm ô đang chọn
//! không phát gì); nút "Bỏ tóc" → `moi: None`. Ảnh nhỏ được tải lên egui MỘT lần và giữ lại tới khi ảnh đổi
//! (không tải lại mỗi khung). Ô không có ảnh (hoặc ảnh sai cỡ) vẽ ô màu xám + chữ cái đầu.
//! `ve_mau`: ô màu tóc + thanh đậm nhạt → `Lenh::DatNgoaiHinh` (chỉ đổi vật liệu, không dựng lại tóc).
//! Bảng chia hai mục con (P-5): "Kiểu tóc" (nút "Không tóc", lưới ô trong vùng cuộn cao `CAO_LUOI`, ghi công) và
//! "Điều chỉnh" (`dieu_chinh.rs`: thanh "Chân tóc" → `Lenh::DatNangToc`, "Màu tóc"), để mục sau luôn thấy được.
mod dieu_chinh;
pub use dieu_chinh::GOI_Y_CHAN_TOC;

use crate::kieu::{AnhRgba8, Bang, KieuTocXem, Lenh, XemChonToc};
use crate::thanh_keo::TheoDoiKeo;
use crate::vi_tri::ViTri;
use egui::{pos2, vec2, Align2, CollapsingHeader, Color32, ColorImage, Rect, ScrollArea, Sense, TextStyle, TextureHandle, Ui};

/// Cạnh ô ảnh (điểm).
const CANH: f32 = 64.0;
/// Bề ngang ô (rộng hơn ảnh để tên tiếng Việt không bị cắt).
const RONG_O: f32 = 120.0;
/// Chiều cao tối đa của vùng cuộn chứa lưới ô (khoảng 3 hàng rưỡi): lưới dài mấy cũng không đẩy mục "Điều chỉnh" ra khỏi tầm nhìn.
pub const CAO_LUOI: f32 = 290.0;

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

impl BangChonToc {
    /// Mục "Kiểu tóc" (mở mặc định): nút "Không tóc", lưới ô (cuộn, cao tối đa `CAO_LUOI`), dòng ghi công.
    pub fn ve_kieu(&mut self, ui: &mut Ui, xem: &XemChonToc, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o.clear();
        self.o.resize(xem.kieu.len(), Rect::NOTHING);
        CollapsingHeader::new("Kiểu tóc").id_salt("toc_kieu").default_open(true).show(ui, |ui| {
            let r = ui.add_enabled(xem.dang_chon.is_some(), egui::Button::new("Không tóc"));
            self.vi_tri.ghi("Bỏ tóc", r.rect);
            if r.clicked() {
                ra.push(Lenh::ChonToc { cu: xem.dang_chon.clone(), moi: None });
            }
            if xem.kieu.is_empty() {
                ui.weak("Không có kiểu tóc nào.");
                return;
            }
            ScrollArea::vertical().id_salt("cuon_kieu_toc").max_height(CAO_LUOI).auto_shrink([false, true]).show(ui, |ui| {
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
            });
            // Ghi công (CC-BY) của kiểu đang chọn: phần sau " — " của tên.
            let ghi = xem.kieu.iter().find(|k| xem.dang_chon.as_deref() == Some(k.id.as_str())).and_then(|k| k.ten.split_once(" — "));
            if let Some((_, g)) = ghi {
                ui.add(egui::Label::new(egui::RichText::new(g).small().weak()).wrap());
            }
        });
    }
}

impl Bang for BangChonToc {
    type Xem = XemChonToc;

    fn ten(&self) -> &'static str {
        "chon_toc"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemChonToc, ra: &mut Vec<Lenh>) {
        self.ve_kieu(ui, xem, ra);
        self.ve_dieu_chinh(ui, xem, None, ra);
        // Bỏ ảnh đã tải của kiểu không còn trong danh sách (giữ bộ nhớ gọn khi danh mục đổi).
        if self.anh.len() > xem.kieu.len() {
            self.anh.retain(|a| xem.kieu.iter().any(|k| k.id == a.id));
        }
    }
}
