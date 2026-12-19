//! Ảnh kiểm bằng mắt VAI-2.3: dựng tam giác trên CPU (chiếu trực giao, bộ đệm sâu, tô phẳng theo |cos| pháp
//! tuyến–hướng nhìn), thân xám + mỗi mảnh một màu, hai góc: trước (máy ở +z nhìn −z) và bên (máy ở +x nhìn −x).
//! Ghi PPM nhị phân (P6). Khung theo hộp bao chung + 5 % lề, điểm ảnh vuông. Tam giác không hữu hạn bị bỏ qua.

use std::path::Path;
use xuong_vai::kieu::Vec3;

const RONG: usize = 400;
const CAO: usize = 640;
const MAU: [[f32; 3]; 6] = [[230., 110., 40.], [60., 150., 230.], [90., 200., 90.], [220., 80., 160.], [240., 210., 60.], [150., 100., 230.]];

/// Lưới mượn: (đỉnh, tam giác).
pub type Luoi<'a> = (&'a [Vec3], &'a [[u32; 3]]);

/// Ghi `<thu_muc>/<ten>_truoc.ppm` và `<ten>_ben.ppm`.
pub fn ghi_hai_goc(thu_muc: &Path, ten: &str, than: Luoi, manh: &[Luoi]) -> std::io::Result<()> {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for p in manh.iter().chain(std::iter::once(&than)).flat_map(|l| l.0.iter()).filter(|p| p.is_finite()) {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let tam = 0.5 * (lo + hi);
    let co = (hi - lo).max(Vec3::splat(1e-3)) * 1.05;
    for (duoi, ben) in [("truoc", false), ("ben", true)] {
        let ngang = if ben { co.z } else { co.x };
        let ty = (RONG as f32 / ngang).min(CAO as f32 / co.y);
        let mut anh = vec![30u8; RONG * CAO * 3];
        let mut sau = vec![f32::NEG_INFINITY; RONG * CAO];
        let chieu = |p: Vec3| {
            let q = p - tam;
            // Trước: (x, y), sâu = z. Bên: (−z, y), sâu = x. Gần máy = sâu lớn.
            let (u, v, d) = if ben { (-q.z, q.y, q.x) } else { (q.x, q.y, q.z) };
            Vec3::new(u * ty + 0.5 * RONG as f32, 0.5 * CAO as f32 - v * ty, d)
        };
        let nhin = if ben { Vec3::X } else { Vec3::Z };
        ve(&mut anh, &mut sau, than, [175., 175., 180.], &chieu, nhin);
        for (k, m) in manh.iter().enumerate() {
            ve(&mut anh, &mut sau, *m, MAU[k % MAU.len()], &chieu, nhin);
        }
        let mut b = format!("P6\n{RONG} {CAO}\n255\n").into_bytes();
        b.extend(anh);
        std::fs::write(thu_muc.join(format!("{ten}_{duoi}.ppm")), b)?;
    }
    Ok(())
}

fn ve(anh: &mut [u8], sau: &mut [f32], l: Luoi, mau: [f32; 3], chieu: &dyn Fn(Vec3) -> Vec3, nhin: Vec3) {
    for t in l.1 {
        let [a, b, c] = t.map(|i| l.0[i as usize]);
        let n = (b - a).cross(c - a);
        if !(a.is_finite() && b.is_finite() && c.is_finite()) || !(n.length_squared() > 0.0) {
            continue;
        }
        let sang = 0.3 + 0.7 * n.normalize().dot(nhin).abs();
        let [pa, pb, pc] = [a, b, c].map(chieu);
        let dt = (pb.x - pa.x) * (pc.y - pa.y) - (pc.x - pa.x) * (pb.y - pa.y);
        if dt.abs() < 1e-12 {
            continue;
        }
        let kep = |v: f32, n: usize| (v.max(0.0) as usize).min(n - 1);
        let (x0, x1) = (kep(pa.x.min(pb.x).min(pc.x), RONG), kep(pa.x.max(pb.x).max(pc.x), RONG));
        let (y0, y1) = (kep(pa.y.min(pb.y).min(pc.y), CAO), kep(pa.y.max(pb.y).max(pc.y), CAO));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = ((px - pa.x) * (pc.y - pa.y) - (pc.x - pa.x) * (py - pa.y)) / dt;
                let w2 = ((pb.x - pa.x) * (py - pa.y) - (px - pa.x) * (pb.y - pa.y)) / dt;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let d = w0 * pa.z + w1 * pb.z + w2 * pc.z;
                let k = y * RONG + x;
                if d > sau[k] {
                    sau[k] = d;
                    for (ch, m) in mau.iter().enumerate() {
                        anh[3 * k + ch] = (m * sang) as u8;
                    }
                }
            }
        }
    }
}
