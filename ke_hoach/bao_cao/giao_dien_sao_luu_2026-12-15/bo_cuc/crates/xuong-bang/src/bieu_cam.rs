//! Thẻ Biểu cảm (G4): lưới nút mỗi `ten_viet::bieu_cam()` → MỘT `Lenh::ApMau` (chỉ phần `mat`: bỏ các núm ARKit
//! hiện có, đặt núm của biểu cảm; khoá không phải ARKit giữ nguyên → 1 bước hoàn tác, chỉ bẩn Mat). Hai ô
//! "Chớp mắt tự nhiên" / "Mắt nhìn theo" → `LenhXem::ChopMat/NhinTheo`. "Chi tiết" (BangTaoMat) do bố cục vẽ.
use crate::kieu::{Bang, DuAnTomTat, GocNhin, Lenh, LenhXem, XemBoCuc};
use crate::ten_viet::bieu_cam;
use crate::vi_tri::ViTri;
use egui::{vec2, Button};

pub const CHU_CHOP: &str = "Chớp mắt tự nhiên";
pub const CHU_NHIN: &str = "Mắt nhìn theo";

#[derive(Clone, Debug, Default)]
pub struct BangBieuCam {
    /// Ô các nút theo chữ trên nút (khung vừa vẽ).
    pub vi_tri: ViTri,
}

/// Lệnh áp biểu cảm có núm `num` lên mặt hiện tại.
pub fn ap_bieu_cam(xem: &XemBoCuc, num: &[(String, f32)]) -> Lenh {
    let cu = xem.thu_vien.hien_tai.mat.clone().unwrap_or_default();
    let mut moi = cu.clone();
    for t in &xem.tao_mat.num {
        moi.remove(&t.ten);
    }
    moi.extend(num.iter().cloned());
    let tom = |m| Box::new(DuAnTomTat { mat: Some(m), ..Default::default() });
    Lenh::ApMau { cu: tom(cu), moi: tom(moi) }
}

impl Bang for BangBieuCam {
    type Xem = XemBoCuc;

    fn ten(&self) -> &'static str {
        "bieu_cam"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        ui.horizontal_wrapped(|ui| {
            for b in bieu_cam() {
                let r = ui.add_sized(vec2(88.0, 34.0), Button::new(b.ten.as_str()));
                self.vi_tri.ghi(b.ten.as_str(), r.rect);
                if r.clicked() {
                    ra.push(ap_bieu_cam(xem, &b.num));
                }
            }
        });
        ui.horizontal(|ui| {
            for (chu, g) in [("Cận mặt", GocNhin::CanMat), ("Toàn thân", GocNhin::VuaKhung)] {
                if ui.button(chu).clicked() {
                    ra.push(Lenh::Xem(LenhXem::Goc(g)));
                }
            }
        });
        ui.separator();
        let (mut chop, mut nhin) = (xem.de_dung.chop_mat, xem.de_dung.nhin_theo);
        let r = ui.checkbox(&mut chop, CHU_CHOP);
        self.vi_tri.ghi(CHU_CHOP, r.rect);
        if r.changed() {
            ra.push(Lenh::Xem(LenhXem::ChopMat(chop)));
        }
        let r = ui.checkbox(&mut nhin, CHU_NHIN);
        self.vi_tri.ghi(CHU_NHIN, r.rect);
        if r.changed() {
            ra.push(Lenh::Xem(LenhXem::NhinTheo(nhin)));
        }
    }
}
