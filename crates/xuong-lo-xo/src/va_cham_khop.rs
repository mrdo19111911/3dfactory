//! Va chạm khớp (bán kính hitRadius) với collider thế giới — mục TOC-2.4. Gọi xuong-va-cham.
//!
//! Như three-vrm: đẩy đuôi ra khỏi collider (`day_ra_dem`) rồi kéo về đúng `l0` tính từ đầu. Vì kéo độ dài
//! có thể đưa đuôi vào lại collider, cặp (đẩy, ràng) lặp tối đa `LUOT_TOI_DA` lượt. Nếu vẫn còn trong
//! (thường do collider CHỒNG nhau) → `tim_ngoai`: tìm có hệ thống trên mặt cầu bán kính `l0` quanh đầu một
//! điểm ngoài mọi collider rồi chia đôi cung về gần biên; không có điểm nào → trả điểm ít lấn nhất + cờ
//! bất khả. Mọi vòng lặp có trần cố định → không treo, tất định. Trạng thái f64; ranh giới gọi
//! `xuong-va-cham` (nhận `Vec3`) là f32.

use crate::do_dai::{giu_do_dai_d, lam_tron_giu_do_dai};
use crate::kieu::{DVec3, VaChamTheGioi, Vec3};
use crate::hinh_hoc::{hinh_nhom, ho_d};
use crate::tim_ngoai::{BaiToan, DUNG_SAI_D};
use xuong_va_cham::the_gioi::{day_ra_dem, kc_hinh};

/// Số lượt (đẩy, ràng độ dài) tối đa trước khi tìm có hệ thống.
pub const LUOT_TOI_DA: usize = 2;
/// Khoảng hở âm chấp nhận được (m): coi là đã ở ngoài.
pub const DUNG_SAI: f32 = DUNG_SAI_D as f32;

/// Khoảng hở có dấu (f32, qua `kc_hinh` của xuong-va-cham) của cầu bán kính `r_cham` tâm `p` tới các
/// collider thuộc `nhom`: `min(kc tới mặt collider) − r_cham` (âm = đang lấn), kèm pháp tuyến ra ngoài của
/// collider gần nhất. Không có hình nào → `(f32::INFINITY, +Y)`. Chỉ số nhóm/hình ngoài phạm vi bị bỏ qua.
pub fn khoang_ho(p: Vec3, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> (f32, Vec3) {
    let mut tot = (f32::INFINITY, Vec3::Y);
    for h in hinh_nhom(vc, nhom) {
        let (kc, n) = kc_hinh(p, h);
        if kc - r_cham < tot.0 {
            tot = (kc - r_cham, n);
        }
    }
    tot
}

/// Khoảng hở f64 (tính lại hình học ở f64): `min(|p − lõi| − r) − r_cham`. Không có hình → +∞.
pub fn khoang_ho_d(p: DVec3, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> f64 {
    ho_d(p, r_cham as f64, vc, nhom).0
}

/// Bản f64 (dùng trong mô phỏng): trả `(đuôi, bat_kha)`.
/// - Kết quả LUÔN cách `dau` đúng `l0` (sai số f64).
/// - `nhom` rỗng (hoặc không có hình) → đúng `giu_do_dai_d(dau, duoi, l0)`, `bat_kha = false`.
/// - Ca KHẢ THI (tồn tại điểm trên mặt cầu `l0` quanh `dau` ở ngoài mọi collider, tìm được bằng `tim_ngoai`)
///   → khoảng hở ≥ −`DUNG_SAI`. Không tìm được → điểm có khoảng hở lớn nhất đã gặp, `bat_kha = true`.
/// - Đầu vào không hữu hạn → NaN (lan truyền như `giu_do_dai_d`, không che), `bat_kha = false`.
pub fn va_cham_khop_d(dau: DVec3, duoi: DVec3, l0: f64, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> (DVec3, bool) {
    let rc = r_cham as f64;
    let ho = |p| ho_d(p, rc, vc, nhom).0;
    let day = |q| Some(day_ra_dem(q, r_cham, vc, nhom).0);
    let kq = va_cham_khop_loi(dau, duoi, l0, ho, || BaiToan::moi(dau, l0, rc, vc, nhom), day);
    kq.expect("đẩy trên cả nhóm luôn hợp lệ")
}

/// Lõi của `va_cham_khop_d`, nguồn hình trừu tượng: `ho(p)` = khoảng hở f64 tại p, `bt` dựng `BaiToan`,
/// `day(q)` = điểm sau `day_ra_dem` (None = nguồn rút gọn không chắc trùng → nơi gọi chạy lại trên cả nhóm).
/// Cùng phép tính, cùng thứ tự với bản gốc.
#[inline]
pub(crate) fn va_cham_khop_loi<'a>(
    dau: DVec3,
    duoi: DVec3,
    l0: f64,
    ho: impl Fn(DVec3) -> f64,
    bt: impl FnOnce() -> BaiToan<'a>,
    mut day: impl FnMut(Vec3) -> Option<Vec3>,
) -> Option<(DVec3, bool)> {
    let mut p = giu_do_dai_d(dau, duoi, l0);
    if !p.is_finite() {
        return Some((p, false));
    }
    let (mut tot, mut ho_tot) = (p, ho(p));
    if ho_tot >= -DUNG_SAI_D {
        return Some((tot, false));
    }
    // Lọc hình chạm S + phát hiện "cả S nằm trong một hình" TRƯỚC khi đẩy lặp (đầu xương sâu trong
    // collider: đẩy lặp vô ích và đắt).
    let bt = bt();
    if bt.trong_tron() {
        return Some(bt.giai(tot));
    }
    for _ in 0..LUOT_TOI_DA {
        if ho_tot >= -DUNG_SAI_D {
            return Some((tot, false));
        }
        let q = day(p.as_vec3())?;
        p = giu_do_dai_d(dau, q.as_dvec3(), l0);
        let h = ho(p);
        if h > ho_tot {
            (tot, ho_tot) = (p, h);
        }
    }
    if ho_tot >= -DUNG_SAI_D {
        return Some((tot, false));
    }
    let (ra, bat_kha) = bt.giai(tot);
    // Bất khả: giữ điểm tốt nhất giữa kết quả tìm và điểm của các lượt đẩy.
    if bat_kha && ho(ra) < ho_tot {
        return Some((tot, true));
    }
    Some((ra, bat_kha))
}

/// Vỏ f32 (tương thích nơi gọi cũ): `va_cham_khop_d` rồi làm tròn về f32 giữ độ dài sát `l0`.
/// `nhom` rỗng → đúng `giu_do_dai(dau, duoi, l0)` từng bit. Đầu vào không hữu hạn → NaN.
pub fn va_cham_khop(dau: Vec3, duoi: Vec3, l0: f32, r_cham: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> Vec3 {
    let a = dau.as_dvec3();
    let (p, _) = va_cham_khop_d(a, duoi.as_dvec3(), l0 as f64, r_cham, vc, nhom);
    if !p.is_finite() {
        return Vec3::NAN;
    }
    lam_tron_giu_do_dai(a, p, l0 as f64)
}
