//! Giữ BỀ DÀY của một mảnh (2026-12-16): vải hai mặt (mặt ngoài + mặt lót, đai, túi) là MỘT mảnh kín, nhưng vừa dáng kéo cả
//! hai mặt về cùng một khoảng hở nên mặt lót chọc qua mặt ngoài. Ở lưới CHƯA vừa dáng, mỗi đỉnh nhớ mặt kề của chính mảnh
//! đó ở phía trong và phía ngoài (trong `DAY`) kèm khoảng cách; khi xếp lớp, cặp nào mỏng hơn lúc đầu thì phía ngoài dời ra.

use crate::kieu::Vec3;
use crate::thu_tu_lop::{Mat, KHE_LOP};

/// Bề dày lớn nhất được giữ (m); xa hơn là hai phần vải khác nhau.
const DAY: f32 = 0.02;
/// Hai bên của cặp còn kề nhau (m): vừa dáng đã tách chúng xa hơn thế thì cặp hết giá trị.
const KE: f32 = 0.010;
/// Số lượt dời tối đa.
const VONG: usize = 8;

/// Đỉnh `v` và điểm `w` trên tam giác `t` cùng mảnh, cách `x` mét theo hướng ra tại `v` (x > 0: tam giác ở phía ngoài).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cap {
    v: u32,
    t: [u32; 3],
    w: [f32; 3],
    x: f32,
}

/// Cặp gần nhất phía trong và phía ngoài của từng đỉnh.
pub(crate) fn tim_cap(dinh: &[Vec3], huong: &[Vec3], mat: &Mat) -> Vec<Cap> {
    let mut ra = Vec::new();
    for (v, (&p, &n)) in (0u32..).zip(dinh.iter().zip(huong)) {
        let mut gan: [Option<Cap>; 2] = [None; 2];
        mat.giao(p, n, -DAY, DAY, |x, t, w| {
            let g = &mut gan[(x > 0.0) as usize];
            if !t.contains(&v) && g.is_none_or(|c| x.abs() < c.x.abs()) {
                *g = Some(Cap { v, t: *t, w, x });
            }
        });
        ra.extend(gan.into_iter().flatten());
    }
    ra
}

/// Cặp nào đang mỏng hơn lúc đầu (chỉ đòi tới `KHE_LOP`) thì dời phía ngoài ra cho đủ. Không lan sang láng giềng: lan thì
/// mặt trong bị kéo theo rồi lại đẩy mặt ngoài, mảnh phồng dần.
pub(crate) fn giu_day(cap: &[Cap], dinh: &mut [Vec3], huong: &[Vec3]) {
    for _ in 0..VONG {
        let mut can = vec![Vec3::ZERO; dinh.len()];
        let mut doi = |v: u32, b: Vec3| if b.length_squared() > can[v as usize].length_squared() { can[v as usize] = b };
        for c in cap {
            let n = huong[c.v as usize];
            let q: Vec3 = c.t.iter().zip(c.w).map(|(&u, a)| a * dinh[u as usize]).sum();
            let d = q - dinh[c.v as usize];
            if d.length_squared() > KE * KE {
                continue;
            }
            let thieu = c.x.abs().min(KHE_LOP) - d.dot(n) * c.x.signum();
            if thieu > 1e-4 && c.x < 0.0 {
                doi(c.v, thieu * n);
            } else if thieu > 1e-4 {
                let w2: f32 = c.w.iter().map(|a| a * a).sum();
                c.t.iter().zip(c.w).for_each(|(&u, a)| doi(u, thieu * a / w2 * n));
            }
        }
        if can.iter().all(|c| *c == Vec3::ZERO) {
            break;
        }
        dinh.iter_mut().zip(&can).for_each(|(p, c)| *p += *c);
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Tấm vuông 10×10 ô ở độ cao `z`, nghiêng theo `doc`.
    fn tam(z: f32, doc: f32) -> Vec<Vec3> {
        (0..121).map(|k| Vec3::new((k % 11) as f32 * 0.01, (k / 11) as f32 * 0.01, z + doc * (k % 11) as f32)).collect()
    }

    /// Hai mặt cách nhau 6 mm bị ép lẫn vào nhau (mặt lót chọc qua một nửa tấm): mặt ngoài ra lại trên mặt lót ít nhất
    /// `KHE_LOP`, mặt lót đứng yên. Cặp đã rời xa quá `KE` thì không đòi gì.
    #[test]
    fn mat_lot_o_trong() {
        let o: Vec<[u32; 3]> = (0..100).map(|k| k / 10 * 11 + k % 10).flat_map(|a| [[a, a + 1, a + 12], [a, a + 12, a + 11]]).collect();
        let tam3: Vec<[u32; 3]> = o.iter().copied().chain(o.iter().map(|t| t.map(|v| v + 121))).collect();
        let hai = |a: Vec<Vec3>, b: Vec<Vec3>| [a, b].concat();
        let (goc, huong) = (hai(tam(0.0, 0.0), tam(0.006, 0.0)), vec![Vec3::Z; 242]);
        let cap = tim_cap(&goc, &huong, &Mat::moi(&goc, &tam3, &huong));
        let mut ep = hai(tam(0.0, 0.0), tam(-0.002, 0.0004));
        giu_day(&cap, &mut ep, &huong);
        assert_eq!(ep[..121], tam(0.0, 0.0)[..]);
        assert!(ep[121..].iter().all(|p| p.z > KHE_LOP - 2e-4 && p.z < KHE_LOP + 3e-3), "{:?}", &ep[121..132]);
        let mut xa = hai(tam(0.0, 0.0), tam(-0.012, 0.0));
        giu_day(&cap, &mut xa, &huong);
        assert_eq!(xa[121..], tam(-0.012, 0.0)[..]);
    }
}
