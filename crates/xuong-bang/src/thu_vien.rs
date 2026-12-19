//! Bảng Thư viện (GD-5.1): thẻ theo loại (thân/mặt/tóc/đồ/động tác), lưới ô ảnh nhỏ + tên; bấm ô → ĐÚNG MỘT
//! `Lenh::ApMau { cu, moi }` (`moi` = nội dung mẫu, `cu` = phần tương ứng của `xem.hien_tai`). Chỉ phát lệnh,
//! không đọc đĩa: ảnh nhỏ do app nạp lười rồi đưa vào `MauXem::anh_nho`. Ảnh đã tải lên egui được giữ lại tới
//! khi ảnh đổi (không tải lại mỗi khung). Ô không có ảnh (hoặc ảnh sai cỡ) vẽ ô xám + chữ cái đầu.
use crate::kieu::{AnhRgba8, Bang, DuAnTomTat, Lenh, XemThuVien};
use crate::vi_tri::ViTri;
use egui::{pos2, vec2, Align2, CollapsingHeader, Color32, ColorImage, Rect, Sense, TextStyle, TextureHandle, Ui};

/// Cạnh ô ảnh (điểm).
const CANH: f32 = 64.0;

/// Các loại mẫu theo thứ tự thẻ: (mã thư mục, chữ trên thẻ).
pub const LOAI: [(&str, &str); 5] = [("than", "Thân"), ("mat", "Mặt"), ("toc", "Tóc"), ("do", "Đồ"), ("dong", "Động tác")];

/// Phần HIỆN TẠI tương ứng với các phần mẫu `moi` thay (để làm `ApMau.cu`). Phần `hien_tai` thiếu → rỗng/None.
pub fn cu_cho(hien_tai: &DuAnTomTat, moi: &DuAnTomTat) -> DuAnTomTat {
    DuAnTomTat {
        than: moi.than.as_ref().map(|_| hien_tai.than.clone().unwrap_or_default()),
        mat: moi.mat.as_ref().map(|_| hien_tai.mat.clone().unwrap_or_default()),
        toc: moi.toc.as_ref().map(|_| hien_tai.toc.clone().unwrap_or_default()),
        do_mac: moi.do_mac.as_ref().map(|_| hien_tai.do_mac.clone().unwrap_or_default()),
        clip: moi.clip.as_ref().map(|_| hien_tai.clip.clone().unwrap_or_default()),
    }
}

/// Ảnh nhỏ đã tải lên egui (kèm bản gốc để biết khi nào phải tải lại).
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
pub struct BangThuVien {
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung); bảng chạy riêng để `false` (mở sẵn).
    pub dong_san: bool,
    /// Chỉ số thẻ đang mở trong `LOAI`.
    pub the: usize,
    /// Ô của từng mẫu (theo chỉ số trong `xem.mau`) ở khung vừa rồi; `Rect::NOTHING` = không vẽ (thẻ khác).
    pub o: Vec<Rect>,
    /// Ô các thẻ, tên = chữ trên thẻ.
    pub vi_tri: ViTri,
    anh: Vec<AnhDaTai>,
}

impl BangThuVien {
    /// Texture của ảnh nhỏ `a` (mẫu `id`): dùng lại bản đã tải nếu ảnh không đổi. `None` = ảnh sai cỡ.
    fn texture(&mut self, ctx: &egui::Context, id: &str, a: &AnhRgba8) -> Option<egui::TextureId> {
        let co = crate::anh_nho::co_anh(a)?;
        if let Some(k) = self.anh.iter().position(|x| x.id == id) {
            if self.anh[k].anh == *a {
                return Some(self.anh[k].tex.id());
            }
            self.anh.swap_remove(k);
        }
        let mau = ColorImage::from_rgba_unmultiplied(co, &a.dl);
        let tex = ctx.load_texture(format!("thu_vien_{id}"), mau, egui::TextureOptions::LINEAR);
        let tid = tex.id();
        self.anh.push(AnhDaTai { id: id.to_owned(), anh: a.clone(), tex });
        Some(tid)
    }

    /// Một ô: ảnh (hoặc ô xám + chữ đầu), tên dưới ảnh. Trả ô + đã bấm chưa.
    fn ve_o(&mut self, ui: &mut Ui, id: &str, ten: &str, anh: Option<&AnhRgba8>) -> (Rect, bool) {
        let cao_chu = ui.text_style_height(&TextStyle::Small);
        let (o, r) = ui.allocate_exact_size(vec2(CANH, CANH + cao_chu + 2.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ten)); // kịch bản tìm ô theo chữ (AccessKit)
        if ui.is_rect_visible(o) {
            let tex = anh.and_then(|a| self.texture(ui.ctx(), id, a));
            let vs = ui.visuals();
            let o_anh = Rect::from_min_size(o.min, vec2(CANH, CANH));
            let p = ui.painter();
            match tex {
                Some(t) => {
                    p.image(t, o_anh, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    p.rect_filled(o_anh, 4.0, vs.widgets.inactive.bg_fill);
                    let mut b = [0u8; 4];
                    let chu = ten.chars().next().unwrap_or('?').encode_utf8(&mut b);
                    let phong = TextStyle::Heading.resolve(ui.style());
                    p.text(o_anh.center(), Align2::CENTER_CENTER, chu, phong, vs.text_color());
                }
            }
            let vien = if r.hovered() { vs.widgets.hovered.bg_stroke } else { vs.widgets.noninteractive.bg_stroke };
            p.rect_stroke(o_anh, 4.0, vien, egui::StrokeKind::Inside);
            let phong = TextStyle::Small.resolve(ui.style());
            p.text(pos2(o.center().x, o.bottom()), Align2::CENTER_BOTTOM, ten, phong, vs.text_color());
        }
        (o, r.clicked())
    }

    /// Hàng thẻ loại.
    fn ve_the(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (k, (_, chu)) in LOAI.iter().enumerate() {
                let r = ui.selectable_label(self.the == k, *chu);
                self.vi_tri.ghi(*chu, r.rect);
                if r.clicked() {
                    self.the = k;
                }
            }
        });
    }
}

impl Bang for BangThuVien {
    type Xem = XemThuVien;

    fn ten(&self) -> &'static str {
        "thu_vien"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemThuVien, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o.clear();
        self.o.resize(xem.mau.len(), Rect::NOTHING);
        self.the = self.the.min(LOAI.len() - 1);
        CollapsingHeader::new("Thư viện mẫu").id_salt("thu_vien").default_open(!self.dong_san).show(ui, |ui| {
            self.ve_the(ui);
            let loai = LOAI[self.the].0;
            if !xem.mau.iter().any(|m| m.loai == loai) {
                ui.weak("Chưa có mẫu nào loại này.");
                return;
            }
            ui.horizontal_wrapped(|ui| {
                for (k, m) in xem.mau.iter().enumerate().filter(|(_, m)| m.loai == loai) {
                    let (o, bam) = self.ve_o(ui, &m.id, &m.ten, m.anh_nho.as_ref());
                    self.o[k] = o;
                    if bam {
                        let cu = cu_cho(&xem.hien_tai, &m.noi_dung);
                        ra.push(Lenh::ApMau { cu: Box::new(cu), moi: Box::new(m.noi_dung.clone()) });
                    }
                }
            });
        });
        // Bỏ ảnh đã tải của mẫu không còn trong danh sách.
        if self.anh.len() > xem.mau.len() {
            self.anh.retain(|a| xem.mau.iter().any(|m| m.id == a.id));
        }
    }
}
