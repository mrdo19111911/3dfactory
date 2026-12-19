//! Đồ lót mặc sẵn (áo lót + quần lót): dữ liệu của bảng và khối "Đồ lót" trong thẻ Quần áo.
//! Mới tạo thì bật sẵn; có ô bật/tắt và các màu vải của gói `mau/do_lot` (RGB TUYẾN TÍNH 0..1). Đổi gì cũng phát
//! `Lenh::DatDoLot`.
use crate::kieu::{Lenh, XemBoCuc};
use crate::ngoai_hinh::SO_O_TOI_DA;
use crate::vi_tri::ViTri;
use egui::{vec2, Button, Color32, Ui};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoLot {
    pub mac: bool,
    pub mau: [f32; 3],
}

impl Default for DoLot {
    fn default() -> Self {
        DoLot { mac: true, mau: MAU_LOT_MAC_DINH }
    }
}

impl DoLot {
    /// Màu hữu hạn trong 0..1.
    pub fn hop_le(&self) -> bool {
        self.mau.iter().all(|c| c.is_finite() && (0.0..=1.0).contains(c))
    }
}

/// Màu vải mặc định của nhân vật mới (hằng riêng, không tra gói bảng màu).
pub const MAU_LOT_MAC_DINH: [f32; 3] = [0.80, 0.78, 0.75];

/// Khoá ô cho `ViTri`: ô bật/tắt là `lot_mac`, rồi từng màu theo thứ tự ô (tối đa `SO_O_TOI_DA` ô).
pub const KHOA_MAU: [&str; SO_O_TOI_DA] = [
    "lot_mau_0", "lot_mau_1", "lot_mau_2", "lot_mau_3", "lot_mau_4", "lot_mau_5", "lot_mau_6", "lot_mau_7", "lot_mau_8", "lot_mau_9",
    "lot_mau_10", "lot_mau_11", "lot_mau_12", "lot_mau_13", "lot_mau_14", "lot_mau_15", "lot_mau_16", "lot_mau_17", "lot_mau_18",
    "lot_mau_19", "lot_mau_20", "lot_mau_21", "lot_mau_22", "lot_mau_23",
];

fn sang_srgb(m: [f32; 3]) -> Color32 {
    let k = |x: f32| (x.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
    Color32::from_rgb(k(m[0]), k(m[1]), k(m[2]))
}

/// Khối "Đồ lót": ô mặc + hàng màu (chỉ khi đang mặc).
pub fn ve(ui: &mut Ui, xem: &XemBoCuc, vi_tri: &mut ViTri, ra: &mut Vec<Lenh>) {
    let d = xem.do_lot;
    ui.separator();
    let mut mac = d.mac;
    let r = ui.checkbox(&mut mac, "Đồ lót (áo lót + quần lót)");
    vi_tri.ghi("lot_mac", r.rect);
    if r.clicked() {
        ra.push(Lenh::DatDoLot(DoLot { mac, ..d }));
    }
    if !d.mac {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (k, (ten, mau)) in xem.tao_than.bang_mau.do_lot.iter().take(SO_O_TOI_DA).enumerate() {
            let chon = d.mau == *mau;
            let r = ui.add(Button::new("").fill(sang_srgb(*mau)).selected(chon).min_size(vec2(30.0, 26.0))).on_hover_text(ten.as_str());
            vi_tri.ghi(KHOA_MAU[k], r.rect);
            if r.clicked() && !chon {
                ra.push(Lenh::DatDoLot(DoLot { mau: *mau, ..d }));
            }
        }
    });
    ui.weak("Màu vải đồ lót. Ảnh gốc: Antonia (CC-BY, Olaf Delgado-Friedrichs).");
}
