//! Va chạm theo ĐOẠN xương (phần của TOC-3.6, đường mới — `buoc` cũ không gọi): sau khi đuôi đã ra ngoài
//! collider (`va_cham_khop_d`), đoạn đầu→đuôi vẫn có thể cắt qua collider lồi (dây cung qua đầu/vai). Với mỗi
//! hình, lấy cặp điểm gần nhất giữa đoạn xương và lõi hình (đoạn–đoạn, f64); nếu khoảng hở của điểm ở tham số
//! t trên đoạn < 0 → xoay đoạn quanh đầu: dời đuôi theo pháp tuyến một lượng hở/t (đòn bẩy), kéo lại đúng l0.
//! Bỏ qua điểm sát đầu (t < `T_TOI_THIEU`: đầu xương không dời được) và hình chứa chính đầu xương. Tối đa
//! `SO_LUOT` lượt, tất định, không cấp phát; đầu vào không hữu hạn → trả nguyên.

use crate::do_dai::giu_do_dai_d;
use crate::hinh_hoc::{hinh_nhom, loi_gan};
use crate::kieu::{DVec3, VaChamTheGioi};
use xuong_kieu::kieu::HinhVaCham;

pub const SO_LUOT: usize = 3;
pub const T_TOI_THIEU: f64 = 0.1;

/// Lõi hình (a, b, R) f64.
#[inline]
fn loi(h: &HinhVaCham) -> (DVec3, DVec3, f64) {
    match h {
        HinhVaCham::Cau(c) => (c.tam.as_dvec3(), c.tam.as_dvec3(), c.r as f64),
        HinhVaCham::VienNang(v) => (v.a.as_dvec3(), v.b.as_dvec3(), v.r as f64),
    }
}

/// Tham số (s, t) của cặp điểm gần nhất giữa đoạn p1–q1 và p2–q2 (Ericson, Real-Time Collision Detection 5.1.9).
#[inline]
pub fn gan_nhat_doan(p1: DVec3, q1: DVec3, p2: DVec3, q2: DVec3) -> (f64, f64) {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    const EPS: f64 = 1e-18;
    if a <= EPS && e <= EPS {
        return (0.0, 0.0);
    }
    if a <= EPS {
        return (0.0, (f / e).clamp(0.0, 1.0));
    }
    let c = d1.dot(r);
    if e <= EPS {
        return ((-c / a).clamp(0.0, 1.0), 0.0);
    }
    let b = d1.dot(d2);
    let den = a * e - b * b;
    let mut s = if den > EPS { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e;
    if t < 0.0 {
        t = 0.0;
        s = (-c / a).clamp(0.0, 1.0);
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) / a).clamp(0.0, 1.0);
    }
    (s, t)
}

/// Đẩy ĐOẠN `dau`→`duoi` (dài `l0`) ra khỏi các collider thuộc `nhom` với bán kính `r_cham` (xem đầu tệp).
/// Kết quả luôn cách `dau` đúng `l0` (sai số f64).
pub fn day_doan(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> DVec3 {
    day_doan_tren(dau, duoi, l0, r_cham, || hinh_nhom(vc, nhom))
}

/// Như `day_doan` nhưng trên danh sách hình `ds` (chỉ số vào `vc.hinh`, giữ thứ tự) — dùng với `loc_gan`:
/// hình bị lọc ra là hình `day_doan` vẫn bỏ qua, nên kết quả trùng từng bit.
pub(crate) fn day_doan_ds(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, vc: &VaChamTheGioi, ds: &[u32]) -> DVec3 {
    day_doan_tren(dau, duoi, l0, r_cham, || ds.iter().filter_map(|&i| vc.hinh.get(i as usize)))
}

#[inline]
fn day_doan_tren<'a, I: Iterator<Item = &'a HinhVaCham>>(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, hinh: impl Fn() -> I) -> DVec3 {
    if !(dau.is_finite() && duoi.is_finite() && l0 > 0.0) {
        return duoi;
    }
    let rc = r_cham as f64;
    let mut p = duoi;
    for _ in 0..SO_LUOT {
        let mut doi = false;
        let (giua, nua) = (0.5 * (dau + p), 0.5 * l0);
        for h in hinh() {
            // Lọc nhanh: cầu bao đoạn (tâm giữa đoạn, bán kính l0/2) không chạm hình → bỏ.
            let (qg, rg) = loi_gan(giua, h);
            if (giua - qg).length() - rg - rc > nua {
                continue;
            }
            let (a, b, r) = loi(h);
            let (s, t) = gan_nhat_doan(dau, p, a, b);
            if s < T_TOI_THIEU {
                continue;
            }
            let (x, q) = (dau + (p - dau) * s, a + (b - a) * t);
            let v = x - q;
            let d = v.length();
            let ho = d - r - rc;
            // Hình chứa chính đầu xương: không sửa được bằng xoay → bỏ.
            let (q0, _) = loi_gan(dau, h);
            if ho < -1e-9 && d > 1e-12 && (dau - q0).length() >= r + rc {
                let moi = giu_do_dai_d(dau, p + v / d * (-ho / s), l0);
                if moi.is_finite() {
                    p = moi;
                    doi = true;
                }
            }
        }
        if !doi {
            break;
        }
    }
    p
}
