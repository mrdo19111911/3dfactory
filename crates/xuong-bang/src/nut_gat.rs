//! Bảng Nút gạt (GD-3.1, từ `xuong-xem/src/bang/muc_hinh.rs`): danh sách nút gạt có lọc theo tên; mỗi hàng:
//! ô "tự tay" + thanh 0..1. Phát `Lenh::DatNutGat { cu: tay hiện tại, moi }`:
//! - đánh dấu ô → `moi: Some(giá trị đang hiện)`; bỏ dấu → `moi: None` (theo hoạt ảnh);
//! - kéo thanh → `moi: Some(v)` (bọc `BatDauKeo … KetThucKeo`);
//! - "Trả hết về hoạt ảnh" → mọi nút đang chỉnh tay `moi: None`, gộp MỘT bước hoàn tác.
//!
//! Chỉ dựng hàng đang thấy (`ScrollArea::show_rows`).
use crate::kieu::{Bang, Lenh, NutGatXem, XemNutGat};
use crate::loc::{khop_loc, OLoc};
use crate::thanh_keo::{day_nhom, hang_thanh, DangSo, TheoDoiKeo};
use crate::vi_tri::ViTri;
use egui::{Button, CollapsingHeader, Id, Rect, ScrollArea, Ui};

/// Chiều cao tối đa của vùng cuộn danh sách nút gạt.
const CAO_DANH_SACH: f32 = 260.0;

#[derive(Clone, Debug, Default)]
pub struct BangNutGat {
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung: thẻ Xương); bảng chạy riêng để `false`.
    pub dong_san: bool,
    pub loc: OLoc,
    /// "Trả hết về hoạt ảnh" ở khung vừa rồi.
    pub vi_tri: ViTri,
    /// (chỉ số nút, ô ô-đánh-dấu, ô hàng thanh) các hàng đã vẽ ở khung vừa rồi.
    pub da_ve: Vec<(u32, Rect, Rect)>,
    hien: Vec<u32>,
    keo: TheoDoiKeo,
}

impl BangNutGat {
    /// Bảng bị ẩn (đổi thẻ) khi đang kéo: phát `KetThucKeo` ngay để nhóm hoàn tác không treo.
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}

impl Bang for BangNutGat {
    type Xem = XemNutGat;

    fn ten(&self) -> &'static str {
        "nut_gat"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemNutGat, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        self.vi_tri.xoa();
        self.da_ve.clear();
        let so_tay = xem.nut.iter().filter(|n| n.tay.is_some()).count();
        let tieu_de = if so_tay > 0 { format!("Nút gạt ({so_tay} tự tay)") } else { "Nút gạt".to_owned() };
        CollapsingHeader::new(tieu_de).id_salt("muc_nut_gat").default_open(!self.dong_san && xem.nut.len() <= 12).show(ui, |ui| {
            self.than(ui, xem, so_tay, ra);
        });
        self.keo.cuoi_khung(ra);
    }
}

impl BangNutGat {
    fn than(&mut self, ui: &mut Ui, xem: &XemNutGat, so_tay: usize, ra: &mut Vec<Lenh>) {
        self.loc.ve(ui, "lọc theo tên");
        let r = ui.add_enabled(so_tay > 0, Button::new("Trả hết về hoạt ảnh"));
        self.vi_tri.ghi("Trả hết về hoạt ảnh", r.rect);
        if r.clicked() {
            let lenh = xem.nut.iter().filter(|n| n.tay.is_some());
            day_nhom(ra, lenh.map(|n| Lenh::DatNutGat { ten: n.ten.clone(), cu: n.tay, moi: None }));
        }
        let loc = self.loc.thuong();
        self.hien.clear();
        self.hien.extend((0..xem.nut.len() as u32).filter(|&k| khop_loc(&xem.nut[k as usize].ten, loc)));
        if self.hien.is_empty() {
            ui.weak(if xem.nut.is_empty() { "Không có nút gạt nào." } else { "Không có nút gạt nào khớp." });
            return;
        }
        ui.spacing_mut().item_spacing.y = 2.0;
        let cao_hang = ui.spacing().interact_size.y;
        let (hien, keo, da_ve) = (&self.hien, &mut self.keo, &mut self.da_ve);
        ScrollArea::vertical().id_salt("cuon_nut_gat").max_height(CAO_DANH_SACH).auto_shrink([false, true]).show_rows(
            ui,
            cao_hang,
            hien.len(),
            |ui, khoang| {
                for &k in &hien[khoang] {
                    hang(ui, &xem.nut[k as usize], k, keo, da_ve, ra);
                }
            },
        );
    }
}

/// Một hàng: ô tự tay + thanh 0..1 (tên nằm trong hàng thanh, chữ đậm khi đang chỉnh tay).
fn hang(ui: &mut Ui, n: &NutGatXem, k: u32, keo: &mut TheoDoiKeo, da_ve: &mut Vec<(u32, Rect, Rect)>, ra: &mut Vec<Lenh>) {
    ui.horizontal(|ui| {
        let mut tu_tay = n.tay.is_some();
        let o = ui.push_id(k, |ui| ui.checkbox(&mut tu_tay, "")).inner;
        let o = o.on_hover_text("Tự tay (bỏ dấu để theo hoạt ảnh)");
        if o.changed() {
            let moi = tu_tay.then_some(if n.gia_tri.is_finite() { n.gia_tri.clamp(0.0, 1.0) } else { 0.0 });
            ra.push(Lenh::DatNutGat { ten: n.ten.clone(), cu: n.tay, moi });
        }
        let gia_tri = n.tay.unwrap_or(n.gia_tri);
        let h = hang_thanh(ui, Id::unique(("nut_gat", n.ten.as_str())), &n.ten, gia_tri, 0.0..=1.0, n.tay.is_some(), DangSo::HAI_SO);
        da_ve.push((k, o.rect, h.o));
        if h.giu {
            keo.giu();
        }
        if let Some(v) = h.moi {
            keo.doi(h.giu, Lenh::DatNutGat { ten: n.ten.clone(), cu: n.tay, moi: Some(v) }, ra);
        }
    });
}
