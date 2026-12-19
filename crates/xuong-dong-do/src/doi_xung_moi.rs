//! Thước đối xứng MỚI (DONG-8.1). `ChuanHoaDai` là MẶC ĐỊNH từ 2026-12-12 (cũ → mới, người dùng duyệt qua điều phối);
//! `SoGocKhop` chỉ để chẩn đoán. Không đổi ngưỡng (1 mm, 0,5°). Gọi qua `doi_xung::do_doi_xung_tuy`.
//!
//! - `ChuanHoaDai` (a): mỗi cặp trái/phải, khoảng cách khớp cha→khớp xương (liên kết) của HAI bên được đưa về trung
//!   bình hai bên (chỉ liên kết, giữ hướng; tịnh tiến của clip giữ nguyên), rồi chấm đúng công thức cũ (mm).
//!   Bất đối xứng do chiều dài thanh L≠R (đặc tính nhân vật) bị loại ĐÚNG CHỖ, kể cả khi tay vung xoay nó đi
//!   (khác "trừ vector tĩnh", vốn không triệt hết vì vector lệch bị xoay theo chuỗi). Hướng (độ) = như cũ.
//! - `SoGocKhop` (b): độ = lệch lớn nhất giữa xoay cục bộ xương trái ở f và gương của xoay cục bộ xương phải ở
//!   f+s, biểu diễn theo trục thế giới nghỉ (R0·q·R0ᵀ, góc của phép xoay tương đối); mm = lệch vị trí xương gốc
//!   (hips, không có cha) đã lật gương, cùng công thức dịch chu kỳ như cũ. Không phụ thuộc chiều dài xương.

use crate::doi_xung::cap_doi_xung;
use crate::gia_toc::vi_tri_khop;
use crate::kieu::{BoKhung, ChuyenDong, M3, M4, Q, V3};
use crate::lap_kin::dich_chu_ky;
use xuong_dong::huong::{q_sang_d, sang_d, xoay_nghi};
use xuong_dong::xoay_tg::{fk_thuan, the_gioi_d, KhungD};

fn guong(v: V3) -> V3 {
    V3::new(-v.x, v.y, v.z)
}

/// Dữ liệu chung: số khung, bước lệch pha s, dịch chu kỳ d.
struct Chung {
    n: usize,
    s: usize,
    d: V3,
}

fn chung(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> Chung {
    let n = cd.so_khung;
    let s = (lech_pha * n as f64).round().rem_euclid(n as f64) as usize;
    let d = if cd.lap { dich_chu_ky(cd, &vi_tri_khop(k, cd), k.so_xuong()) } else { V3::ZERO };
    Chung { n, s, d }
}

/// Hệ số co giãn liên kết (khớp cha → khớp xương) từng xương để hai bên bằng trung bình.
fn he_so_lien_ket(k: &BoKhung, kd: &KhungD, cap: &[(usize, usize)]) -> (Vec<f64>, Vec<V3>) {
    let n = k.so_xuong();
    let (mut he, mut l0) = (vec![1.0; n], vec![V3::ZERO; n]);
    for b in 0..n {
        if let Some(c) = kd.cha[b] {
            l0[b] = (kd.nghi[c].inverse() * kd.nghi[b]).w_axis.truncate();
        }
    }
    for &(i, j) in cap {
        let (li, lj) = (l0[i].length(), l0[j].length());
        if kd.cha[i].is_some() && kd.cha[j].is_some() && li > 1e-12 && lj > 1e-12 {
            let m = 0.5 * (li + lj);
            (he[i], he[j]) = (m / li, m / lj);
        }
    }
    (he, l0)
}

/// FK f64 một khung với liên kết đã chuẩn hoá dài.
fn the_gioi_chuan(kd: &KhungD, cd: &ChuyenDong, f: usize, he: &[f64], l0: &[V3]) -> Vec<M4> {
    let o = cd.o(f, 0);
    let ns = cd.so_xuong;
    let xoay: Vec<Q> = cd.xoay[o..o + ns].iter().map(|q| q_sang_d(*q)).collect();
    let tt: Vec<V3> = (0..ns).map(|b| sang_d(cd.tinh_tien[o + b]) + l0[b] * (he[b] - 1.0)).collect();
    fk_thuan(kd, &xoay, &tt)
}

fn hong_nan(v: f64) -> bool {
    !v.is_finite()
}

/// (a) chuẩn hoá chiều dài liên kết; hướng (độ) tính như cũ trên khung gốc.
pub(crate) fn chuan_hoa_dai(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> (f64, f64) {
    let (c, cap) = (chung(k, cd, lech_pha), cap_doi_xung(k));
    let kd = KhungD::tu_khung(k);
    let (he, l0) = he_so_lien_ket(k, &kd, &cap);
    let wc: Vec<Vec<M4>> = (0..c.n).map(|f| the_gioi_chuan(&kd, cd, f, &he, &l0)).collect();
    let wg: Vec<Vec<M4>> = (0..c.n).map(|f| the_gioi_d(k, cd, f)).collect();
    let (mut mp, mut mh, mut hong) = (0.0f64, 0.0f64, false);
    for f in 0..c.n {
        let g = f + c.s;
        if g >= c.n && !cd.lap {
            continue;
        }
        let bu = c.d * ((g / c.n) as f64 - c.s as f64 / c.n as f64);
        for &(i, j) in &cap {
            let lp = (wc[f][i].w_axis.truncate() - guong(wc[g % c.n][j].w_axis.truncate() + bu)).length();
            let (a, b) = (wg[f][i].y_axis.truncate(), guong(wg[g % c.n][j].y_axis.truncate()));
            let lh = a.cross(b).length().atan2(a.dot(b));
            hong |= hong_nan(lp) || hong_nan(lh);
            (mp, mh) = (mp.max(lp), mh.max(lh));
        }
    }
    if hong {
        return (f64::NAN, f64::NAN);
    }
    (mp * 1000.0, mh.to_degrees())
}

/// Xoay cục bộ theo trục thế giới nghỉ: R0 · R(q) · R0ᵀ.
fn xoay_tg_nghi(r0: M3, cd: &ChuyenDong, f: usize, b: usize) -> M3 {
    r0 * M3::from_quat(q_sang_d(cd.xoay[cd.o(f, b)]).normalize()) * r0.transpose()
}

/// Góc (rad) của phép xoay tương đối giữa `a` và gương của `b` (M·b·M).
fn goc_lech(a: M3, b: M3) -> f64 {
    let m = M3::from_diagonal(V3::new(-1.0, 1.0, 1.0));
    let q = Q::from_mat3(&(a.transpose() * m * b * m)).normalize();
    2.0 * q.xyz().length().atan2(q.w.abs())
}

/// (b) so góc khớp + lệch vị trí gốc.
pub(crate) fn so_goc_khop(k: &BoKhung, cd: &ChuyenDong, lech_pha: f64) -> (f64, f64) {
    let (c, cap) = (chung(k, cd, lech_pha), cap_doi_xung(k));
    let r0: Vec<M3> = (0..k.so_xuong()).map(|b| xoay_nghi(k, b)).collect();
    let goc: Vec<usize> = (0..k.so_xuong()).filter(|&b| k.xuong[b].cha.is_none()).collect();
    let w: Vec<Vec<M4>> = (0..c.n).map(|f| the_gioi_d(k, cd, f)).collect();
    // NaN ở bất kỳ xương nào phải lộ ra (xương giữa không vào phép so góc nhưng clip vẫn hỏng).
    let (mut mp, mut mh) = (0.0f64, 0.0f64);
    let mut hong = cd.xoay.iter().any(|q| !q.is_finite()) || cd.tinh_tien.iter().any(|t| !t.is_finite());
    for f in 0..c.n {
        let g = f + c.s;
        if g >= c.n && !cd.lap {
            continue;
        }
        let bu = c.d * ((g / c.n) as f64 - c.s as f64 / c.n as f64);
        for &b in &goc {
            let lp = (w[f][b].w_axis.truncate() - guong(w[g % c.n][b].w_axis.truncate() + bu)).length();
            hong |= hong_nan(lp);
            mp = mp.max(lp);
        }
        for &(i, j) in &cap {
            let lh = goc_lech(xoay_tg_nghi(r0[i], cd, f, i), xoay_tg_nghi(r0[j], cd, g % c.n, j));
            hong |= hong_nan(lh);
            mh = mh.max(lh);
        }
    }
    if hong {
        return (f64::NAN, f64::NAN);
    }
    (mp * 1000.0, mh.to_degrees())
}
