//! Thẻ Quần áo (G3): nút lớn mỗi bộ trong `xem.chon_do.mon` (đang mặc = tô nổi, bấm lại = cởi) + "Cởi hết".
//! Mặc bộ khác = MỘT bước hoàn tác: cởi mọi món đang mặc rồi mặc món mới (`day_nhom`).
use crate::kieu::{Bang, Lenh, XemBoCuc};
use crate::thanh_keo::day_nhom;
use crate::vi_tri::ViTri;
use egui::{vec2, Button, RichText};

/// Khoá ô nút theo thứ tự món (`ViTri` cần chuỗi tĩnh); món thứ 9 trở đi vẫn bấm được nhưng không ghi ô.
pub const KHOA_BO: [&str; 8] = ["bo_0", "bo_1", "bo_2", "bo_3", "bo_4", "bo_5", "bo_6", "bo_7"];

#[derive(Clone, Debug, Default)]
pub struct BangQuanAo {
    /// Ô các nút: `KHOA_BO[k]` = món thứ k, "Cởi hết".
    pub vi_tri: ViTri,
}

impl Bang for BangQuanAo {
    type Xem = XemBoCuc;

    fn ten(&self) -> &'static str {
        "quan_ao"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        let mon = &xem.chon_do.mon;
        if mon.is_empty() {
            ui.weak("Không có bộ quần áo nào.");
            crate::do_lot::ve(ui, xem, &mut self.vi_tri, ra);
            return;
        }
        let rong = ui.available_width();
        for (k, m) in mon.iter().enumerate() {
            // món không còn trong kho: hiện câu "… (không còn, bấm để bỏ)" và không tô như đang mặc; bấm vẫn là cởi
            let la = m.lop == "(lạ)";
            let chu = RichText::new(if la { m.ten.clone() } else { crate::ten_viet::ten(&m.id).to_string() }).size(18.0);
            let r = ui.add(Button::new(chu).selected(m.dang_mac && !la).min_size(vec2(rong, 44.0)));
            if let Some(&kh) = KHOA_BO.get(k) {
                self.vi_tri.ghi(kh, r.rect);
            }
            if !r.clicked() {
                continue;
            }
            if m.dang_mac {
                ra.push(Lenh::MacDo { id: m.id.clone(), mac: false });
            } else {
                let cu = mon.iter().filter(|x| x.dang_mac).map(|x| Lenh::MacDo { id: x.id.clone(), mac: false });
                day_nhom(ra, cu.chain([Lenh::MacDo { id: m.id.clone(), mac: true }]));
            }
        }
        let co_mac = mon.iter().any(|m| m.dang_mac);
        let r = ui.add_enabled(co_mac, Button::new("Cởi hết").min_size(vec2(rong, 32.0)));
        self.vi_tri.ghi("Cởi hết", r.rect);
        if r.clicked() {
            day_nhom(ra, mon.iter().filter(|m| m.dang_mac).map(|m| Lenh::MacDo { id: m.id.clone(), mac: false }));
        }
        crate::do_lot::ve(ui, xem, &mut self.vi_tri, ra);
    }
}
