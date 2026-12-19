//! Đo + đẩy MỘT đỉnh tóc bằng đi bộ trên lưới vùng thân (bước 3–4 của `day_nhanh`, tách riêng cho gọn).

use crate::day_nhanh::BUOC_DI_TOI_DA;
use crate::kieu::{ThanVung, Vec3};
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

const EPS_BARY: f32 = 1e-6;

/// Toạ độ trọng tâm của hình chiếu `p` lên mặt phẳng (a, b, c); None nếu suy biến/không hữu hạn.
fn bary_chieu(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<[f32; 3]> {
    let (e0, e1, e2) = (b - a, c - a, p - a);
    let (d00, d01, d11) = (e0.dot(e0), e0.dot(e1), e1.dot(e1));
    let (d20, d21) = (e2.dot(e0), e2.dot(e1));
    let mau = d00 * d11 - d01 * d01;
    if !(mau > 0.0) || !mau.is_finite() {
        return None;
    }
    let v = (d11 * d20 - d01 * d21) / mau;
    let w = (d00 * d21 - d01 * d20) / mau;
    Some([1.0 - v - w, v, w])
}

/// Đo một đỉnh: đi bộ từ `*t` (cập nhật). Trả (kc có dấu, điểm sau khi đẩy ra `toi` nếu kc < `toi`).
pub(crate) fn do_mot(p: Vec3, t: &mut u32, vung: &ThanVung, than: &[Vec3], toi: f32) -> (f32, Vec3) {
    let mut truoc = u32::MAX;
    for _ in 0..BUOC_DI_TOI_DA {
        let [a, b, c] = vung.tam[*t as usize].map(|i| than[i as usize]);
        let Some(w) = bary_chieu(p, a, b, c) else { break };
        // Thành phần nhỏ nhất → cạnh đối diện: đỉnh 0 ↔ cạnh 1, đỉnh 1 ↔ cạnh 2, đỉnh 2 ↔ cạnh 0.
        let k = if w[0] <= w[1] && w[0] <= w[2] { 0 } else if w[1] <= w[2] { 1 } else { 2 };
        if w[k] >= -EPS_BARY {
            let n = (b - a).cross(c - a).normalize();
            let d = (p - a).dot(n);
            return (d, if d < toi { p + (toi - d) * n } else { p });
        }
        let sau = vung.ke[*t as usize][(k + 1) % 3];
        if sau == u32::MAX || sau == truoc {
            break;
        }
        truoc = *t;
        *t = sau;
    }
    do_tai(p, *t, vung, than, toi)
}

/// Đo một đỉnh với ĐÚNG tam giác `t` (không đi bộ): điểm gần nhất trên tam giác, dấu theo pháp tuyến mặt.
/// Trả như `do_mot`.
pub(crate) fn do_tai(p: Vec3, t: u32, vung: &ThanVung, than: &[Vec3], toi: f32) -> (f32, Vec3) {
    let [a, b, c] = vung.tam[t as usize].map(|i| than[i as usize]);
    let n = (b - a).cross(c - a).normalize_or_zero();
    let q = diem_gan_tam_giac(p, a, b, c).0;
    let v = p - q;
    let l = v.length();
    if n == Vec3::ZERO {
        return (l, p);
    }
    let ngoai = v.dot(n) > 0.0;
    let d = if ngoai { l } else { -l };
    if d >= toi {
        return (d, p);
    }
    let huong = if ngoai && l > 1e-12 { v / l } else { n };
    (d, q + toi * huong)
}

