//! Bảng Tạo thân (GD-3.2): thanh thân theo nhóm gập mở, lọc theo tên, "Về mặc định" từng nhóm
//! → `Lenh::DatThanh { tang: Than }`; kéo thanh bọc `BatDauKeo … KetThucKeo`. "Về mặc định" = `moi: None`
//! (xoá khoá → thanh về mặc định), cả nhóm là MỘT bước hoàn tác. Phần dùng chung ở `nhom_thanh.rs`.
use crate::kieu::{Bang, Lenh, TangId, XemTaoThan};
use crate::loc::OLoc;
use crate::nhom_thanh::{CachVe, NhomThanh};
use crate::thanh_keo::{day_nhom, TheoDoiKeo};
use egui::{Button, CollapsingHeader, Rect};

#[derive(Clone, Debug)]
pub struct BangTaoThan {
    pub loc: OLoc,
    pub ds: NhomThanh,
    /// Ô nút "Về mặc định (tất cả)" ở khung vừa rồi.
    pub nut_tat_ca: Rect,
    keo: TheoDoiKeo,
}

impl Default for BangTaoThan {
    fn default() -> Self {
        let mut ds = NhomThanh::default();
        ds.viet = true;
        BangTaoThan { loc: OLoc::default(), ds, nut_tat_ca: Rect::NOTHING, keo: TheoDoiKeo::default() }
    }
}

impl BangTaoThan {
    /// Bảng bị ẩn (đổi thẻ) khi đang kéo: phát `KetThucKeo` ngay để nhóm hoàn tác không treo.
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}

impl Bang for BangTaoThan {
    type Xem = XemTaoThan;

    fn ten(&self) -> &'static str {
        "tao_than"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemTaoThan, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        CollapsingHeader::new("Dáng người").id_salt("tao_than").default_open(true).show(ui, |ui| {
            self.loc.ve(ui, "tìm: tên Việt hoặc tên gốc");
            let lech = xem.thanh.iter().any(|t| t.gia_tri != t.mac_dinh);
            let r = ui.add_enabled(lech, Button::new("Về mặc định (tất cả)"));
            self.nut_tat_ca = r.rect;
            if r.clicked() {
                let lenh = xem.thanh.iter().filter(|t| t.gia_tri != t.mac_dinh).map(|t| {
                    Lenh::DatThanh { tang: TangId::Than, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: None }
                });
                day_nhom(ra, lenh);
            }
            let cach = CachVe { muoi: "than", tang: TangId::Than, loc: self.loc.thuong() };
            self.ds.ve(ui, &xem.thanh, cach, &mut self.keo, ra);
        });
        self.keo.cuoi_khung(ra);
    }
}
