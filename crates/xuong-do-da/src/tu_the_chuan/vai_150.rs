//! Tư thế `vai_150` của cổng có NHỊP VAI–ĐÒN ĐÚNG như chuyển động của app (đợt 13 lượt 3, sửa theo kiểm độc lập).
//!
//! Chép công thức `xuong-dong/src/xuong_don.rs` (`goc_don`, `goc_lan`, `q_don_thuan`, `dat_canh_tay_thuan`; port của
//! `bo_xuong/_dong_khop.py`; `xuong-do-da` không phụ thuộc `xuong-dong` nên chép, hằng ghi kèm nguồn dưới đây):
//! - cánh tay nhận xoay THẾ GIỚI q_tg = trục-góc(d0 × LEN, 150° − E0) (d0 = hướng đầu cánh tay → đầu cẳng tay lúc nghỉ,
//!   E0 = nâng nghỉ của CHÍNH bên đó) — như ô cũ, nên hướng cánh tay cuối nâng đúng 150,000°;
//! - xương đòn: q_don = trục-góc(trục_gập(đòn, LEN), goc_don(150°, E0)) · trục-góc(trục_lăn(đòn), goc_lan(150°, E0)),
//!   đòn = hướng đầu đòn → đầu cánh tay lúc nghỉ; trục_gập(d, LEN) = (d × LEN)/|…|; trục_lăn = ±đòn sao cho xoay dương đưa
//!   phía TRÊN về phía SAU (dấu theo đòn · (LEN × −TRUOC));
//! - cánh tay cục bộ nhận phần còn lại q_don⁻¹ · q_tg (tổng thế giới vẫn q_tg). Cục bộ = (R0ᵀ·phần véc-tơ, w), R0 trực chuẩn.
//! Gương tự nhiên (mỗi bên dùng hướng nghỉ của chính nó). Antonia: nâng đòn 13,5° quanh (đòn × lên) + lăn ra sau 2,55°;
//! độ lớn xoay đòn (trục·góc) 13,738°; theo thước bảng giới hạn đòn [xoắn, nâng, đưa trước] = [∓2,55; 13,50; 0,00]° (trái/phải),
//! cánh tay [∓4,64; 3,60; 99,61]°, vượt bảng 0,000°; tổng nâng cánh tay 150,0000°.
//! Đo theo thước bảng giới hạn (`vai_nhip::do_goc_vai`; số in ở `tests/vai_150_cong.rs`, ghi ở `ke_hoach/bao_cao/da_nen_v6.md`).
//!
//! Vì sao chọn (không theo điểm chấm da): nhất quán với chuyển động thật của `xuong-dong` (app dùng đúng luật này khi giơ
//! tay); trong bảng giới hạn đòn; mức 2:1 (đòn 37,7°, `vai_nhip::vai_nhip`) đã bị kiểm độc lập bác (lật/xuyên gốc cổ, gấp
//! 2,5 lần `xuong_don.rs`). Lượt 2 xoay đòn quanh (CÁNH TAY × lên) và bỏ phần lăn — lệch app 5,45°, đã sửa ở đây.
//! Tư thế cũ (chỉ cánh tay xoay): `vai_150_cu` / `tu_the_chuan::voi_vai_150_cu`.

use super::dung::{ben, Dung};
use super::LoiTuThe;
use std::f64::consts::PI;
use xuong_kieu::kieu::*;
use TenVrm as V;

// Hằng chép từ `xuong-dong/src/xuong_don.rs` (dòng 13–23).
/// Tỉ lệ góc nâng vượt ngưỡng giao cho xương đòn.
pub const PHAN_DON: f64 = 0.15;
pub const NGUONG_VAI: f64 = 45.0 * PI / 180.0;
pub const MEM_VAI: f64 = 30.0 * PI / 180.0;
pub const DON_TOI_DA: f64 = 35.0 * PI / 180.0;
pub const NGUONG_LAN: f64 = 120.0 * PI / 180.0;
pub const PHAN_LAN: f64 = 0.17;
pub const LAN_TOI_DA: f64 = 40.0 * PI / 180.0;

fn mem(x: f64) -> f64 {
    let x = x.max(0.0);
    if x < MEM_VAI { x * x / (2.0 * MEM_VAI) } else { x - MEM_VAI / 2.0 }
}

fn phan(goc: f64, goc_nghi: f64, nguong: f64, ti_le: f64, tran: f64) -> f64 {
    (ti_le * (mem(goc - nguong) - mem(goc_nghi - nguong))).min(tran)
}

/// Nâng đòn (rad) khi cánh tay nâng `goc_nang` (rad, từ buông), so với nghỉ — `xuong_don::goc_don`.
pub fn goc_don(goc_nang: f64, goc_nang_nghi: f64) -> f64 {
    phan(goc_nang, goc_nang_nghi, NGUONG_VAI, PHAN_DON, DON_TOI_DA)
}

/// Đòn xoay ra sau quanh trục dọc (rad) — `xuong_don::goc_lan`.
pub fn goc_lan(goc_nang: f64, goc_nang_nghi: f64) -> f64 {
    phan(goc_nang, goc_nang_nghi, NGUONG_LAN, PHAN_LAN, LAN_TOI_DA)
}

fn goc_nang(d: DVec3) -> f64 {
    (-d.dot(DVec3::Y)).clamp(-1.0, 1.0).acos()
}

/// R0 trực chuẩn (cột: y × z, y, z) của nghỉ — như `xuong_dong::huong::truc_chuan`.
pub fn r0_chuan(nghi: &Mat4) -> DMat3 {
    let m = nghi.as_dmat4();
    let y = m.y_axis.truncate().normalize();
    let z0 = m.z_axis.truncate();
    let z = (z0 - z0.dot(y) * y).normalize();
    DMat3::from_cols(y.cross(z), y, z)
}

fn cuc_bo(r0: DMat3, q: DQuat) -> Quat {
    let v = r0.transpose() * DVec3::new(q.x, q.y, q.z);
    Quat::from_xyzw(v.x as f32, v.y as f32, v.z as f32, q.w as f32)
}

/// (q đòn thế giới, q cánh tay thế giới so với cha, q_tg) của một bên cho tổng nâng `goc_do` (độ), từ các đầu xương nghỉ.
pub fn q_vai_don(dau_don: DVec3, dau_tay: DVec3, dau_khuyu: DVec3, goc_do: f64) -> (DQuat, DQuat, DQuat) {
    let d0 = (dau_khuyu - dau_tay).normalize();
    let e0 = goc_nang(d0);
    let t = d0.cross(DVec3::Y);
    let t = if t.length() > 1e-9 { t.normalize() } else { DVec3::Z * d0.x.signum() };
    let q_tg = DQuat::from_axis_angle(t, goc_do.to_radians() - e0);
    let g = goc_nang(q_tg * d0);
    let don = (dau_tay - dau_don).normalize();
    let lan = if don.dot(DVec3::Y.cross(-DVec3::Z)) >= 0.0 { don } else { -don };
    let q_don = DQuat::from_scaled_axis(don.cross(DVec3::Y).normalize() * goc_don(g, e0)) * DQuat::from_scaled_axis(lan * goc_lan(g, e0));
    (q_don, q_don.conjugate() * q_tg, q_tg)
}

impl<'a> Dung<'a> {
    /// Một bên: đòn + cánh tay như `xuong_don::dat_canh_tay_thuan`; vùng đo chỉ cánh tay (như ô cũ).
    pub(super) fn vai_xuong_don(&mut self, phai: bool, goc_do: f64) -> Result<(), LoiTuThe> {
        let (ct, cg, dn) = (ben(V::LeftUpperArm, phai), ben(V::LeftLowerArm, phai), ben(V::LeftShoulder, phai));
        let (b, bd, bk) = (self.x(ct)?, self.x(dn)?, self.x(cg)?);
        let dau = |i: usize| self.k.dau(i).as_dvec3();
        let (q_don, q_tay, _) = q_vai_don(dau(bd), dau(b), dau(bk), goc_do);
        for (x, q) in [(bd, q_don), (b, q_tay)] {
            let (truc, goc) = q.to_axis_angle();
            self.dat_lech(x, cuc_bo(r0_chuan(&self.k.xuong[x].nghi), q), truc, goc);
        }
        self.vung(&[ct])
    }
}
