//! Bảng Góc nhìn (GD-3.1; nay là DẢI HẸP một dòng phía trên vùng 3D): nút Trước/Bên/Sau/Vừa khung
//! → `Lenh::Xem(LenhXem::Goc(..))`; ô Khung dây, Hiện xương → `LenhXem::KhungDay/HienXuong` (giá trị MỚI).
//! Ô bật tắt chỉ đọc trạng thái từ `XemGocNhin`, không tự giữ.
use crate::kieu::{Bang, GocNhin, Lenh, LenhXem, XemGocNhin};
use crate::vi_tri::ViTri;
use egui::Button;

/// Chú giải thang màu: dải ô màu (log, e 0,001…1) + e và góc θ = acos(1 − e/2) ở hai đầu và giữa; xám = không xác định.
fn chu_giai(ui: &mut egui::Ui, mau: &[[u8; 3]]) {
    let (rong, cao) = (6.0, 12.0);
    let (_, vung) = ui.allocate_space(egui::vec2(rong * mau.len() as f32, cao));
    for (i, m) in mau.iter().enumerate() {
        let o = egui::Rect::from_min_size(vung.min + egui::vec2(rong * i as f32, 0.0), egui::vec2(rong, cao));
        ui.painter().rect_filled(o, 0.0, egui::Color32::from_rgb(m[0], m[1], m[2]));
    }
    ui.small("e 0,001 (θ 1,8°) · 0,03 (10°) · 1 (60°) · xám: không xác định");
}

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
        ui.horizontal_wrapped(|ui| {
            ui.label("Góc nhìn");
            for (chu, goc) in NUT {
                let r = ui.add(Button::new(chu).small());
                self.vi_tri.ghi(chu, r.rect);
                if r.clicked() {
                    ra.push(Lenh::Xem(LenhXem::Goc(goc)));
                }
            }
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
            let mut lpt = xem.lech_phap_tuyen.is_some();
            let r = ui.checkbox(&mut lpt, "Lệch pháp tuyến");
            self.vi_tri.ghi("Lệch pháp tuyến", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::LechPhapTuyen(lpt)));
            }
            if let Some(mau) = xem.lech_phap_tuyen {
                chu_giai(ui, mau);
            }
        });
    }
}
