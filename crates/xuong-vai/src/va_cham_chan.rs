//! Collider chân cho chuỗi lò xo váy (VAI-3.4): mỗi xương chân VRM có trong khung → một viên nang dọc
//! xương (đầu → đuôi, hệ xương), bán kính = phân vị `PHAN_VI_R` khoảng cách tới trục của các đỉnh thân mà
//! xương đó chiếm ≥ ½ trọng số (tư thế nghỉ), CỘNG độ phồng `PHONG_DUI`. O(n). Thứ tự hình theo
//! `XUONG_CHAN`; một nhóm "chan".
//!
//! Phồng (`PHONG_DUI`) = 0 từ VAI-3.4 vòng 2: phồng 5 cm (hiệu chỉnh trên thân giả: 44 mm → 0) làm váy lệch
//! 145–320 mm lúc NGHỈ trên thân A thật và không gỡ được xuyên squat thật. Khe giữa hai chuỗi nay được lấp
//! bằng bán kính cầu chạm theo khoảng cung, chặn theo khoảng hở lúc nghỉ (`vay_lo_xo::HE_SO_R_CHAM`).

use crate::kieu::{ThanMac, Vec3};
use xuong_kieu::kieu::{BoVaCham, HinhVaCham, TenVrm, VienNang};
use xuong_va_cham::vien_nang::diem_gan_doan;

/// Xương làm collider (thiếu xương nào bỏ qua xương đó).
pub const XUONG_CHAN: [TenVrm; 4] = [TenVrm::LeftUpperLeg, TenVrm::RightUpperLeg, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg];
/// Phân vị bán kính (bỏ đỉnh ngoại lai ở mông/háng).
pub const PHAN_VI_R: f32 = 0.9;

/// Độ phồng collider chân cho lò xo váy (mét). 0: xem đầu tệp.
pub const PHONG_DUI: f32 = 0.0;

/// Viên nang các xương chân cho lò xo váy (bán kính + `PHONG_DUI`).
pub fn vien_nang_chan(than: &ThanMac) -> BoVaCham {
    vien_nang_chan_voi(than, PHONG_DUI)
}

/// Viên nang các xương chân (hệ xương), bán kính + `phong` (0 = đúng chân thật, để đo xuyên). Xương không có
/// đỉnh nào chiếm ≥ ½ → bỏ.
pub fn vien_nang_chan_voi(than: &ThanMac, phong: f32) -> BoVaCham {
    let mut hinh = Vec::new();
    for v in XUONG_CHAN {
        let Some(b) = than.khung.vrm_xuong(v) else { continue };
        let x = &than.khung.xuong[b];
        let nghich = x.nghi.inverse();
        let (a, duoi) = (Vec3::ZERO, Vec3::Y * x.dai);
        let mut kc: Vec<f32> = (0..than.dinh.len())
            .filter(|&i| {
                let (xs, ws) = than.da.hang(i);
                xs.iter().zip(ws).any(|(&xb, &w)| xb as usize == b && w >= 0.5)
            })
            .map(|i| {
                let p = nghich.transform_point3(than.dinh[i]);
                (p - diem_gan_doan(p, a, duoi)).length()
            })
            .filter(|d| d.is_finite())
            .collect();
        if kc.is_empty() {
            continue;
        }
        kc.sort_by(f32::total_cmp);
        let r = kc[((kc.len() - 1) as f32 * PHAN_VI_R).round() as usize] + phong;
        hinh.push(HinhVaCham::VienNang(VienNang { xuong: b as u32, a, b: duoi, r }));
    }
    let nhom = vec![("chan".to_string(), (0..hinh.len() as u32).collect())];
    BoVaCham { hinh, nhom }
}
