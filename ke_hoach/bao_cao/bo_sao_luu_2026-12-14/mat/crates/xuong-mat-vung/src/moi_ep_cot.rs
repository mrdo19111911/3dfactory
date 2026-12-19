//! NGỪNG DÙNG 2026-12-11: trường khép nay dựng bằng lõi gỡ cài ở chế độ khép (`go_cai_khep`) trên lưới nghỉ đã gỡ
//! cài; đã bỏ khỏi `lib.rs` (không biên dịch), giữ tệp làm hồ sơ.
//!
//! Bảng cột dọc của trường khép (`moi_ep`, MAT-5.6): ở cột dọc (x, z) qua mỗi đỉnh, `tren` = điểm thấp nhất của môi
//! trên, `duoi` = điểm cao nhất của môi dưới (giao tia dọc với tam giác mỗi môi, khung miệng). Chỉ chạy lúc dựng.

use crate::kieu::Vec3;
use crate::moi_kieu::HinhMoi;

/// Hộp chọn tam giác hai môi: |s| < `HOP_DOC`, |u| < `HOP_NGANG` (phần rộng miệng / u chuẩn hoá).
const HOP_DOC: f32 = 0.27;
const HOP_NGANG: f32 = 1.1;

/// Tam giác một môi chiếu lên mặt (x, z): ba đỉnh (x, z) + độ cao + hộp bao (x0, x1, z0, z1).
struct TamCot {
    xz: [[f32; 2]; 3],
    cao: [f32; 3],
    hop: [f32; 4],
}

/// Độ cao của tam giác tại (x, z) nếu điểm nằm trong hình chiếu.
fn cao_tai(t: &TamCot, x: f32, z: f32) -> Option<f32> {
    if x < t.hop[0] || x > t.hop[1] || z < t.hop[2] || z > t.hop[3] {
        return None;
    }
    let [a, b, c] = t.xz;
    let mau = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if mau.abs() < 1e-14 {
        return None;
    }
    let l1 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (z - c[1])) / mau;
    let l2 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (z - c[1])) / mau;
    let l3 = 1.0 - l1 - l2;
    (l1 >= 0.0 && l2 >= 0.0 && l3 >= 0.0).then(|| l1 * t.cao[0] + l2 * t.cao[1] + l3 * t.cao[2])
}

/// Hai môi chiếu theo cột + tam giác da của từng môi (0 = trên, 1 = dưới) trong hộp miệng.
pub struct MoiCot {
    moi: [Vec<TamCot>; 2],
    pub tam: [Vec<[u32; 3]>; 2],
}

/// Toạ độ khung miệng (x ngang, độ cao, z trước) của điểm `p`.
pub fn khung(h: &HinhMoi, p: Vec3) -> [f32; 3] {
    let d = p - h.tam;
    [d.dot(h.truc[0]), d.dot(h.truc[1]), d.dot(h.truc[2])]
}

impl MoiCot {
    /// Chọn tam giác da cả ba đỉnh trong hộp miệng và cùng một môi (theo `h.tren`).
    pub fn dung(h: &HinhMoi, dinh: &[Vec3], tam: &[[u32; 3]]) -> Self {
        let n = dinh.len().min(h.u.len()).min(h.s.len()).min(h.tren.len()).min(h.da.len());
        let r = h.rong;
        let trong = |i: u32| (i as usize) < n && h.da[i as usize] && h.s[i as usize].abs() < HOP_DOC * r && h.u[i as usize].abs() < HOP_NGANG;
        let mut mc = MoiCot { moi: [Vec::new(), Vec::new()], tam: [Vec::new(), Vec::new()] };
        for t in tam.iter().filter(|t| t.iter().all(|&i| trong(i))) {
            let tren = h.tren[t[0] as usize];
            if t.iter().any(|&i| h.tren[i as usize] != tren) {
                continue;
            }
            let p = t.map(|i| khung(h, dinh[i as usize]));
            let xz = p.map(|q| [q[0], q[2]]);
            let lo_hi = |k: usize| xz.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q[k]), b.max(q[k])));
            let ((x0, x1), (z0, z1)) = (lo_hi(0), lo_hi(1));
            let k = usize::from(!tren);
            mc.moi[k].push(TamCot { xz, cao: p.map(|q| q[1]), hop: [x0, x1, z0, z1] });
            mc.tam[k].push(*t);
        }
        mc
    }

    /// (đáy môi trên, đỉnh môi dưới) ở cột (x, z); ±∞ khi cột không gặp môi đó.
    pub fn cot(&self, x: f32, z: f32) -> (f32, f32) {
        let tren = self.moi[0].iter().filter_map(|t| cao_tai(t, x, z)).fold(f32::INFINITY, f32::min);
        let duoi = self.moi[1].iter().filter_map(|t| cao_tai(t, x, z)).fold(f32::NEG_INFINITY, f32::max);
        (tren, duoi)
    }
}
