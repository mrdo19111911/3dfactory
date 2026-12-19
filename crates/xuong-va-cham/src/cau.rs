//! Cầu va chạm ở hệ THẾ GIỚI (tâm đã nhân ma trận xương) — mục TOC-1.1.

use crate::kieu::{Cau, TruongKc, Vec3};

/// Dưới ngưỡng này coi như trùng tâm/trục: hướng không xác định → dùng hướng dự phòng (+Y).
pub(crate) const GAN_KHONG: f32 = 1e-12;

/// Khoảng cách có dấu và pháp tuyến đơn vị từ `p` tới mặt cầu tâm `q` bán kính `r` (dùng chung cho
/// viên nang: q = điểm gần nhất trên trục). Trùng tâm → +Y.
pub(crate) fn kc_toi_tam(p: Vec3, q: Vec3, r: f32) -> (f32, Vec3) {
    let d = p - q;
    let l = d.length();
    let n = if l > GAN_KHONG { d / l } else { Vec3::Y };
    (l - r, n)
}

/// Khoảng cách có dấu từ `p` tới MẶT cầu (`|p − tâm| − r`, âm = bên trong) và pháp tuyến đơn vị hướng ra
/// (`(p − tâm)/|p − tâm|`; p trùng tâm → +Y).
pub fn kc_cau(p: Vec3, c: &Cau) -> (f32, Vec3) {
    kc_toi_tam(p, c.tam, c.r)
}

/// Đẩy điểm có bán kính `r_hat` ra khỏi cầu: kết quả thoả `|p' − tâm| ≥ r + r_hat − 1e-6`.
/// Điểm đã ở ngoài (`|p − tâm| ≥ r + r_hat`) trả lại NGUYÊN BIT `p`. p trùng tâm → đẩy theo +Y.
pub fn day_khoi_cau(p: Vec3, r_hat: f32, c: &Cau) -> Vec3 {
    let muc = c.r + r_hat;
    let d = p - c.tam;
    let l = d.length();
    if l >= muc {
        return p;
    }
    let n = if l > GAN_KHONG { d / l } else { Vec3::Y };
    c.tam + n * muc
}

impl TruongKc for Cau {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        kc_cau(p, self)
    }
}
