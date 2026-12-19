//! G-10 R7: lưới tóc sau đặt có thể đã CHIA (đỉnh mới = trung điểm hai đỉnh cha, bảng `cha` của `xuong_toc::day_mat::Chia`).
//! MỘT chỗ nối dài mọi thuộc tính đỉnh tóc đang có (pháp tuyến, UV) theo `cha`; gọi trong `toc_that::dung` trước khi dựng `LuoiVe`, nên
//! hình vẽ, kết quả nhớ R5 và tệp xuất (đều lấy từ `LuoiVe` đó) dùng chung. Trọng số da tóc dựng SAU trên lưới đã nối dài
//! (`toc_vai::da_toc`: một xương Head; xương tóc: dựng từ lưới tóc đã đặt), nên không phải nội suy ở đây.
use xuong_kieu::kieu::{Vec2, Vec3};

/// Nối dài `x` (đang dài đúng `n_cu`) theo `cha`: phần tử `n_cu + k` = `tb(x[cha[k][0]], x[cha[k][1]])`. Độ dài khác `n_cu` ⇒ không đụng,
/// trả false (bên gọi tự xử lý: tính lại / bỏ).
pub fn noi_dai<T: Copy>(x: &mut Vec<T>, n_cu: usize, cha: &[[u32; 2]], tb: impl Fn(T, T) -> T) -> bool {
    if x.len() != n_cu {
        return false;
    }
    x.reserve(cha.len());
    for c in cha {
        let v = tb(x[c[0] as usize], x[c[1] as usize]);
        x.push(v);
    }
    true
}

/// Pháp tuyến (trung bình hai cha, chuẩn hoá lại) và UV (trung bình) của lưới tóc có `n_cu` đỉnh cũ. Mảng không khớp `n_cu`: pháp tuyến
/// để nguyên (bên gọi tính lại theo hình), UV thành None.
pub fn noi_thuoc_tinh(n_cu: usize, cha: &[[u32; 2]], phap: &mut Vec<Vec3>, uv: &mut Option<Vec<Vec2>>) {
    if cha.is_empty() {
        return;
    }
    noi_dai(phap, n_cu, cha, |a, b| (a + b).normalize_or(a));
    if uv.as_mut().is_some_and(|u| !noi_dai(u, n_cu, cha, |a, b| (a + b) * 0.5)) {
        *uv = None;
    }
}
