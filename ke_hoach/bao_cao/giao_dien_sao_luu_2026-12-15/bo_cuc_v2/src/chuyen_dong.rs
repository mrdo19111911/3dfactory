//! Bảng Chuyển động (GD-3.5): danh sách clip (bấm → `Lenh::ChonClip`, "Không clip" → `moi: None`), nút
//! Phát/Dừng → `Lenh::Phat`, "Về đầu" → `Lenh::DatGiay(0)`, thanh tốc độ → `Lenh::Xem(LenhXem::TocDo)` (chỉ đổi
//! cách xem: không bọc BatDauKeo). Thanh giờ chi tiết nằm ở bảng Dòng thời gian (`dong_thoi_gian.rs`).
//! Nút to "Đứng"/"Đi bộ" (clip `dung_nghi`/`di_bo`, chỉ hiện nếu có) = `ChonClip` (nếu chưa chọn) + `Phat(true)`.
//! Tên clip hiện qua `ten_viet::ten`.
use crate::kieu::{Bang, Lenh, LenhXem, XemChuyenDong};
use crate::thanh_keo::{hang_thanh, DangSo};
use crate::vi_tri::ViTri;
use egui::{CollapsingHeader, Id, Rect};

/// Khoảng tốc độ phát.
pub const TOC_DO: std::ops::RangeInclusive<f32> = 0.1..=3.0;

#[derive(Clone, Debug, Default)]
pub struct BangChuyenDong {
    /// Ô của từng clip (theo chỉ số trong `xem.clip`) ở khung vừa rồi.
    pub o: Vec<Rect>,
    /// Ô các nút: "Đứng", "Đi bộ", "Không clip", "Phát" (cả khi đang hiện chữ "Dừng"), "Về đầu", "Tốc độ" (cả hàng thanh).
    pub vi_tri: ViTri,
}

impl Bang for BangChuyenDong {
    type Xem = XemChuyenDong;

    fn ten(&self) -> &'static str {
        "chuyen_dong"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemChuyenDong, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o.clear();
        self.o.resize(xem.clip.len(), Rect::NOTHING);
        CollapsingHeader::new("Chuyển động").id_salt("chuyen_dong").default_open(true).show(ui, |ui| {
            let co_clip = xem.dang_chon.is_some();
            let dai = xem.dang_chon.as_deref().and_then(|t| xem.clip.iter().find(|c| c.ten == t)).map_or(0.0, |c| c.dai);
            // Nút to: chọn clip (nếu chưa chọn) + phát (nếu đang dừng). Chỉ hiện khi clip có trong danh sách.
            ui.horizontal_wrapped(|ui| {
                for (nhan, clip) in [("Đứng", "dung_nghi"), ("Đi bộ", "di_bo")] {
                    if !xem.clip.iter().any(|c| c.ten == clip) {
                        continue;
                    }
                    let chon = xem.dang_chon.as_deref() == Some(clip);
                    let r = ui.add(egui::Button::new(egui::RichText::new(nhan).heading()).selected(chon).min_size(egui::vec2(96.0, 36.0)));
                    self.vi_tri.ghi(nhan, r.rect);
                    if r.clicked() {
                        if !chon {
                            ra.push(Lenh::ChonClip { cu: xem.dang_chon.clone(), moi: Some(clip.into()) });
                        }
                        if !chon || !xem.dang_phat {
                            ra.push(Lenh::Phat(true));
                        }
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let r = ui.add_enabled(co_clip, egui::Button::new(if xem.dang_phat { "Dừng" } else { "Phát" }));
                self.vi_tri.ghi("Phát", r.rect);
                if r.clicked() {
                    ra.push(Lenh::Phat(!xem.dang_phat));
                }
                let r = ui.add_enabled(co_clip && xem.giay != 0.0, egui::Button::new("Về đầu"));
                self.vi_tri.ghi("Về đầu", r.rect);
                if r.clicked() {
                    ra.push(Lenh::DatGiay(0.0));
                }
                ui.label(format!("{:.2} / {:.2} s", xem.giay, dai));
            });
            let toc = if xem.toc_do.is_finite() && xem.toc_do > 0.0 { xem.toc_do } else { 1.0 };
            let h = hang_thanh(ui, Id::unique(("chuyen_dong", "toc_do")), "Tốc độ", toc, TOC_DO, toc != 1.0, DangSo::HAI_SO);
            self.vi_tri.ghi("Tốc độ", h.o);
            if let Some(v) = h.moi {
                ra.push(Lenh::Xem(LenhXem::TocDo(v)));
            }
            ui.separator();
            let r = ui.selectable_label(!co_clip, "Không clip");
            self.vi_tri.ghi("Không clip", r.rect);
            if r.clicked() && co_clip {
                ra.push(Lenh::ChonClip { cu: xem.dang_chon.clone(), moi: None });
            }
            if xem.clip.is_empty() {
                ui.weak("Không có clip nào.");
            }
            for (k, c) in xem.clip.iter().enumerate() {
                let chon = xem.dang_chon.as_deref() == Some(c.ten.as_str());
                let r = ui.selectable_label(chon, format!("{}  ({:.2} s)", crate::ten_viet::ten(&c.ten), c.dai));
                self.o[k] = r.rect;
                if r.clicked() && !chon {
                    ra.push(Lenh::ChonClip { cu: xem.dang_chon.clone(), moi: Some(c.ten.clone()) });
                }
            }
        });
    }
}
