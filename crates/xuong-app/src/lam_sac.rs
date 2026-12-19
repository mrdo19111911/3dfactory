//! G-6: làm sắc mép alpha của ảnh tóc danh mục (hàm thuần GIỮ để quay lại; từ G-12 KHÔNG còn áp cho ảnh lên GPU).
//! `a' = clamp((a − 0,35)·8 + 0,5, 0, 1)` trên kênh alpha, RGB giữ nguyên. Hàm thuần, trả bản mới; shader không đổi.
use std::borrow::Cow;
use xuong_kieu::vat_lieu::AnhRgba8;
use xuong_toc::toc_the_kieu::AnhToc;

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

/// G-12 (thay G-6 ở khâu vẽ): ảnh đẩy lên GPU luôn là ảnh GỐC (không làm sắc, không sao chép). Kiểu danh mục
/// (`lam_sac`) được vẽ hai lượt (`canh::vl_toc` bật `hai_luot`) ⇒ một dòng nhật ký; kiểu khác: không nhật ký.
pub fn anh_len_gpu(a: &AnhToc) -> Cow<'_, AnhRgba8> {
    if a.lam_sac {
        let n = format!("{:.2}", xuong_ve::toc_the::NGUONG_MEP).replace('.', ",");
        xuong_nhat_ky::buoc!("toc", "vẽ mép hai lượt: ảnh gốc {}×{} lên GPU (không làm sắc), ngưỡng đặc {n}, mép trộn a/{n}", a.anh.rong, a.anh.cao);
    }
    Cow::Borrowed(&a.anh)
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
