//! Ảnh kiểm tra bằng mắt (TOC-3.8): chiếu trực giao điểm đỉnh thân (xám) + tóc (cam) với bộ đệm sâu, hai góc
//! (trước: nhìn −z; bên: nhìn −x), ghi PPM nhị phân (P6) — không phụ thuộc bộ vẽ GPU.

use std::path::Path;
use xuong_toc::kieu::Vec3;

const RONG: usize = 320;
const CAO: usize = 400;

/// Vẽ hai góc cạnh nhau (ảnh 2·RONG × CAO) rồi ghi `duong`. Khung nhìn theo hộp bao của cả hai lớp.
pub fn ghi_anh(duong: &Path, than: &[Vec3], toc: &[Vec3]) -> std::io::Result<()> {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for p in than.iter().chain(toc).filter(|p| p.is_finite()) {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let co = (hi - lo).max_element().max(1e-6) * 1.05;
    let tam = 0.5 * (lo + hi);
    let mut anh = vec![30u8; 2 * RONG * CAO * 3];
    let mut sau = vec![f32::NEG_INFINITY; 2 * RONG * CAO];
    for (o, goc) in [(0usize, false), (RONG, true)] {
        for (lop, ds) in [([170u8, 170, 175], than), ([235, 120, 30], toc)] {
            for p in ds.iter().filter(|p| p.is_finite()) {
                let q = *p - tam;
                // Trước: (x, y), sâu = z (gần máy = z lớn). Bên: (−z, y), sâu = x.
                let (u, v, d) = if goc { (-q.z, q.y, q.x) } else { (q.x, q.y, q.z) };
                let px = ((u / co + 0.5) * RONG as f32) as isize;
                let py = ((0.5 - v / co) * CAO as f32 * (RONG as f32 / CAO as f32) + 0.5 * CAO as f32 * (1.0 - RONG as f32 / CAO as f32)) as isize;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (x, y) = (px + dx, py + dy);
                    if x < 0 || y < 0 || x as usize >= RONG || y as usize >= CAO {
                        continue;
                    }
                    let k = y as usize * 2 * RONG + o + x as usize;
                    if d > sau[k] {
                        sau[k] = d;
                        let sang = 0.6 + 0.4 * ((d / co) + 0.5).clamp(0.0, 1.0);
                        for c in 0..3 {
                            anh[3 * k + c] = (lop[c] as f32 * sang) as u8;
                        }
                    }
                }
            }
        }
    }
    let mut b = format!("P6\n{} {}\n255\n", 2 * RONG, CAO).into_bytes();
    b.extend(anh);
    std::fs::write(duong, b)
}
