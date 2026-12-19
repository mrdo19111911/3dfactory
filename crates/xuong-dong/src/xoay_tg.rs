//! Xoay theo hướng THẾ GIỚI rồi đổi về cục bộ (port `xoay_the_gioi`, `delta_cha`, `dat_delta`,
//! `dat_tinh_tien_tg` của `bo_xuong/_dong_xoay.py`) + FK f64 một khung dùng nội bộ DONG.
//! R0 = phần xoay của nghỉ; D_b = độ lệch thế giới: D_b = D_cha · R0 · q_b · R0ᵀ. Mỗi hàm làm MỘT khung `f`.
//!
//! Hai tầng:
//! - Hàm trên `BoKhung` + `ChuyenDong` (f32): tính f64 bên trong, ép f32 khi ghi vào `cd`.
//! - Hàm THUẦN f64 (`*_thuan`, `KhungD`): không qua f32, dùng khi cần khớp Python tới 1e-9.

use crate::huong::{m4_sang_d, q_sang_d, q_sang_f, sang_d, xoay_nghi};
use crate::kieu::{BoKhung, ChuyenDong, M3, M4, Q, V3};

/// Bộ khung nghỉ f64 (cha + ma trận nghỉ xương → thế giới), cho các hàm thuần f64.
#[derive(Clone, Debug, PartialEq)]
pub struct KhungD {
    pub cha: Vec<Option<usize>>,
    pub nghi: Vec<M4>,
}

impl KhungD {
    /// Đổi từ `BoKhung` (f32 → f64, không làm tròn thêm).
    pub fn tu_khung(k: &BoKhung) -> Self {
        KhungD { cha: k.xuong.iter().map(|x| x.cha).collect(), nghi: k.xuong.iter().map(|x| m4_sang_d(x.nghi)).collect() }
    }

    /// Bản trực chuẩn hoá phần xoay của mọi ma trận nghỉ (giữ đầu xương và hướng cột Y), như `xoay_nghi`.
    pub fn truc_chuan(mut self) -> Self {
        for m in &mut self.nghi {
            let r = crate::huong::truc_chuan(M3::from_mat4(*m));
            *m = M4::from_cols(r.x_axis.extend(0.0), r.y_axis.extend(0.0), r.z_axis.extend(0.0), m.w_axis);
        }
        self
    }

    /// Phần xoay R0 của nghỉ xương `b`.
    pub fn r0(&self, b: usize) -> M3 {
        M3::from_mat4(self.nghi[b])
    }
}

/// Ma trận xoay của quaternion (chuẩn hoá trước, như `q_thanh_ma_tran` Python).
fn mt(q: Q) -> M3 {
    M3::from_quat(q.normalize())
}

/// Ma trận xoay → quaternion đơn vị, w ≥ 0.
fn q_tu_mt(m: &M3) -> Q {
    let q = Q::from_mat3(m).normalize();
    if q.w < 0.0 { -q } else { q }
}

/// Tích dọc chuỗi tổ tiên của `b` (gốc trước): Π R0_a · R(q_a) · R0_aᵀ. Gốc → I.
fn delta_chuoi(cha: impl Fn(usize) -> Option<usize>, r0: impl Fn(usize) -> M3, q: impl Fn(usize) -> Q, b: usize) -> M3 {
    let mut chuoi = Vec::new();
    let mut c = cha(b);
    while let Some(a) = c {
        chuoi.push(a);
        c = cha(a);
    }
    chuoi.iter().rev().fold(M3::IDENTITY, |d, &a| {
        let r = r0(a);
        d * (r * mt(q(a)) * r.transpose())
    })
}

/// Xoay cục bộ ứng với quaternion THẾ GIỚI `q_tg` (so với nghỉ): R0ᵀ · q_tg · R0, viết như Python
/// (phần véc-tơ xoay bởi R0ᵀ, giữ w).
pub fn q_the_gioi_thuan(r0: M3, q_tg: Q) -> Q {
    let v = r0.transpose() * V3::new(q_tg.x, q_tg.y, q_tg.z);
    Q::from_xyzw(v.x, v.y, v.z, q_tg.w)
}

/// Thuần f64: độ lệch thế giới của CHA xương `b`; `xoay` = quaternion cục bộ mọi xương ở một khung.
pub fn delta_cha_thuan(kd: &KhungD, xoay: &[Q], b: usize) -> M3 {
    delta_chuoi(|i| kd.cha[i], |i| kd.r0(i), |i| xoay[i], b)
}

/// Thuần f64: độ lệch thế giới của chính xương `b`.
pub fn delta_thuan(kd: &KhungD, xoay: &[Q], b: usize) -> M3 {
    let r = kd.r0(b);
    delta_cha_thuan(kd, xoay, b) * r * mt(xoay[b]) * r.transpose()
}

/// Thuần f64: quaternion cục bộ mới của xương `b` để độ lệch thế giới của nó bằng `d` (cha đang xoay theo `xoay`).
pub fn q_dat_delta_thuan(kd: &KhungD, xoay: &[Q], b: usize, d: M3) -> Q {
    let r = kd.r0(b);
    let dc = delta_cha_thuan(kd, xoay, b);
    q_tu_mt(&(r.transpose() * dc.transpose() * d * r))
}

/// Thuần f64: lượng cộng vào tịnh tiến (hệ cha nghỉ) ứng với véc-tơ thế giới `v`: gốc → v, không thì R_chaᵀ v.
pub fn tinh_tien_tg_thuan(kd: &KhungD, b: usize, v: V3) -> V3 {
    match kd.cha[b] {
        None => v,
        Some(c) => kd.r0(c).transpose() * v,
    }
}

/// Thuần f64: FK một khung. L0 = nghi[cha]⁻¹·nghi[b]; cục bộ = T(t0 + tinh_tien)·R(R0l·R(xoay));
/// thế giới = thế giới[cha]·cục bộ (như FK của `bo_xuong/dong_hoc.py`).
pub fn fk_thuan(kd: &KhungD, xoay: &[Q], tinh_tien: &[V3]) -> Vec<M4> {
    let mut ra: Vec<M4> = Vec::with_capacity(kd.nghi.len());
    for b in 0..kd.nghi.len() {
        let l0 = match kd.cha[b] {
            Some(c) => kd.nghi[c].inverse() * kd.nghi[b],
            None => kd.nghi[b],
        };
        let r = M3::from_mat4(l0) * mt(xoay[b]);
        let t = l0.w_axis.truncate() + tinh_tien[b];
        let l = M4::from_cols(r.x_axis.extend(0.0), r.y_axis.extend(0.0), r.z_axis.extend(0.0), t.extend(1.0));
        let w = match kd.cha[b] {
            Some(c) => ra[c] * l,
            None => l,
        };
        ra.push(w);
    }
    ra
}

/// Quaternion cục bộ (f64) của mọi xương ở khung `f`.
fn xoay_khung(cd: &ChuyenDong, f: usize) -> Vec<Q> {
    let o = cd.o(f, 0);
    cd.xoay[o..o + cd.so_xuong].iter().map(|q| q_sang_d(*q)).collect()
}

/// Đặt cho xương `b` ở khung `f` phép xoay THÊM cho bởi quaternion thế giới `q_tg` (cha coi như ở nghỉ /
/// mang theo cha): xoay[f, b] = R0ᵀ · q_tg · R0.
pub fn xoay_the_gioi(k: &BoKhung, cd: &mut ChuyenDong, f: usize, b: usize, q_tg: Q) {
    let o = cd.o(f, b);
    cd.xoay[o] = q_sang_f(q_the_gioi_thuan(xoay_nghi(k, b), q_tg));
}

/// Độ lệch thế giới hiện tại của CHA xương `b` ở khung `f` (tích dọc chuỗi tổ tiên, gốc trước). Gốc → I.
pub fn delta_cha(k: &BoKhung, cd: &ChuyenDong, f: usize, b: usize) -> M3 {
    delta_chuoi(|i| k.xuong[i].cha, |i| xoay_nghi(k, i), |i| q_sang_d(cd.xoay[cd.o(f, i)]), b)
}

/// Độ lệch thế giới của chính xương `b` ở khung `f` (= delta_cha · R0 · q_b · R0ᵀ).
pub fn delta(k: &BoKhung, cd: &ChuyenDong, f: usize, b: usize) -> M3 {
    let r = xoay_nghi(k, b);
    delta_cha(k, cd, f, b) * r * mt(q_sang_d(cd.xoay[cd.o(f, b)])) * r.transpose()
}

/// Đặt xoay của xương `b` ở khung `f` để độ lệch thế giới của nó đúng bằng `d`, có tính cha đã xoay.
pub fn dat_delta(k: &BoKhung, cd: &mut ChuyenDong, f: usize, b: usize, d: M3) {
    let r = xoay_nghi(k, b);
    let dc = delta_cha(k, cd, f, b);
    let o = cd.o(f, b);
    cd.xoay[o] = q_sang_f(q_tu_mt(&(r.transpose() * dc.transpose() * d * r)));
}

/// Cộng vào tịnh tiến của xương `b` ở khung `f` véc-tơ thế giới `v` (đổi về hệ cha nghỉ: R_chaᵀ v).
/// Tổ tiên của `b` phải đang đứng yên (như Python).
pub fn dat_tinh_tien_tg(k: &BoKhung, cd: &mut ChuyenDong, f: usize, b: usize, v: V3) {
    let them = match k.xuong[b].cha {
        None => v,
        Some(c) => xoay_nghi(k, c).transpose() * v,
    };
    let o = cd.o(f, b);
    cd.tinh_tien[o] = (sang_d(cd.tinh_tien[o]) + them).as_vec3();
}

/// FK f64 của khung `f`: ma trận xương → thế giới của mọi xương (dài = số xương). Cùng nghĩa với
/// `xuong_kieu::the_gioi_chuyen_dong` nhưng f64 và không cần LOI-2.1.
pub fn the_gioi_d(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Vec<M4> {
    let o = cd.o(f, 0);
    let tt: Vec<V3> = cd.tinh_tien[o..o + cd.so_xuong].iter().map(|t| sang_d(*t)).collect();
    fk_thuan(&KhungD::tu_khung(k), &xoay_khung(cd, f), &tt)
}
