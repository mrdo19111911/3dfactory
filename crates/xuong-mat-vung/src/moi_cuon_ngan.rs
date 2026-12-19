//! Phần phụ của kiểu cuộn (`moi_cuon`): gộp số đo lát cắt theo ngăn u (độ dày môi, chiều dài lòng môi) thành hàm
//! trơn, đối xứng của u; và điều hoà dời cho các đỉnh không có lát cắt dùng được.

use crate::kieu::Vec3;
use xuong_mat_hinh::kieu::Ke;

/// Số ngăn theo u khi gộp độ dày / chỗ lòng môi (u ∈ [−U_NGAN, U_NGAN]).
pub const SO_NGAN: usize = 64;
pub const U_NGAN: f32 = 1.6;
/// Đo trên lát cắt của một đỉnh: độ dày môi và chiều dài lòng môi (sau mép) theo ngăn u.
#[derive(Clone, Copy, Default)]
pub struct DoNgan {
    pub day: f32,
    pub so_day: f32,
    pub long: f32,
}

/// Ngăn chứa toạ độ u.
pub fn ngan_cua(u: f32) -> usize {
    (((u + U_NGAN) / (2.0 * U_NGAN) * SO_NGAN as f32) as usize).min(SO_NGAN - 1)
}

/// Gộp ngăn: độ dày trung bình, chỗ lòng môi lớn nhất (đường cắt của đỉnh gần mép thấy đủ lòng môi), đối xứng
/// trái/phải (trung bình hai ngăn gương), lấp ngăn trống từ ngăn kề, làm trơn [1 2 1] ba lần.
pub fn lam_tron(ngan: Vec<DoNgan>) -> Vec<DoNgan> {
    let tb = |a: f32, b: f32| match (a.is_finite(), b.is_finite()) {
        (true, true) => 0.5 * (a + b),
        (true, false) => a,
        _ => b,
    };
    let mut day: Vec<f32> = ngan.iter().map(|g| if g.so_day > 0.0 { g.day / g.so_day } else { f32::NAN }).collect();
    let mut long: Vec<f32> = ngan.iter().map(|g| if g.long > 0.0 { g.long } else { f32::NAN }).collect();
    for a in [&mut day, &mut long] {
        for k in 0..SO_NGAN / 2 {
            let g = tb(a[k], a[SO_NGAN - 1 - k]);
            (a[k], a[SO_NGAN - 1 - k]) = (g, g);
        }
        lap_trong(a);
        for _ in 0..3 {
            let b = a.clone();
            for k in 0..SO_NGAN {
                a[k] = 0.25 * b[k.saturating_sub(1)] + 0.5 * b[k] + 0.25 * b[(k + 1).min(SO_NGAN - 1)];
            }
        }
    }
    let ok = |x: f32| if x.is_finite() { x } else { 0.0 };
    (0..SO_NGAN).map(|k| DoNgan { day: ok(day[k]), so_day: 1.0, long: ok(long[k]) }).collect()
}

/// Lấp ngăn NaN bằng trung bình ngăn kề đã có, lặp tới khi hết (hoặc cả dãy trống).
fn lap_trong(a: &mut [f32]) {
    for _ in 0..a.len() {
        if a.iter().all(|x| x.is_finite()) || a.iter().all(|x| !x.is_finite()) {
            return;
        }
        let b = a.to_vec();
        for k in 0..a.len() {
            if !b[k].is_finite() {
                let ke: Vec<f32> = [k.wrapping_sub(1), k + 1].iter().filter_map(|&j| b.get(j).copied()).filter(|x| x.is_finite()).collect();
                if !ke.is_empty() {
                    a[k] = ke.iter().sum::<f32>() / ke.len() as f32;
                }
            }
        }
    }
}

/// Số vòng lặp điều hoà.
const LAP: usize = 200;

/// Đỉnh không có lát cắt dùng được (gần khoé, lát cắt cụt): lấy trung bình dời của láng giềng, lặp Jacobi (điều hoà) — để
/// không có đỉnh đứng yên giữa các đỉnh đã trượt/rút (chỗ rách sinh tự cắt).
pub fn lap_dinh(r: &mut [Vec3], thieu: &[usize], ke: &Ke) {
    for _ in 0..LAP {
        let moi: Vec<Vec3> = thieu.iter().map(|&i| {
            let k = ke.hang(i);
            if k.is_empty() { r[i] } else { k.iter().map(|&j| r[j as usize]).sum::<Vec3>() / k.len() as f32 }
        }).collect();
        thieu.iter().zip(moi).for_each(|(&i, v)| r[i] = v);
    }
}
