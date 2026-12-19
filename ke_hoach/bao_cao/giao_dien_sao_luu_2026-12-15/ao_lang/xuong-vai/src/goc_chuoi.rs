//! Bố trí góc các chuỗi lò xo váy quanh trục (VAI-3.4). Đều N chuỗi, đối xứng qua mặt trước (θ = 0 là +z),
//! rồi KÉO chuỗi gần nhất về đúng góc mỗi đùi (`goc_dui`): đùi gập về trước đâm ra váy ở góc đó; có chuỗi nằm
//! ngay trên đùi thì đùi đẩy chuỗi ra trước/lên, không chen vào khe giữa hai chuỗi (khe đó làm da nội suy
//! xuyên đùi). Đỉnh thuộc chuỗi có tâm gần nhất (vòng). Tất định.

use crate::kieu::{ThanMac, Vec3};
use std::f32::consts::{PI, TAU};
use xuong_kieu::kieu::TenVrm;

/// Hiệu góc có dấu b − a bọc về (−π, π].
fn hieu(a: f32, b: f32) -> f32 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

/// Góc (θ = atan2(x, z) quanh trục đứng qua `tam`) mà mỗi đùi (LeftUpperLeg, RightUpperLeg có trong khung)
/// cắt váy khi gập về trước: θ = asin(dx / ρ), dx = lệch ngang khớp đùi so với trục, ρ = bán kính TB các
/// đỉnh váy có |y − y_khớp| ≤ `CUA_SO_Y` (không có → bỏ đùi đó).
/// Đã thử ρ TB cả dải đùi (y_khớp − dài đùi → y_khớp) cho chuỗi nằm trên trục đùi ở phần dưới: KHÔNG đỡ
/// (thân giả squat 18,9 mm như cũ, ngồi xấu đi) — chuỗi trên đỉnh đùi vẫn trượt ngang (cân bằng không bền).
pub fn goc_dui(than: &ThanMac, dinh_vay: &[Vec3], tam: Vec3) -> Vec<f32> {
    const CUA_SO_Y: f32 = 0.03;
    let mut ra = Vec::new();
    for v in [TenVrm::LeftUpperLeg, TenVrm::RightUpperLeg] {
        let Some(b) = than.khung.vrm_xuong(v) else { continue };
        let h = than.khung.xuong[b].nghi.w_axis.truncate();
        let (mut tong, mut so) = (0.0f64, 0u32);
        for p in dinh_vay.iter().filter(|p| (p.y - h.y).abs() <= CUA_SO_Y) {
            tong += ((p.x - tam.x).hypot(p.z - tam.z)) as f64;
            so += 1;
        }
        let rho = (tong / so.max(1) as f64) as f32;
        if so > 0 && rho > 0.0 {
            ra.push(((h.x - tam.x) / rho).clamp(-1.0, 1.0).asin());
        }
    }
    ra
}

/// N góc tâm chuỗi, TĂNG dần trong (−π, π]: đều, đối xứng qua 0 (tâm i = −π + (i + ½)·2π/N), rồi mỗi góc
/// trong `keo` kéo tâm gần nhất về nó (tâm đã kéo không kéo lần nữa; chỉ kéo khi lệch ≤ nửa khoảng).
pub fn tam_chuoi(n: usize, keo: &[f32]) -> Vec<f32> {
    let buoc = TAU / n as f32;
    let mut c: Vec<f32> = (0..n).map(|i| -PI + (i as f32 + 0.5) * buoc).collect();
    let mut da_keo = vec![false; n];
    for &g in keo {
        let gan = (0..n).filter(|&i| !da_keo[i]).min_by(|&a, &b| hieu(c[a], g).abs().total_cmp(&hieu(c[b], g).abs()));
        if let Some(i) = gan {
            if hieu(c[i], g).abs() <= 0.5 * buoc {
                c[i] = g;
                da_keo[i] = true;
            }
        }
    }
    c.sort_by(f32::total_cmp);
    c
}

/// Chỉ số tâm gần nhất (vòng) của góc `t`; `c` tăng dần, khác rỗng. Hoà → chỉ số nhỏ.
pub fn tam_gan_nhat(c: &[f32], t: f32) -> usize {
    let m = c.len();
    let p = c.partition_point(|&g| g <= t);
    let (a, b) = (if p == 0 { m - 1 } else { p - 1 }, p % m);
    let (da, db) = (hieu(c[a], t).abs(), hieu(c[b], t).abs());
    if db < da || (db == da && b < a) { b } else { a }
}
