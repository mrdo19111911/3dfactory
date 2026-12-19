//! Kiểm và kẹp giới hạn khớp (một xương / cả chuyển động), tách từ `gioi_han` (chỉ dời chỗ mã).

use super::ban_le::{cong_bu, gh_tuong_doi, truc_do};
use super::{goc_khop_voi, goc_the_gioi, sang_the_gioi, vuot_thanh_phan, TrucDo, TrucKhop, TuyChonDo, DUNG_SAI_DO};
use crate::huong::{q_sang_d, q_sang_f, q_tu_truc_goc_d, xoay_nghi};
use crate::kieu::{BoKhung, ChuyenDong, GioiHanKhop, LoiDong, VuotGioiHan, M3, Q, V3};

/// Chỉ số xương `i` phải < số xương của khung, không thì `LoiDong::NgoaiTam` (không panic).
fn kiem_chi_so(k: &BoKhung, i: usize, ham: &str) -> Result<(), LoiDong> {
    if i < k.so_xuong() {
        Ok(())
    } else {
        Err(LoiDong::NgoaiTam(format!("{ham}: chỉ số xương {i} ngoài phạm vi (khung có {} xương)", k.so_xuong())))
    }
}

/// Như `kiem_xuong` nhưng chỉ số xương ngoài phạm vi → `Err(LoiDong::NgoaiTam)`.
pub fn thu_kiem_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Result<f64, LoiDong> {
    thu_kiem_xuong_voi(k, gh, i, q, TuyChonDo::default())
}

/// Như `thu_kiem_xuong`, theo tuỳ chọn đo `tc`.
pub fn thu_kiem_xuong_voi(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q, tc: TuyChonDo) -> Result<f64, LoiDong> {
    kiem_chi_so(k, i, "kiem_xuong")?;
    // q hoặc góc không hữu hạn → báo vượt ∞ (f64::max nuốt NaN; nhất quán với `kiem_chuyen_dong`).
    if ![q.x, q.y, q.z, q.w].iter().all(|v| v.is_finite()) {
        return Ok(f64::INFINITY);
    }
    let goc = goc_khop_voi(k, gh, i, q, tc);
    if !goc.iter().all(|v| v.is_finite()) {
        return Ok(f64::INFINITY);
    }
    Ok(vuot_thanh_phan(gh, goc).into_iter().fold(0.0, f64::max))
}

/// Số độ vượt giới hạn (0 = trong giới hạn) của độ lệch cục bộ `q` của xương `i`: thành phần vượt nhiều nhất.
/// Chỉ số xương ngoài phạm vi → `f64::INFINITY` (báo vượt, không panic); muốn biết lỗi dùng `thu_kiem_xuong`.
pub fn kiem_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> f64 {
    thu_kiem_xuong(k, gh, i, q).unwrap_or(f64::INFINITY)
}

/// Thuần f64: kẹp độ lệch thế giới `w`; None = đã trong giới hạn (± `DUNG_SAI_DO`).
fn kep_the_gioi(w: Q, tr: &TrucKhop, gh: &GioiHanKhop) -> Option<Q> {
    let goc = goc_the_gioi(w, tr);
    if vuot_thanh_phan(gh, goc).iter().all(|v| *v <= DUNG_SAI_DO) {
        return None;
    }
    let kep = |x: f64, (a, b): (f64, f64)| kep_an_toan(x, a, b).to_radians();
    let tau = kep(goc[0], gh.xoan);
    let mut v = tr.gap * kep(goc[1], gh.gap) + tr.dang * kep(goc[2], gh.dang);
    // Hộp giới hạn chứa gốc ⇒ co v về |v| < π vẫn nằm trong hộp, và tách lại cho đúng v (kẹp lặp lại không đổi).
    let tran = std::f64::consts::PI * (1.0 - 1e-9);
    if v.length() > tran {
        v *= tran / v.length();
    }
    Some(q_tu_truc_goc_d(v) * Q::from_axis_angle(tr.xoan, tau))
}

/// `x.clamp(a, b)` khi a ≤ b; giới hạn hỏng (min > max hoặc NaN) → giữ `x` (thành phần đó không áp giới hạn),
/// không panic như `f64::clamp`.
fn kep_an_toan(x: f64, a: f64, b: f64) -> f64 {
    if a <= b { x.clamp(a, b) } else { x }
}

/// Như `kep_xuong` nhưng chỉ số xương ngoài phạm vi → `Err(LoiDong::NgoaiTam)`.
pub fn thu_kep_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Result<Q, LoiDong> {
    thu_kep_xuong_voi(k, gh, i, q, TuyChonDo::default())
}

/// Như `thu_kep_xuong`, theo tuỳ chọn đo `tc` (kẹp cùng định nghĩa góc với `goc_khop_voi`).
pub fn thu_kep_xuong_voi(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q, tc: TuyChonDo) -> Result<Q, LoiDong> {
    kiem_chi_so(k, i, "kep_xuong")?;
    let r0 = xoay_nghi(k, i);
    let td = truc_do(k, i, gh.ten, tc);
    Ok(kep_the_gioi(sang_the_gioi(r0, q), &td.truc, &gh_tuong_doi(gh, &td)).map_or(q, |w| sang_cuc_bo(r0, w)))
}

/// Kẹp `q` vào giới hạn (kẹp lặp lại không đổi). Trong giới hạn → trả nguyên `q`. Thành phần không vượt giữ nguyên.
/// Chỉ số xương ngoài phạm vi → quaternion NaN (không panic, không lặng lẽ thành số đẹp); muốn biết lỗi dùng
/// `thu_kep_xuong`.
pub fn kep_xuong(k: &BoKhung, gh: &GioiHanKhop, i: usize, q: Q) -> Q {
    thu_kep_xuong(k, gh, i, q).unwrap_or(Q::from_xyzw(f64::NAN, f64::NAN, f64::NAN, f64::NAN))
}

/// Cục bộ từ thế giới: R0ᵀ·w·R0 (như `q_the_gioi_thuan`).
fn sang_cuc_bo(r0: M3, w: Q) -> Q {
    let v = r0.transpose() * V3::new(w.x, w.y, w.z);
    Q::from_xyzw(v.x, v.y, v.z, w.w)
}

/// Các xương của `bang` có trong khung: (chỉ số, giới hạn, R0, trục đo theo `tc`).
fn xuong_co(k: &BoKhung, bang: &[GioiHanKhop], tc: TuyChonDo) -> Vec<(usize, GioiHanKhop, M3, TrucDo)> {
    bang.iter()
        .filter_map(|gh| {
            let i = k.vrm_xuong(gh.ten)?;
            Some((i, *gh, xoay_nghi(k, i), truc_do(k, i, gh.ten, tc)))
        })
        .collect()
}

/// Mọi (xương, khung) vượt giới hạn trong `cd` theo `bang` (xương không có trong bảng/khung bỏ qua), xếp (khung, xương).
/// Quaternion không hữu hạn → báo vượt với `do_vuot = ∞` (clip hỏng không lọt). Ô ngoài `cd.xoay` (clip ngắn hơn
/// F·B) → bỏ qua, không panic.
pub fn kiem_chuyen_dong(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop]) -> Vec<VuotGioiHan> {
    kiem_chuyen_dong_voi(k, cd, bang, TuyChonDo::default())
}

/// Như `kiem_chuyen_dong`, theo tuỳ chọn đo `tc`.
pub fn kiem_chuyen_dong_voi(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop], tc: TuyChonDo) -> Vec<VuotGioiHan> {
    let ds = xuong_co(k, bang, tc);
    let mut ra = Vec::new();
    for f in 0..cd.so_khung {
        for (i, gh, r0, td) in &ds {
            let Some(&q) = cd.xoay.get(cd.o(f, *i)) else { continue };
            let goc = cong_bu(goc_the_gioi(sang_the_gioi(*r0, q_sang_d(q)), &td.truc), td);
            let v = if goc.iter().all(|x| x.is_finite()) {
                vuot_thanh_phan(gh, goc).into_iter().fold(0.0, f64::max)
            } else {
                f64::INFINITY
            };
            if v > DUNG_SAI_DO {
                ra.push(VuotGioiHan { xuong: *i, khung: f, do_vuot: v });
            }
        }
    }
    ra.sort_by_key(|v| (v.khung, v.xuong));
    ra
}

/// Kẹp tại chỗ mọi xương có trong `bang`, mọi khung (ghi lại f32).
pub fn kep_chuyen_dong(k: &BoKhung, cd: &mut ChuyenDong, bang: &[GioiHanKhop]) {
    kep_chuyen_dong_voi(k, cd, bang, TuyChonDo::default())
}

/// Như `kep_chuyen_dong`, theo tuỳ chọn đo `tc`.
pub fn kep_chuyen_dong_voi(k: &BoKhung, cd: &mut ChuyenDong, bang: &[GioiHanKhop], tc: TuyChonDo) {
    for (i, gh, r0, td) in xuong_co(k, bang, tc) {
        let gh = gh_tuong_doi(&gh, &td);
        for f in 0..cd.so_khung {
            let o = cd.o(f, i);
            let Some(&q) = cd.xoay.get(o) else { break };
            if let Some(w) = kep_the_gioi(sang_the_gioi(r0, q_sang_d(q)), &td.truc, &gh) {
                cd.xoay[o] = q_sang_f(sang_cuc_bo(r0, w));
            }
        }
    }
}
