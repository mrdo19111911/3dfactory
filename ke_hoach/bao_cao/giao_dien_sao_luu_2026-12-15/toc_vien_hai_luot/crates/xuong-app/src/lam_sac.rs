//! G-6: làm sắc mép alpha của ảnh tóc danh mục trước khi lên GPU (trước mipmap).
//! `a' = clamp((a − 0,35)·8 + 0,5, 0, 1)` trên kênh alpha, RGB giữ nguyên. Hàm thuần, trả bản mới; shader không đổi.
use std::borrow::Cow;
use xuong_kieu::vat_lieu::AnhRgba8;

/// Bảng tra 256 mục. Theo đơn vị byte: `a'·255 = 8·i − 586,5` (luôn tròn nửa), tính bằng số nguyên gấp đôi
/// (`16·i − 1173`, kẹp 0..510) rồi làm tròn nửa lên ⇒ không phụ thuộc làm tròn số thực.
pub fn bang_tra() -> [u8; 256] {
    std::array::from_fn(|i| ((16 * i as i32 - 1173).clamp(0, 510).wrapping_add(1) / 2) as u8)
}

/// Bản đã làm sắc của `anh` (ảnh vào không bị sửa).
pub fn lam_sac(anh: &AnhRgba8) -> AnhRgba8 {
    let bang = bang_tra();
    let mut ra = anh.clone();
    ra.dl.chunks_exact_mut(4).for_each(|p| p[3] = bang[p[3] as usize]);
    ra
}

/// Chọn ảnh đẩy lên GPU: cờ tắt ⇒ chính ảnh gốc (không sao chép); bật ⇒ bản làm sắc + một dòng nhật ký.
pub fn chon(anh: &AnhRgba8, bat: bool) -> Cow<'_, AnhRgba8> {
    if !bat {
        return Cow::Borrowed(anh);
    }
    let t0 = std::time::Instant::now();
    let ra = lam_sac(anh);
    xuong_nhat_ky::buoc!("toc", "làm sắc alpha ảnh tóc: {}×{}, {:.1} ms", anh.rong, anh.cao, t0.elapsed().as_secs_f64() * 1e3);
    Cow::Owned(ra)
}
