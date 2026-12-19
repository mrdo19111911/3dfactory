//! Ngón cái của tư thế `nam_tay` (đợt 13, đổi cổng da): 3 khớp CMC / MCP / IP đặt bằng góc (xoắn, gập, dạng) theo ĐÚNG
//! định nghĩa trục của bảng giới hạn `xuong-dong/src/gioi_han.rs` (+ `gioi_han_bang.rs` dòng 86–88). 4 ngón dài giữ như cũ.
//!
//! Định nghĩa trục (chép từ bảng, khung NGHỈ của xương): d = hướng xương; lòng bàn lb = ben·(d × TRUOC), TRUOC = +Z, ben = −1
//! bên phải; f = (lb − 0,6·TRUOC) chuẩn hoá; trục gập g = d × f (dự phòng d × lb nếu |d × f| < 0,3); trục dạng a = ±(d × g),
//! dấu để g·LEN ≥ 0 → a = d × g, ngược lại −(d × g). Phép xoay (thế giới, lúc nghỉ) w = swing · twist: twist quanh d góc xoắn
//! (áp trước), swing = exp(g·gập + a·dạng). Độ lệch cục bộ = (R0ᵀ·phần véc-tơ của w, w.w), R0 = khung nghỉ (cột: y×z, y, z).
//! Đúng từng bit như cách dựng của thước kiểm `tests/nam_tay_vat_ly/goc_bang.rs::q_tu_truc` (`Tay::ap_dung`).
//! Tay phải = gương: (−xoắn, gập, dạng) với trục của bên phải (gương giữ gập/dạng, đổi dấu xoắn).
//!
//! Vì sao đổi (lý do chọn điểm, ghi theo biên bản kiểm độc lập vòng 3, thước `tests/kiem_nam_tay3.rs`):
//! - Tư thế CŨ (`nam_tay_cu`: ngón cái quanh Y(Metacarpal) × Y(Proximal) 20/35/45°) tự xuyên ở mức XƯƠNG: capsule cái–trỏ
//!   −17,3 mm (cái–giữa −12,7, cái–nhẫn −8,2); da ngón cái xuyên da ngón khác ~508 cặp tam giác. Không lớp da nào sửa được.
//! - Điểm MỚI ("trung vị + p75", tìm không chấm da): không xuyên xương với cả bán kính trung vị lẫn p75 (hở cái nhỏ nhất,
//!   cấu hình mặc định: trung vị +4,73, ×1,15 +2,51, p75 +0,11 mm); 0 cặp tam giác da cái xuyên da ngón; trong giới hạn
//!   bảng (vượt 0,000°); lệch gương 0,000 mm; đầu cái → mặt đốt giữa 11,4 mm (kém kín hơn điểm hở 1 mm khoảng 3,7 mm —
//!   chấp nhận để có biên an toàn với p75). KHÔNG chọn theo điểm chấm da của cổng.
//!   Tư thế cũ vẫn dựng được bằng tên `nam_tay_cu` (để biên bản so cũ/mới).

use super::dung::{ben, Dung};
use super::LoiTuThe;
use xuong_kieu::kieu::*;
use TenVrm as V;

/// (xoắn, gập, dạng) độ của CMC, MCP, IP ngón cái TRÁI (điểm "trung vị + p75" của `kiem_nam_tay3::TV_P75`).
pub const GOC_CAI_TRAI: [[f64; 3]; 3] = [[11.6926, -0.1880, -38.8203], [-0.1100, 30.9677, 0.0352], [-8.1891, 47.2693, -6.8634]];

/// 3 xương ngón cái (khai bên trái): CMC (Metacarpal), MCP (Proximal), IP (Distal).
pub const CAI: [V; 3] = [V::LeftThumbMetacarpal, V::LeftThumbProximal, V::LeftThumbDistal];

/// Trục bảng của một xương ở tư thế nghỉ: (R0, d, g, a).
pub type TrucBang = (DMat3, DVec3, DVec3, DVec3);

/// Trục (xoắn d, gập g, dạng a) của bảng giới hạn cho xương ngón cái có khung nghỉ `nghi`; `phai` = bên phải.
pub fn truc_bang_cai(nghi: &Mat4, phai: bool) -> TrucBang {
    let n = nghi.as_dmat4();
    let (y, z0) = (n.y_axis.truncate().normalize(), n.z_axis.truncate());
    let z = (z0 - z0.dot(y) * y).normalize();
    let r0 = DMat3::from_cols(y.cross(z), y, z);
    let bs = if phai { -1.0 } else { 1.0 };
    let truoc = DVec3::Z;
    let lb = y.cross(truoc).normalize() * bs;
    let f = (lb - 0.6 * truoc).normalize();
    let mut g = y.cross(f);
    if g.length() < 0.3 {
        let g2 = y.cross(lb);
        if g2.length() > g.length() {
            g = g2
        }
    }
    let g = g.normalize();
    let a = y.cross(g);
    (r0, y, g, if g.dot(DVec3::Y) >= 0.0 { a } else { -a })
}

/// (độ lệch cục bộ f32, trục thế giới lúc nghỉ, góc rad) có đúng (xoắn, gập, dạng) độ theo trục bảng `tr`.
pub fn q_tu_truc_bang(tr: &TrucBang, tgd: [f64; 3]) -> (Quat, DVec3, f64) {
    let (r0, y, g, a) = *tr;
    let sw = DQuat::from_scaled_axis(g * tgd[1].to_radians() + a * tgd[2].to_radians());
    let w = sw * DQuat::from_axis_angle(y, tgd[0].to_radians());
    let v = r0.transpose() * DVec3::new(w.x, w.y, w.z);
    let (truc, goc) = w.to_axis_angle();
    (Quat::from_xyzw(v.x as f32, v.y as f32, v.z as f32, w.w as f32), truc, goc)
}

/// Góc bên `phai` từ góc tay trái (gương: đổi dấu xoắn).
pub fn goc_ben(phai: bool) -> [[f64; 3]; 3] {
    GOC_CAI_TRAI.map(|[x, g, d]| [if phai { -x } else { x }, g, d])
}

impl<'a> Dung<'a> {
    /// Ngón cái MỚI của nắm tay (mỗi xương đặt một lần, độ lệch so với cha) + vùng đo 3 khớp.
    pub(super) fn nam_tay_cai(&mut self, phai: bool) -> Result<(), LoiTuThe> {
        let goc = goc_ben(phai);
        for (i, t) in CAI.into_iter().enumerate() {
            let b = self.x(ben(t, phai))?;
            let tr = truc_bang_cai(&self.k.xuong[b].nghi, phai);
            let (q, truc, g) = q_tu_truc_bang(&tr, goc[i]);
            self.dat_lech(b, q, truc, g);
            self.vung(&[ben(t, phai)])?;
        }
        Ok(())
    }
}
