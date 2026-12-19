//! Kiểm cỡ ảnh nhỏ RGBA8 dùng chung (chọn tóc, thư viện): tính `rong × cao × 4` bằng phép nhân có kiểm tràn.
use crate::kieu::AnhRgba8;

/// Cỡ `[rộng, cao]` nếu ảnh khác rỗng và `dl` đúng `rong × cao × 4` byte; `None` = sai cỡ / tràn số (bỏ qua ảnh).
pub fn co_anh(a: &AnhRgba8) -> Option<[usize; 2]> {
    let (r, c) = (usize::try_from(a.rong).ok()?, usize::try_from(a.cao).ok()?);
    let can = r.checked_mul(c)?.checked_mul(4)?;
    (r > 0 && c > 0 && a.dl.len() == can).then_some([r, c])
}
