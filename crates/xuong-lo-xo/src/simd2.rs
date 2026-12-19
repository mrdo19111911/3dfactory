//! Phép thử "chắc chắn xa" cho HAI hình một lượt — lõi của `loc_gan`. Chỉ dùng để LỌC (có lề), không
//! tham gia vào số học của mô phỏng → không ảnh hưởng bit kết quả. Bản vô hướng, không rẽ nhánh nặng.

use crate::kieu::DVec3;
use crate::loc_gan::SoA;

/// Mặt nạ 2 bit cho hình k, k+1: bit = 1 nếu hình chắc chắn xa (|đầu − lõi|² > (ng + R)²·(1 + 1e-9),
/// ng + R > 0) hoặc ngoài tầm với (`goc > gioi_han`). NaN ở đâu → bit 0 (giữ hình).
#[inline]
pub(crate) fn xa_hai(s: &SoA, k: usize, dau: DVec3, ng: f64, gioi_han: f64) -> u32 {
    let mut bo = 0;
    for l in 0..2 {
        let i = k + l;
        let d = [dau.x - s.a[0][i], dau.y - s.a[1][i], dau.z - s.a[2][i]];
        let t = (d[0] * s.ab[0][i] + d[1] * s.ab[1][i] + d[2] * s.ab[2][i]) * s.nd[i];
        // Kẹp [0, 1]; NaN giữ NaN → khoảng cách NaN → giữ hình.
        let t = if t < 0.0 { 0.0 } else if t > 1.0 { 1.0 } else { t };
        let e = [d[0] - s.ab[0][i] * t, d[1] - s.ab[1][i] * t, d[2] - s.ab[2][i] * t];
        let d2 = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
        let m = ng + s.r[i];
        if (m > 0.0 && d2 > m * m * (1.0 + 1e-9)) || s.goc[i] > gioi_han {
            bo |= 1 << l;
        }
    }
    bo
}
