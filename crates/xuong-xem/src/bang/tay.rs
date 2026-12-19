//! Phần chỉnh tay: áp lên tư thế (`ap_tay`) và mang sang bản nạp lại của cùng nhân vật (`ke_thua`).
use super::TrangThai;
use crate::kieu::{NhanVat, TuThe};
use glam::{EulerRot, Quat};
use std::collections::HashMap;

/// Áp phần chỉnh tay (xoay_tay, hinh_tay) lên tư thế đã lấy mẫu.
/// Xoay thêm trong hệ cục bộ của xương, SAU tư thế hoạt ảnh. Mảng lệch cỡ thì bỏ phần thừa.
pub fn ap_tay(_nv: &NhanVat, tt: &TrangThai, tu_the: &mut TuThe) {
    for (trs, g) in tu_the.cuc_bo.iter_mut().zip(&tt.xoay_tay) {
        if *g != [0.0; 3] {
            let them = Quat::from_euler(EulerRot::XYZ, g[0].to_radians(), g[1].to_radians(), g[2].to_radians());
            trs.r = (trs.r * them).normalize();
        }
    }
    for (ra, tay) in tu_the.hinh.iter_mut().zip(&tt.hinh_tay) {
        if let Some(v) = tay {
            *ra = *v;
        }
    }
}

/// Bảng tra tên → chỉ số (tên trùng thì lấy cái đầu tiên).
fn bang_ten<'a>(ten: impl Iterator<Item = &'a str>) -> HashMap<&'a str, usize> {
    let mut b = HashMap::new();
    for (i, t) in ten.enumerate() {
        b.entry(t).or_insert(i);
    }
    b
}

impl TrangThai {
    /// File được nạp lại (cùng nhân vật, bản mới): `self` là trạng thái vừa tạo cho `nv_moi`,
    /// chép từ `cu` những gì còn hợp lệ. Mọi thứ gắn với xương / nút gạt / hoạt ảnh được dò theo TÊN.
    pub fn ke_thua(&mut self, cu: &TrangThai, nv_cu: &NhanVat, nv_moi: &NhanVat) {
        self.khop(nv_moi);
        self.phat = cu.phat;
        self.toc_do = cu.toc_do;
        self.hien_xuong = cu.hien_xuong;
        self.khung_day = cu.khung_day;
        self.loc_ten = cu.loc_ten.clone();
        self.loc_hinh = cu.loc_hinh.clone();

        // hoạt ảnh: cũ đang nghỉ thì vẫn nghỉ; tên còn thì giữ cả thời điểm; tên mất thì để mặc định của bản mới
        match cu.hoat_anh.and_then(|i| nv_cu.hoat_anh.get(i)) {
            None => (self.hoat_anh, self.giay) = (None, 0.0),
            Some(h_cu) => {
                if let Some(j) = nv_moi.hoat_anh.iter().position(|h| h.ten == h_cu.ten) {
                    self.hoat_anh = Some(j);
                    let dai = nv_moi.hoat_anh[j].dai_giay();
                    self.giay = if dai > 0.0 { cu.giay.rem_euclid(dai) } else { 0.0 };
                }
            }
        }

        let xuong_moi = bang_ten(nv_moi.xuong.iter().map(|x| x.ten.as_str()));
        for (i, x) in nv_cu.xuong.iter().enumerate() {
            let Some(&j) = xuong_moi.get(x.ten.as_str()) else { continue };
            if let Some(g) = cu.xoay_tay.get(i) {
                self.xoay_tay[j] = *g;
            }
            if let Some(gap) = cu.xuong_gap.get(i) {
                self.xuong_gap[j] = *gap;
            }
            if cu.xuong_chon == Some(i) {
                self.xuong_chon = Some(j);
            }
        }

        let hinh_moi = bang_ten(nv_moi.hinh.iter().map(|h| h.ten.as_str()));
        for (k, h) in nv_cu.hinh.iter().enumerate() {
            if let (Some(&j), Some(v)) = (hinh_moi.get(h.ten.as_str()), cu.hinh_tay.get(k)) {
                self.hinh_tay[j] = *v;
            }
        }
    }
}
