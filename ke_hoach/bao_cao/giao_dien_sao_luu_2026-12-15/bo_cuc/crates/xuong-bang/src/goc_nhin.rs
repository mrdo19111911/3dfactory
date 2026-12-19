//! Bảng Góc nhìn (GD-3.1, từ `xuong-xem/src/bang/muc_chung.rs`): nút Trước/Bên/Sau/Vừa khung
//! → `Lenh::Xem(LenhXem::Goc(..))`; ô Khung dây, Hiện xương → `LenhXem::KhungDay/HienXuong` (giá trị MỚI).
//! Ô bật tắt chỉ đọc trạng thái từ `XemGocNhin`, không tự giữ.
use crate::kieu::{Bang, GocNhin, Lenh, LenhXem, XemGocNhin};
use crate::vi_tri::ViTri;
use egui::CollapsingHeader;

#[derive(Clone, Debug, Default)]
pub struct BangGocNhin {
    /// Ô các nút ở khung vừa rồi, theo đúng chữ trên nút ("Trước", "Bên", "Sau", "Vừa khung", "Khung dây", "Hiện xương").
    pub vi_tri: ViTri,
}

const NUT: [(&str, GocNhin); 4] =
    [("Trước", GocNhin::Truoc), ("Bên", GocNhin::Ben), ("Sau", GocNhin::Sau), ("Vừa khung", GocNhin::VuaKhung)];

impl Bang for BangGocNhin {
    type Xem = XemGocNhin;

    fn ten(&self) -> &'static str {
        "goc_nhin"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        CollapsingHeader::new("Góc nhìn").id_salt("goc_nhin").default_open(true).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (chu, goc) in NUT {
                    let r = ui.button(chu);
                    self.vi_tri.ghi(chu, r.rect);
                    if r.clicked() {
                        ra.push(Lenh::Xem(LenhXem::Goc(goc)));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let mut khung_day = xem.khung_day;
                let r = ui.checkbox(&mut khung_day, "Khung dây");
                self.vi_tri.ghi("Khung dây", r.rect);
                if r.changed() {
                    ra.push(Lenh::Xem(LenhXem::KhungDay(khung_day)));
                }
                let mut hien = xem.hien_xuong;
                let r = ui.checkbox(&mut hien, "Hiện xương");
                self.vi_tri.ghi("Hiện xương", r.rect);
                if r.changed() {
                    ra.push(Lenh::Xem(LenhXem::HienXuong(hien)));
                }
            });
        });
    }
}
