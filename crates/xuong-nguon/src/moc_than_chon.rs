//! Phép chọn đỉnh hình học cho `moc_than` (con của `moc_than.rs`), hệ Python f64 (z lên, mặt −y, +x = trái).

use super::Dl;
use crate::kieu::LoiNguon;
use glam::DVec3;
use xuong_kieu::kieu::KhopDinh;

/// Đỉnh xa nhất theo hướng `h` trong các đỉnh qua `loc` (bằng nhau → chỉ số nhỏ). Không có → lỗi nêu tên mốc.
pub(super) fn cuc_tri(dl: &Dl, h: DVec3, moc: &str, loc: impl Fn(usize) -> bool) -> Result<usize, LoiNguon> {
    let mut tot: Option<(usize, f64)> = None;
    for (i, p) in dl.p.iter().enumerate() {
        let s = p.dot(h);
        if loc(i) && tot.is_none_or(|(_, t)| s > t) {
            tot = Some((i, s));
        }
    }
    tot.map(|(i, _)| i).ok_or_else(|| LoiNguon::KhongHoTro(format!("mốc '{moc}': không có đỉnh nào thoả luật chọn")))
}

/// Đỉnh gần ảnh gương (−x, y, z) của đỉnh i nhất.
pub(super) fn guong(dl: &Dl, i: usize) -> usize {
    let q = dl.p[i] * DVec3::new(-1.0, 1.0, 1.0);
    let mut tot = (i, f64::INFINITY);
    for (j, p) in dl.p.iter().enumerate() {
        let d = p.distance_squared(q);
        if d < tot.1 {
            tot = (j, d);
        }
    }
    tot.0
}

/// Mốc giữa: trung bình đỉnh i và ảnh gương của nó (một đỉnh nếu trùng) — x ≈ 0 khi lưới đối xứng.
pub(super) fn giua(dl: &Dl, i: usize) -> KhopDinh {
    let j = guong(dl, i);
    if i == j {
        return mot(i);
    }
    let (a, b) = (i.min(j) as u32, i.max(j) as u32);
    KhopDinh { chi_so: vec![a, b], trong_so: vec![0.5, 0.5], lech: glam::Vec3::ZERO }
}

/// Mốc một đỉnh, trọng số 1.
pub(super) fn mot(i: usize) -> KhopDinh {
    KhopDinh { chi_so: vec![i as u32], trong_so: vec![1.0], lech: glam::Vec3::ZERO }
}
