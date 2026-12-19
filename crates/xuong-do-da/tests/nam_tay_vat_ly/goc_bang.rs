//! Góc (xoắn, gập, dạng) theo ĐÚNG định nghĩa của `xuong-dong/src/gioi_han.rs` (đọc lại từ đó, tự viết):
//! d = hướng xương nghỉ; trục gập g = d × f (f = hướng NgonCai = lòng bàn − 0,6·TRUOC với ngón cái, `LongBan` với ngón dài;
//! dự phòng nếu |d × f| < 0,3); trục dạng a = ±(d × g), dấu chọn để g·LEN ≥ 0 → a = d × g; tách w = swing · twist
//! (twist quanh d, áp trước); gập = v·g, dạng = v·a với v = véc-tơ xoay của swing. TRUOC = +Z, LEN = +Y, bên phải gương.
//! Bảng giới hạn: `xuong-dong/src/gioi_han_bang.rs` dòng 86–88 (ngón cái) và 90–94 (4 ngón dài, ngoài vùng dùng ở đây).
use crate::ctx::Ca;
use xuong_kieu::kieu::*;

/// (xoắn, gập, dạng) giới hạn độ của CMC, MCP, IP ngón cái (dòng 86–88).
pub const GH_CAI: [[(f64, f64); 3]; 3] = [
    [(-30.0, 30.0), (-20.0, 50.0), (-40.0, 40.0)],
    [(-15.0, 15.0), (-10.0, 60.0), (-15.0, 15.0)],
    [(-10.0, 10.0), (-20.0, 80.0), (-10.0, 10.0)],
];
/// MCP / PIP / DIP ngón dài.
pub const GH_DAI: [[(f64, f64); 3]; 3] = [
    [(-10.0, 10.0), (-30.0, 90.0), (-20.0, 20.0)],
    [(-5.0, 5.0), (-5.0, 100.0), (-5.0, 5.0)],
    [(-5.0, 5.0), (-10.0, 90.0), (-5.0, 5.0)],
];

/// (R0, d, g, a) của xương `b` ở tư thế nghỉ.
pub fn truc_bang(ca: &Ca, b: usize, cai: bool) -> (DMat3, DVec3, DVec3, DVec3) {
    let n = ca.nv.khung.xuong[b].nghi.as_dmat4();
    let (y, z0) = (n.y_axis.truncate().normalize(), n.z_axis.truncate());
    let z = (z0 - z0.dot(y) * y).normalize();
    let r0 = DMat3::from_cols(y.cross(z), y, z);
    let bs = if ca.ben[b] == 1 { -1.0 } else { 1.0 };
    let truoc = DVec3::Z;
    let lb = y.cross(truoc).normalize() * bs;
    let f = if cai { (lb - 0.6 * truoc).normalize() } else { lb };
    let mut g = y.cross(f);
    if g.length() < 0.3 {
        let g2 = y.cross(lb);
        if g2.length() > g.length() { g = g2 }
    }
    let g = g.normalize();
    let a = y.cross(g);
    (r0, y, g, if g.dot(DVec3::Y) >= 0.0 { a } else { -a })
}

/// Góc (xoắn, gập, dạng) độ của độ lệch cục bộ `q` của xương `b`.
pub fn goc_bang(ca: &Ca, b: usize, q: Quat, cai: bool) -> [f64; 3] {
    let (r0, y, g, a) = truc_bang(ca, b, cai);
    let v = r0 * DVec3::new(q.x as f64, q.y as f64, q.z as f64);
    let mut w = DQuat::from_xyzw(v.x, v.y, v.z, q.w as f64).normalize();
    if w.w < 0.0 { w = -w }
    let p = DVec3::new(w.x, w.y, w.z).dot(y);
    let nn = w.w.hypot(p);
    let tw = DQuat::from_xyzw(y.x * p / nn, y.y * p / nn, y.z * p / nn, w.w / nn);
    let sw = w * tw.conjugate();
    let sw = if sw.w < 0.0 { -sw } else { sw };
    let vv = DVec3::new(sw.x, sw.y, sw.z);
    let vr = if vv.length() < 1e-300 { DVec3::ZERO } else { vv * (2.0 * vv.length().atan2(sw.w) / vv.length()) };
    [(2.0 * p.atan2(w.w)).to_degrees(), vr.dot(g).to_degrees(), vr.dot(a).to_degrees()]
}

/// Trục bảng của một xương: (R0, d, g, a).
pub type Truc = (DMat3, DVec3, DVec3, DVec3);

/// Độ lệch cục bộ (f32) có đúng (xoắn, gập, dạng) độ theo trục bảng `tr`.
pub fn q_tu_truc(tr: &Truc, tgd: [f64; 3]) -> Quat {
    let (r0, y, g, a) = *tr;
    let sw = DQuat::from_scaled_axis(g * tgd[1].to_radians() + a * tgd[2].to_radians());
    let w = sw * DQuat::from_axis_angle(y, tgd[0].to_radians());
    let v = r0.transpose() * DVec3::new(w.x, w.y, w.z);
    Quat::from_xyzw(v.x as f32, v.y as f32, v.z as f32, w.w as f32)
}

/// Mức vượt giới hạn (độ, ≥ 0) lớn nhất của ba thành phần.
pub fn vuot(g: [f64; 3], gh: [(f64, f64); 3]) -> f64 {
    (0..3).map(|i| (gh[i].0 - g[i]).max(g[i] - gh[i].1).max(0.0)).fold(0.0, f64::max)
}
