//! Bảng Tạo mặt (GD-3.3): 52 núm ARKit + thanh hình mặt theo vùng, MỘT ô lọc chung cho cả hai
//! → `Lenh::DatThanh { tang: Mat }`; kéo bọc `BatDauKeo … KetThucKeo`; "Về mặc định" từng nhóm/vùng.
//! Phần dùng chung với bảng thân ở `nhom_thanh.rs`.
use crate::kieu::{Bang, Lenh, TangId, XemTaoMat};
use crate::loc::OLoc;
use crate::nhom_thanh::{CachVe, NhomThanh};
use crate::thanh_keo::TheoDoiKeo;
use egui::CollapsingHeader;

#[derive(Clone, Debug, Default)]
pub struct BangTaoMat {
    pub loc: OLoc,
    /// Danh sách 52 núm ARKit.
    pub num: NhomThanh,
    /// Danh sách thanh hình mặt (nhóm = vùng).
    pub hinh: NhomThanh,
    keo: TheoDoiKeo,
}

impl BangTaoMat {
    /// Bảng bị ẩn (đổi thẻ) khi đang kéo: phát `KetThucKeo` ngay để nhóm hoàn tác không treo.
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}

impl Bang for BangTaoMat {
    type Xem = XemTaoMat;

    fn ten(&self) -> &'static str {
        "tao_mat"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemTaoMat, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        CollapsingHeader::new("Tạo mặt").id_salt("tao_mat").default_open(true).show(ui, |ui| {
            self.loc.ve(ui, "lọc theo tên");
            let loc = self.loc.thuong();
            ui.strong(format!("Núm ARKit ({})", xem.num.len()));
            self.num.ve(ui, &xem.num, CachVe { muoi: "num", tang: TangId::Mat, loc }, &mut self.keo, ra);
            ui.separator();
            ui.strong("Hình mặt theo vùng");
            self.hinh.ve(ui, &xem.hinh, CachVe { muoi: "hinh", tang: TangId::Mat, loc }, &mut self.keo, ra);
        });
        self.keo.cuoi_khung(ra);
    }
}
