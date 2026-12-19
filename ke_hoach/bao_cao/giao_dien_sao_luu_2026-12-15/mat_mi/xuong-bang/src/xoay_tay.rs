//! Phần xoay tay của bảng Xương: 3 thanh góc Euler XYZ (độ, cục bộ, cùng thứ tự với `ap_tay` cũ) của xương
//! đang chọn → `Lenh::XoayXuong { cu: Some(q), moi: Some(q') }` (kéo bọc `BatDauKeo … KetThucKeo`);
//! "Về 0" → ĐÚNG 1 `XoayXuong { moi: None }`; "Về 0 tất cả" → mọi xương đã xoay, gộp MỘT bước hoàn tác.
use crate::kieu::{Lenh, Quat, XemCayXuong};
use crate::thanh_keo::{day_nhom, hang_thanh, DangSo, TheoDoiKeo};
use crate::vi_tri::ViTri;
use egui::{Button, Id, Ui};
use glam::EulerRot;

/// Xương có xoay tay khác đơn vị không (thành phần NaN cũng tính là "đã xoay" để người dùng về 0 được).
pub fn da_xoay(q: Quat) -> bool {
    !(q.x == 0.0 && q.y == 0.0 && q.z == 0.0)
}

/// Góc Euler XYZ (độ) của `q`; thành phần không hữu hạn → 0.
pub fn goc_do(q: Quat) -> [f32; 3] {
    let (x, y, z) = q.to_euler(EulerRot::XYZ);
    [x, y, z].map(|g| if g.is_finite() { g.to_degrees() } else { 0.0 })
}

/// Quaternion từ 3 góc Euler XYZ (độ).
pub fn tu_goc_do(g: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::XYZ, g[0].to_radians(), g[1].to_radians(), g[2].to_radians())
}

/// Vẽ phần xoay tay. `so_xoay` = số xương đã xoay. Ghi ô "Về 0", "Về 0 tất cả" vào `vi_tri`.
pub fn ve_xoay(ui: &mut Ui, xem: &XemCayXuong, so_xoay: usize, keo: &mut TheoDoiKeo, vi_tri: &mut ViTri, ra: &mut Vec<Lenh>) {
    let chon = xem.chon.filter(|&i| i < xem.xuong.len()).map(|i| &xem.xuong[i]);
    match chon {
        None => {
            ui.weak("Bấm một xương ở trên để xoay tay.");
        }
        Some(x) => {
            ui.strong(&x.ten);
            let goc = goc_do(x.xoay_tay);
            for (k, ten) in ["x", "y", "z"].into_iter().enumerate() {
                let h = hang_thanh(ui, Id::unique(("xoay_tay", k)), ten, goc[k], -180.0..=180.0, goc[k] != 0.0, DangSo::DO);
                if h.giu {
                    keo.giu();
                }
                if let Some(v) = h.moi {
                    let mut g = goc;
                    g[k] = v;
                    let lenh = Lenh::XoayXuong { xuong: x.ten.clone(), cu: Some(x.xoay_tay), moi: Some(tu_goc_do(g)) };
                    keo.doi(h.giu, lenh, ra);
                }
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        if let Some(x) = chon {
            let r = ui.add_enabled(da_xoay(x.xoay_tay), Button::new("Về 0"));
            vi_tri.ghi("Về 0", r.rect);
            if r.clicked() {
                ra.push(Lenh::XoayXuong { xuong: x.ten.clone(), cu: Some(x.xoay_tay), moi: None });
            }
        }
        let r = ui.add_enabled(so_xoay > 0, Button::new("Về 0 tất cả"));
        vi_tri.ghi("Về 0 tất cả", r.rect);
        if r.clicked() {
            let lenh = xem.xuong.iter().filter(|x| da_xoay(x.xoay_tay));
            day_nhom(ra, lenh.map(|x| Lenh::XoayXuong { xuong: x.ten.clone(), cu: Some(x.xoay_tay), moi: None }));
        }
    });
}
