//! Bảng Cài đặt & xuất (GD-3.x mở rộng): "Cách gắn da" (LBS / DQS / CoR) → `Lenh::DatCachGanDa`, ô "Mô phỏng vải"
//! → `Lenh::BatMoPhongVai`, nút "Xuất GLB…" / "Xuất VRM…" → `Lenh::Xem(LenhXem::Xuat(..))`. Bảng chỉ đọc `XemCaiDat`
//! (trạng thái thật do app đồng bộ, đúng cả sau hoàn tác / mở tệp); bấm đúng giá trị đang có thì không phát gì.
//! Không mở hộp thoại hệ điều hành: đường dẫn xuất do app chọn.
use crate::kieu::{Bang, CachGanDa, DangXuat, Lenh, LenhXem, XemCaiDat};
use crate::vi_tri::ViTri;
use egui::CollapsingHeader;

/// Ba cách gắn da: (chữ trên nút, giá trị).
pub const CACH_GAN: [(&str, CachGanDa); 3] = [("LBS", CachGanDa::Lbs), ("DQS", CachGanDa::Dqs), ("CoR", CachGanDa::Cor)];
/// Hai nút xuất: (chữ trên nút, định dạng).
pub const NUT_XUAT: [(&str, DangXuat); 2] = [("Xuất GLB…", DangXuat::Glb), ("Xuất VRM…", DangXuat::Vrm)];
/// Chữ của ô mô phỏng vải.
pub const CHU_MO_PHONG: &str = "Mô phỏng vải";

#[derive(Clone, Debug)]
pub struct BangCaiDat {
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung); bảng chạy riêng để `false`.
    pub dong_san: bool,
    /// Vẽ hai nút xuất ở đây không. Bố cục chung để `false` (đã có nút Xuất ở dải trên); bảng chạy riêng để `true`.
    pub co_nut_xuat: bool,
    /// Ô các nút ở khung vừa rồi, theo đúng chữ trên nút ("LBS", "DQS", "CoR", "Mô phỏng vải", "Xuất GLB…", "Xuất VRM…").
    pub vi_tri: ViTri,
}

impl Default for BangCaiDat {
    fn default() -> Self {
        BangCaiDat { dong_san: false, co_nut_xuat: true, vi_tri: Default::default() }
    }
}

impl Bang for BangCaiDat {
    type Xem = XemCaiDat;

    fn ten(&self) -> &'static str {
        "cai_dat"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemCaiDat, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        CollapsingHeader::new("Cài đặt & xuất").id_salt("cai_dat").default_open(!self.dong_san).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Cách gắn da:");
                for (chu, cach) in CACH_GAN {
                    let r = ui.radio(xem.cach_gan == cach, chu);
                    self.vi_tri.ghi(chu, r.rect);
                    if r.clicked() && xem.cach_gan != cach {
                        ra.push(Lenh::DatCachGanDa(cach));
                    }
                }
            });
            let mut bat = xem.mo_phong_vai;
            let r = ui.checkbox(&mut bat, CHU_MO_PHONG);
            self.vi_tri.ghi(CHU_MO_PHONG, r.rect);
            if r.changed() {
                ra.push(Lenh::BatMoPhongVai(bat));
            }
            if self.co_nut_xuat {
                ui.horizontal_wrapped(|ui| {
                    for (chu, dang) in NUT_XUAT {
                        let r = ui.button(chu);
                        self.vi_tri.ghi(chu, r.rect);
                        if r.clicked() {
                            ra.push(Lenh::Xem(LenhXem::Xuat(dang)));
                        }
                    }
                });
            }
        });
    }
}
