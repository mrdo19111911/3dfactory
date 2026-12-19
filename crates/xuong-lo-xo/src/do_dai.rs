//! Kéo đốt về đúng độ dài nghỉ — mục TOC-2.2.
//!
//! Quyết định đã chốt: trạng thái hạt lò xo tính và LƯU bằng f64 → dùng `giu_do_dai_d` (sai tương đối cỡ
//! 1e-13 với đốt 3–20 mm ở |p| ≤ 2 m). Bản f32 `giu_do_dai` giữ cho nơi gọi cũ: tính ở f64 rồi chọn trong
//! 8 điểm f32 kề điểm đích điểm có độ dài gần `l0` nhất; nó vẫn chịu giới hạn lưới f32 TUYỆT ĐỐI (ở toạ độ
//! ~1–2 m, đốt 3 mm có thể sai tới ~2e-5) — đừng dùng bản f32 để lưu trạng thái mô phỏng.

use crate::kieu::{LoiLoXo, Vec3};
use xuong_kieu::kieu::DVec3;

/// Hướng mặc định khi `duoi` trùng `dau` (không xác định được hướng): +Y (trục xương glTF/VRM).
pub const HUONG_MAC_DINH: Vec3 = Vec3::Y;

/// Bản f64: `dau + normalize(duoi − dau)·l0`.
/// - `duoi` trùng `dau` (hiệu dài 0) → `dau + HUONG_MAC_DINH·l0`.
/// - Đầu vào KHÔNG hữu hạn (NaN/Inf ở `dau`, `duoi` hoặc `l0`) → `DVec3::NAN`: lan truyền, KHÔNG che.
/// - `l0` không được kiểm (≤ 0 vẫn tính theo công thức).
#[inline]
pub fn giu_do_dai_d(dau: DVec3, duoi: DVec3, l0: f64) -> DVec3 {
    if !(dau.is_finite() && duoi.is_finite() && l0.is_finite()) {
        return DVec3::NAN;
    }
    let d = duoi - dau;
    let dai = d.length();
    if dai > 0.0 {
        dau + d * (l0 / dai)
    } else {
        dau + HUONG_MAC_DINH.as_dvec3() * l0
    }
}

/// Bản f32 (tương thích): như `giu_do_dai_d` rồi làm tròn về f32 sao cho độ dài sát `l0` nhất.
/// Hiệu rất nhỏ (vd 1e-30) vẫn giữ hướng thật (f64 không tràn dưới). NaN/Inf → `Vec3::NAN`.
/// Cần kiểm tường minh thì dùng `giu_do_dai_kiem`.
pub fn giu_do_dai(dau: Vec3, duoi: Vec3, l0: f32) -> Vec3 {
    let a = dau.as_dvec3();
    let dich = giu_do_dai_d(a, duoi.as_dvec3(), l0 as f64);
    if !dich.is_finite() {
        return Vec3::NAN;
    }
    lam_tron_giu_do_dai(a, dich, l0 as f64)
}

/// Như `giu_do_dai` nhưng báo lỗi thay vì trả NaN: vị trí không hữu hạn → `ViTriKhongHuuHan`;
/// `l0` ≤ 0 hoặc không hữu hạn → `DoDaiSai`.
pub fn giu_do_dai_kiem(dau: Vec3, duoi: Vec3, l0: f32) -> Result<Vec3, LoiLoXo> {
    if !(dau.is_finite() && duoi.is_finite()) {
        return Err(LoiLoXo::ViTriKhongHuuHan);
    }
    if !(l0.is_finite() && l0 > 0.0) {
        return Err(LoiLoXo::DoDaiSai);
    }
    Ok(giu_do_dai(dau, duoi, l0))
}

/// Toạ độ thế giới → toạ độ tương đối so với `goc` (trừ ở f64 rồi làm tròn một lần).
pub fn ve_cuc_bo(goc: Vec3, p: Vec3) -> Vec3 {
    (p.as_dvec3() - goc.as_dvec3()).as_vec3()
}

/// Toạ độ tương đối so với `goc` → thế giới (cộng ở f64 rồi làm tròn một lần).
pub fn ve_the_gioi(goc: Vec3, p_cb: Vec3) -> Vec3 {
    (goc.as_dvec3() + p_cb.as_dvec3()).as_vec3()
}

/// Giữ độ dài (f32) trong HỆ CỤC BỘ gốc `goc`: nhận `dau`, `duoi` ở thế giới, trả ĐUÔI TƯƠNG ĐỐI so với
/// `goc` (= `giu_do_dai(ve_cuc_bo(goc, dau), ve_cuc_bo(goc, duoi), l0)`).
pub fn giu_do_dai_goc(goc: Vec3, dau: Vec3, duoi: Vec3, l0: f32) -> Vec3 {
    giu_do_dai(ve_cuc_bo(goc, dau), ve_cuc_bo(goc, duoi), l0)
}

/// Hai số f32 kẹp `x`: (gần nhất, số kề phía bên kia của `x`; trùng nếu `x` biểu diễn đúng).
fn hai_lan_can(x: f64) -> [f32; 2] {
    let g = x as f32;
    let k = match (g as f64).partial_cmp(&x) {
        Some(std::cmp::Ordering::Less) => g.next_up(),
        Some(std::cmp::Ordering::Greater) => g.next_down(),
        _ => g,
    };
    [g, k]
}

/// Chọn trong 8 điểm f32 kề `dich` điểm có |p − a| gần `l` nhất (hoà: giữ điểm đứng trước, tức làm tròn
/// gần nhất được ưu tiên). Tất định. Dùng chung cho các vỏ f32 (`va_cham_khop`).
pub(crate) fn lam_tron_giu_do_dai(a: DVec3, dich: DVec3, l: f64) -> Vec3 {
    let (x, y, z) = (hai_lan_can(dich.x), hai_lan_can(dich.y), hai_lan_can(dich.z));
    let mut tot = Vec3::new(x[0], y[0], z[0]);
    let mut sai_tot = f64::INFINITY;
    for m in 0..8usize {
        let p = Vec3::new(x[m & 1], y[(m >> 1) & 1], z[(m >> 2) & 1]);
        let sai = ((p.as_dvec3() - a).length() - l).abs();
        if sai < sai_tot {
            sai_tot = sai;
            tot = p;
        }
    }
    tot
}
