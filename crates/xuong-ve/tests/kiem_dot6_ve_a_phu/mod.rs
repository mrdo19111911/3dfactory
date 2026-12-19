//! Hàm phụ dời từ `kiem_dot6_ve_a.rs` (chỉ dời chỗ).
use crate::kiem_chung::*;
use xuong_ve::kieu::*;

pub fn luu(a: &AnhRgba8, ten: &str) {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot6");
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join(ten), xuong_anh::png::ghi_png(a).unwrap());
}

pub const R: f32 = 0.1;
pub fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-R), Vec3::splat(R))
}
pub fn luma(p: [u8; 3]) -> f32 {
    0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
}

/// Cầu da lưới thật + đèn sau lưng: đếm điểm tối lẻ loi ở mép.
pub fn diem_toi_le(a: &AnhRgba8) -> usize {
    let (w, h) = (a.rong as i32, a.cao as i32);
    let mut dem = 0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let l = luma(diem(a, x as u32, y as u32));
            let lang: Vec<f32> = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| (dx, dy) != (0, 0)).map(|(dx, dy)| luma(diem(a, (x + dx) as u32, (y + dy) as u32))).collect();
            let thap = lang.iter().cloned().fold(f32::MAX, f32::min);
            // tối hơn MỌI láng giềng ≥ 25 mức, và láng giềng không phải nền đồng nhất (≥ 40 sáng)
            if l + 25.0 < thap && lang.iter().cloned().fold(0.0, f32::max) > 40.0 {
                dem += 1;
            }
        }
    }
    dem
}
