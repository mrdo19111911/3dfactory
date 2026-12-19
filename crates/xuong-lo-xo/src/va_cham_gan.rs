//! Va chạm khớp trên danh sách hình RÚT GỌN của `loc_gan` (tối ưu tốc độ TOC-2.7/3.8) — kết quả trùng
//! `va_cham_khop::va_cham_khop_d` trên cả nhóm, từng bit.
//!
//! - Đường thường: chỉ kiểm "không lấn" trên các hình gần (`LocGan::chon`); hình ngoài danh sách chắc chắn
//!   không lấn S nên kết luận ngưỡng của `min` không đổi.
//! - Đường lấn: danh sách rộng hơn (`LocGan::chon_rong`, thêm `VUNG_THEM` quanh S). Mọi phép đo trên S
//!   (khoảng hở, `BaiToan`) chỉ phụ thuộc hình chạm được S → trùng; khoảng hở âm thì bằng đúng, dương thì
//!   mọi so sánh đều cho cùng kết luận. Riêng `day_ra_dem` (f32) có thể đẩy điểm ra xa S: chép lại đúng
//!   từng phép, theo dõi khoảng cách tới đầu; vượt `l0 + VUNG_THEM − LE_F32` (hình bị bỏ có thể đã tác
//!   động) → bỏ kết quả, chạy lại `va_cham_khop_d` trên cả nhóm.

use crate::hinh_hoc::ho_tren;
use crate::kieu::{DVec3, VaChamTheGioi, Vec3};
use crate::loc_gan::LocGan;
use crate::tim_ngoai::{BaiToan, DUNG_SAI_D};
use crate::do_dai::giu_do_dai_d;
use crate::va_cham_khop::{va_cham_khop_d, va_cham_khop_loi};
use xuong_kieu::kieu::HinhVaCham;
use xuong_va_cham::the_gioi::{day_khoi_hinh, kc_hinh, DUNG_SAI_DAY, SO_LUOT_DAY_TOI_DA};

/// Vùng thêm (m) quanh S của danh sách rút gọn cho đường lấn.
const VUNG_THEM: f64 = 0.05;
/// Lề sai số f32 (m) của phép đẩy `day_ra_dem`.
const LE_F32: f64 = 1e-4;

/// Như `va_cham_khop_d(dau, duoi, l0, r_cham, vc, nhom)` (trùng từng bit) với `gan` đã `chon` cho khớp này
/// (đầu `dau` hữu hạn, cùng `l0`, `r_cham`, `gioi_han`).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn va_cham_khop_gan(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, vc: &VaChamTheGioi, gan: &mut LocGan, gioi_han: f64, nhom: &[u32]) -> (DVec3, bool) {
    let rc = r_cham as f64;
    let p = giu_do_dai_d(dau, duoi, l0);
    if p.is_finite() && ho_tren(p, rc, hinh(vc, gan.ds())).0 >= -DUNG_SAI_D {
        return (p, false);
    }
    gan.chon_rong(dau, l0 + VUNG_THEM, rc, gioi_han);
    let ds = gan.ds();
    let lim = l0 + VUNG_THEM - LE_F32;
    let ho = |x| ho_tren(x, rc, hinh(vc, ds)).0;
    let bt = || BaiToan::moi_tren(dau, l0, rc, vc, nhom, hinh(vc, ds));
    let day = |q| day_ra_ds(q, r_cham, vc, ds, dau, lim);
    va_cham_khop_loi(dau, duoi, l0, ho, bt, day).unwrap_or_else(|| va_cham_khop_d(dau, duoi, l0, r_cham, vc, nhom))
}

/// Các hình theo danh sách chỉ số (giữ thứ tự; chỉ số ngoài phạm vi bỏ qua như `hinh_nhom`).
#[inline]
fn hinh<'a>(vc: &'a VaChamTheGioi, ds: &'a [u32]) -> impl Iterator<Item = &'a HinhVaCham> + 'a {
    ds.iter().filter_map(|&i| vc.hinh.get(i as usize))
}

/// Chép đúng `xuong_va_cham::the_gioi::day_ra_dem(p, r_hat, ..).0` trên `ds`; None nếu có lúc điểm cách
/// `dau` quá `lim` (khi đó hình ngoài `ds` có thể đã đẩy → kết quả không chắc trùng).
fn day_ra_ds(p: Vec3, r_hat: f32, vc: &VaChamTheGioi, ds: &[u32], dau: DVec3, lim: f64) -> Option<Vec3> {
    let xa = |q: Vec3| !((q.as_dvec3() - dau).length() <= lim);
    if xa(p) {
        return None;
    }
    let mut q = p;
    for _ in 0..SO_LUOT_DAY_TOI_DA {
        let mut doi = false;
        for h in hinh(vc, ds) {
            let m = day_khoi_hinh(q, r_hat, h);
            if m != q {
                doi = true;
                if xa(m) {
                    return None;
                }
            }
            q = m;
        }
        if !doi || !hinh(vc, ds).any(|h| kc_hinh(q, h).0 - r_hat < -DUNG_SAI_DAY) {
            return Some(q);
        }
    }
    Some(q)
}
