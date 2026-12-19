//! ỨNG VIÊN tư thế `vai_<góc>` CÓ NHỊP VAI–CÁNH TAY (đợt 13; cổng CHƯA gọi — `dat.rs`/`bo_17` y nguyên từng bit).
//!
//! Luật (chung theo khung, không tên model): nâng cánh tay E (độ, so với buông thẳng −y, đo trên hướng đầu cánh tay →
//! đầu cẳng tay) chia thành phần đòn/bả vai S(E) và phần ổ chảo–cánh tay E − S(E), với
//!   S(E) = `PHAN_DON_NHIP` · max(0, E − `NGUONG_NHIP_DO`) = (E − 30°)/3,
//! tức 30° đầu do ổ chảo–cánh tay ("pha đặt"), sau đó tỉ lệ ổ chảo–cánh tay : bả vai = 2 : 1 (Inman, Saunders & Abbott
//! 1944, "Observations on the function of the shoulder joint", JBJS 26:1–30; tỉ lệ 2:1 cũng dùng trong Kapandji t.1).
//! Nghỉ của khung đã có E0 (dáng A) → xương đòn quay S(E) − S(E0) so với nghỉ, cánh tay quay phần còn lại, cả hai quanh
//! CÙNG trục (hướng cánh tay × lên, như `dung::vai`) nên hướng cánh tay cuối vẫn nâng đúng E (đúng nghĩa ô).
//! Antonia (E0 = 36,9°): vai 150° → đòn 37,7°, cánh tay/đòn 75,4°; vai 90° → đòn 17,7° (KHÔNG áp ở lượt này).
//! Trong VRM, xương `Shoulder` gánh cả đòn lẫn bả vai. Đối chiếu `xuong-dong/src/xuong_don.rs` (nhịp của chuyển động:
//! 0,15 sau 45°, trần 35°, xoay ra sau sau 120°) — luật ở đây theo giải phẫu 2:1 vì ô đo "nâng 150° thật".
//!
//! Đo góc theo ĐÚNG định nghĩa `xuong-dong/src/gioi_han.rs` (`truc_khop_d`, `tach_swing_twist`, `goc_the_gioi`) và bảng
//! `xuong-dong/src/gioi_han_bang.rs` (xương đòn: xoắn ±45, gập = nâng −10…40, dạng = đưa trước ±20; cánh tay: xoắn
//! −90…70, gập −60…170, dạng −90…140; bên phải gương: xoắn (−max, −min)). `xuong-do-da` không phụ thuộc `xuong-dong`
//! nên CHÉP định nghĩa ở đây (test tự kiểm trong `tests/vai_nhip_cong.rs`).

use super::dung::{ben, moi, xong};
use super::{LoiTuThe, TuTheChuan};
use xuong_kieu::kieu::*;
use TenVrm as V;

/// Nâng đầu (độ) chỉ do ổ chảo–cánh tay.
pub const NGUONG_NHIP_DO: f64 = 30.0;
/// Phần của đòn/bả vai trong phần nâng vượt ngưỡng (2 : 1 → 1/3).
pub const PHAN_DON_NHIP: f64 = 1.0 / 3.0;

/// Phần đòn/bả vai S(E) (độ) ở nâng `nang_do`.
pub fn phan_nhip_do(nang_do: f64) -> f64 {
    PHAN_DON_NHIP * (nang_do - NGUONG_NHIP_DO).max(0.0)
}

/// Dựng tư thế ứng viên `vai_<goc_do>` (tên trùng ô cổng; vùng đo chỉ cánh tay như ô cũ). Thiếu xương → lỗi.
pub fn vai_nhip(k: &BoKhung, goc_do: f64) -> Result<TuTheChuan, LoiTuThe> {
    let mut d = moi(k, format!("vai_{goc_do}"));
    for phai in [false, true] {
        let (ct, cg, dn) = (ben(V::LeftUpperArm, phai), ben(V::LeftLowerArm, phai), ben(V::LeftShoulder, phai));
        let (b, bd) = (d.x(ct)?, d.x(dn)?);
        let huong = (d.k.dau(d.x(cg)?) - d.k.dau(b)).as_dvec3().normalize();
        let e0 = huong.angle_between(-DVec3::Y).to_degrees();
        let truc = huong.cross(DVec3::Y);
        let truc = if truc.length() > 1e-9 { truc } else { DVec3::Z * huong.x.signum() };
        let don = phan_nhip_do(goc_do) - phan_nhip_do(e0);
        d.xoay(bd, truc, don.to_radians());
        d.xoay(b, truc, (goc_do - e0 - don).to_radians());
        d.vung(&[ct])?;
    }
    Ok(xong(d, true))
}

/// `vai_nhip` cho nhân vật (nút gạt = 0), như `bo_ten`.
pub fn vai_nhip_nv(nv: &NhanVat, goc_do: f64) -> Result<TuTheChuan, LoiTuThe> {
    let mut t = vai_nhip(&nv.khung, goc_do)?;
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    Ok(t)
}

/// Nâng đòn (độ, so với nghỉ) theo đúng luật `xuong-dong/src/xuong_don.rs::goc_don` (chép hằng vì `xuong-do-da` không
/// phụ thuộc `xuong-dong`): 0,15 phần nâng vượt 45°, dốc mượt C¹ 30°, trần 35°. Antonia 150° (E0 36,9°) → 13,5°.
/// (Phần "lăn ra sau" `goc_lan` của `xuong_don` — 2,6° ở 150° — KHÔNG áp ở đây.)
pub fn don_xuong_dong_do(nang_do: f64, nang_nghi_do: f64) -> f64 {
    const PHAN: f64 = 0.15;
    const NGUONG: f64 = 45.0;
    const MEM: f64 = 30.0;
    const TRAN: f64 = 35.0;
    let mem = |x: f64| {
        let x = x.max(0.0);
        if x < MEM { x * x / (2.0 * MEM) } else { x - MEM / 2.0 }
    };
    (PHAN * (mem(nang_do - NGUONG) - mem(nang_nghi_do - NGUONG))).min(TRAN)
}

/// Nâng nghỉ E0 (độ, so với buông) của cánh tay bên `phai`.
pub fn nang_nghi_do(k: &BoKhung, phai: bool) -> Option<f64> {
    let (ct, cg) = (k.vrm_xuong(ben(V::LeftUpperArm, phai))?, k.vrm_xuong(ben(V::LeftLowerArm, phai))?);
    Some((k.dau(cg) - k.dau(ct)).as_dvec3().normalize().angle_between(-DVec3::Y).to_degrees())
}

/// Như `vai_nhip` nhưng MỨC NHỊP cho thẳng: đòn quay `don_do` độ so với nghỉ (0 = chỉ cánh tay, như ô cổng cũ),
/// cánh tay phần còn lại để tổng nâng vẫn `goc_do`; cùng trục với `vai_nhip`. Tên ô `vai_<goc_do>`.
pub fn vai_nhip_muc(k: &BoKhung, goc_do: f64, don_do: f64) -> Result<TuTheChuan, LoiTuThe> {
    let mut d = moi(k, format!("vai_{goc_do}"));
    for phai in [false, true] {
        let (ct, cg, dn) = (ben(V::LeftUpperArm, phai), ben(V::LeftLowerArm, phai), ben(V::LeftShoulder, phai));
        let (b, bd) = (d.x(ct)?, d.x(dn)?);
        let huong = (d.k.dau(d.x(cg)?) - d.k.dau(b)).as_dvec3().normalize();
        let e0 = huong.angle_between(-DVec3::Y).to_degrees();
        let truc = huong.cross(DVec3::Y);
        let truc = if truc.length() > 1e-9 { truc } else { DVec3::Z * huong.x.signum() };
        if don_do != 0.0 {
            d.xoay(bd, truc, don_do.to_radians());
        }
        d.xoay(b, truc, (goc_do - e0 - don_do).to_radians());
        d.vung(&[ct])?;
    }
    Ok(xong(d, true))
}

/// `vai_nhip_muc` cho nhân vật (nút gạt = 0).
pub fn vai_nhip_muc_nv(nv: &NhanVat, goc_do: f64, don_do: f64) -> Result<TuTheChuan, LoiTuThe> {
    let mut t = vai_nhip_muc(&nv.khung, goc_do, don_do)?;
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    Ok(t)
}

/// Giới hạn bảng (độ) bên TRÁI: [xoắn, gập, dạng] — chép `gioi_han_bang::dong_ben` dòng 0 (đòn) và 1 (cánh tay).
pub const GH_DON: [(f64, f64); 3] = [(-45.0, 45.0), (-10.0, 40.0), (-20.0, 20.0)];
pub const GH_TAY: [(f64, f64); 3] = [(-90.0, 70.0), (-60.0, 170.0), (-90.0, 140.0)];

/// Giới hạn theo bên (phải: xoắn gương).
pub fn gioi_han(gh: [(f64, f64); 3], phai: bool) -> [(f64, f64); 3] {
    if phai { [(-gh[0].1, -gh[0].0), gh[1], gh[2]] } else { gh }
}

/// Hướng tham chiếu (chép `gioi_han_bang::HuongTc` cần cho vai).
#[derive(Clone, Copy)]
enum Huong { Truoc, Len, NgoaiLen }

fn huong_tg(h: Huong, b: f64) -> DVec3 {
    match h {
        Huong::Truoc => DVec3::Z,
        Huong::Len => DVec3::Y,
        Huong::NgoaiLen => DVec3::X * b + DVec3::Y,
    }
}

/// `huong::truc_chuan`: trực chuẩn giữ Y, rồi Z.
fn truc_chuan(m: DMat3) -> DMat3 {
    let Some(y) = m.y_axis.try_normalize() else { return m };
    let Some(z) = (m.z_axis - m.z_axis.dot(y) * y).try_normalize() else { return m };
    DMat3::from_cols(y.cross(z), y, z)
}

/// `gioi_han::truc_khop_d` → (xoắn d, gập g, dạng a).
fn truc_khop(d: DVec3, (f, f2, l): (Huong, Huong, Huong), b: f64) -> [DVec3; 3] {
    let mut g = d.cross(huong_tg(f, b));
    if g.length() < 0.3 {
        let g2 = d.cross(huong_tg(f2, b));
        if g2.length() > g.length() {
            g = g2;
        }
    }
    let g = g.try_normalize().unwrap_or_else(|| d.any_orthonormal_vector());
    let a = d.cross(g);
    [d, g, if g.dot(huong_tg(l, b)) >= 0.0 { a } else { -a }]
}

/// `gioi_han::goc_the_gioi` (tách swing–twist, véc-tơ xoay của swing): [xoắn, gập, dạng] độ.
fn goc_the_gioi(w: DQuat, [d, g, a]: [DVec3; 3]) -> [f64; 3] {
    let q = if w.w < 0.0 { -w } else { w };
    let p = q.xyz().dot(d);
    let n = q.w.hypot(p);
    let (sw, mut tau) = if n < 1e-15 { (q, 0.0) } else {
        let tw = DQuat::from_xyzw(d.x * p / n, d.y * p / n, d.z * p / n, q.w / n);
        (q * tw.conjugate(), 2.0 * p.atan2(q.w))
    };
    if tau <= -std::f64::consts::PI {
        tau += std::f64::consts::TAU;
    }
    let sw = if sw.w < 0.0 { -sw } else { sw };
    let v = sw.xyz();
    let v = if v.length() < 1e-300 { DVec3::ZERO } else { v * (2.0 * v.length().atan2(sw.w) / v.length()) };
    [tau.to_degrees(), v.dot(g).to_degrees(), v.dot(a).to_degrees()]
}

/// [xoắn, gập, dạng] (độ) của độ lệch cục bộ `q` xương `i` theo định nghĩa `gioi_han::goc_khop` (nhánh không bản lề).
fn goc_khop(k: &BoKhung, i: usize, q: Quat, tc: (Huong, Huong, Huong), phai: bool) -> [f64; 3] {
    let r0 = truc_chuan(DMat3::from_mat4(k.xuong[i].nghi.as_dmat4()));
    let q = q.as_dquat();
    let v = r0 * q.xyz();
    let w = DQuat::from_xyzw(v.x, v.y, v.z, q.w).normalize();
    goc_the_gioi(w, truc_khop(r0.y_axis.normalize(), tc, if phai { -1.0 } else { 1.0 }))
}

/// Góc một bên của tư thế: nâng cánh tay so với buông (độ, thế giới), góc đòn và góc cánh tay (bảng).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GocVai {
    pub nang_do: f64,
    pub don: [f64; 3],
    pub tay: [f64; 3],
}

impl GocVai {
    /// Độ vượt bảng lớn nhất (0 = trong giới hạn).
    pub fn vuot_do(&self, phai: bool) -> f64 {
        let lo = |x: f64, (a, b): (f64, f64)| (a - x).max(x - b).max(0.0);
        let (gd, gt) = (gioi_han(GH_DON, phai), gioi_han(GH_TAY, phai));
        (0..3).map(|j| lo(self.don[j], gd[j]).max(lo(self.tay[j], gt[j]))).fold(0.0, f64::max)
    }
}

/// Đo `GocVai` bên `phai` của tư thế `tt` trên khung `k`.
pub fn do_goc_vai(k: &BoKhung, tt: &TuTheChuan, phai: bool) -> Result<GocVai, LoiTuThe> {
    let x = |t: V| k.vrm_xuong(ben(t, phai)).ok_or(LoiTuThe::ThieuXuong { tu_the: tt.ten.clone(), xuong: t.ten() });
    let (b, bd, bg) = (x(V::LeftUpperArm)?, x(V::LeftShoulder)?, x(V::LeftLowerArm)?);
    let mut m = Vec::new();
    the_gioi(k, &tt.tu_the, &mut m);
    let huong = (m[bg].w_axis.truncate() - m[b].w_axis.truncate()).as_dvec3().normalize();
    Ok(GocVai {
        nang_do: huong.angle_between(-DVec3::Y).to_degrees(),
        don: goc_khop(k, bd, tt.xoay[bd], (Huong::Len, Huong::Truoc, Huong::Truoc), phai),
        tay: goc_khop(k, b, tt.xoay[b], (Huong::Truoc, Huong::Len, Huong::NgoaiLen), phai),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tự kiểm phần chép của `gioi_han::goc_the_gioi`: xoay thuần quanh trục gập / dạng / xoắn cho đúng một thành phần.
    #[test]
    fn goc_the_gioi_tach_dung_truc() {
        let tr = truc_khop(DVec3::X, (Huong::Len, Huong::Truoc, Huong::Truoc), 1.0);
        for (j, g) in [(1usize, 30.0f64), (2, -15.0), (0, 20.0)] {
            let truc = [tr[0], tr[1], tr[2]][j];
            let r = goc_the_gioi(DQuat::from_axis_angle(truc, g.to_radians()), tr);
            (0..3).for_each(|m| assert!((r[m] - if m == j { g } else { 0.0 }).abs() < 1e-9, "{r:?}"));
        }
        // xoay dương quanh gập của xương đòn trái (d = +x) đưa đầu xương lên (+y).
        assert!((DQuat::from_axis_angle(tr[1], 0.3) * DVec3::X).y > 0.0);
    }

    #[test]
    fn don_theo_xuong_dong() {
        assert!((don_xuong_dong_do(150.0, 36.9) - 13.5).abs() < 1e-9);
        assert_eq!(don_xuong_dong_do(40.0, 36.9), 0.0);
        assert!((don_xuong_dong_do(400.0, 0.0) - 35.0).abs() < 1e-12);
    }

    #[test]
    fn nhip_hai_mot() {
        assert_eq!(phan_nhip_do(20.0), 0.0);
        assert!((phan_nhip_do(150.0) - 40.0).abs() < 1e-12);
        assert!((phan_nhip_do(150.0) - phan_nhip_do(36.9) - (150.0 - 36.9) / 3.0).abs() < 1e-9);
    }
}
