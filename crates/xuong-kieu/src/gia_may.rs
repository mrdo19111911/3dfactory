//! Phần riêng tư của `MayNguoiGia`: lưới nghỉ theo thanh và dựng nhân vật (co dãn trục x, hạ tay, cắt K).

use super::CAO;
use crate::loi::LoiKieu;
use crate::luoi::NhanVat;
use crate::may_nguoi::TuyChonDung;
use glam::{Mat4, Quat, Vec3};

/// Lưới nghỉ: đỉnh gốc + `phinh` · nút gạt "phinh", rồi co dãn trục x theo `dai_tay` (vai ở x = 0).
/// Delta "phinh" không có thành phần x nên thứ tự hai bước không đổi kết quả.
pub(super) fn luoi_nghi(goc: &NhanVat, dai_tay: f32, phinh: f32, ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.extend_from_slice(&goc.dinh);
    if let Some(h) = goc.hinh.iter().find(|h| h.ten == "phinh") {
        if phinh != 0.0 {
            for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
                ra[i as usize] += phinh * d;
            }
        }
    }
    for p in ra.iter_mut() {
        p.x *= dai_tay;
    }
}

/// Dựng nhân vật: lưới nghỉ theo thanh (nút gạt "phinh" vẫn giữ trong `hinh` để phát động tác), khung co dãn
/// trục x theo `dai_tay`, hạ tay `tc.ha_tay_do` độ quanh vai (0, CAO, 0) trục +z (+x → −y), cắt K nếu cần.
pub(super) fn dung(goc: &NhanVat, dai_tay: f32, phinh: f32, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
    if !tc.ha_tay_do.is_finite() {
        return Err(LoiKieu::KhongHuuHan("TuyChonDung.ha_tay_do".into()));
    }
    let mut nv = goc.clone();
    luoi_nghi(goc, dai_tay, phinh, &mut nv.dinh);
    for x in &mut nv.khung.xuong {
        x.nghi.w_axis.x *= dai_tay;
        x.dai *= dai_tay;
    }
    if tc.ha_tay_do != 0.0 {
        let q = Quat::from_rotation_z(-tc.ha_tay_do.to_radians());
        let vai = Vec3::new(0.0, CAO, 0.0);
        let m = Mat4::from_translation(vai) * Mat4::from_quat(q) * Mat4::from_translation(-vai);
        for p in &mut nv.dinh {
            *p = m.transform_point3(*p);
        }
        for h in &mut nv.hinh {
            for d in &mut h.delta {
                *d = q * *d;
            }
        }
        // Xương "goc" (thân) đứng yên; cánh tay trở đi xoay theo.
        for x in nv.khung.xuong.iter_mut().skip(1) {
            x.nghi = m * x.nghi;
        }
    }
    let k = tc.so_xuong_moi_dinh as usize;
    if let Some(da) = &nv.da {
        if k > 0 && k < da.nhieu_nhat() {
            nv.da = Some(da.cat_k(k).0);
        }
    }
    Ok(nv)
}
