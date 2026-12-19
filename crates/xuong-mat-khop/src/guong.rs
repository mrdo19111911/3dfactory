//! Gương trái/phải (x = 0) cho khớp L3: ghép đỉnh gương (theo vị trí, `xuong_mat_xuong::doi_xung::guong_dinh`) và
//! xương gương (theo DA: xương c là gương của b khi trọng số của c ở đỉnh gương khớp trọng số của b — ghép theo
//! hình học đầu xương không đủ vì `lip.B.L`/`lip.B.R` chung đầu ở giữa môi). Dùng để ép nghiệm gương cho cặp núm
//! L/R có đích gương nhau: giải một bên rồi lật (MAT-6.1: bộ giải riêng từng bên lệch tới 3,4 mm).
//! Chi phí dựng O(n + nnz(da)·k), k ≤ 8 ảnh hưởng.

use crate::kieu::{KhopXuong, Trs, VaoKhop};
use glam::{DQuat, DVec3};
use std::collections::HashMap;
use xuong_mat_xuong::doi_xung::{guong_dinh, DUNG_SAI_DINH, KHONG_GUONG};

/// Xương b ghép với c khi độ trùng (kiểu Jaccard, trên đỉnh có gương) s / (T_b + T_c − s) ≥ tỉ lệ này, với
/// s = Σ min(w_b(i), w_c(σi)), T = tổng trọng số — chia cho cả T_c để xương phủ rộng hơn (vd `lip.T.R.001` trùm cả
/// vùng của `moi.ngoai.R.06`) không thắng; ghép đúng cho ≈ 1, trọng số đã đối xứng hoá (MAT-4.4).
const KHOP_XUONG: f64 = 0.9;
/// Hai đích gương nhau khi mọi đỉnh lệch gương ≤ tỉ lệ này × |delta| lớn nhất (L3 nguồn lệch ≤ 0,7 %).
pub const DUNG_SAI_DICH: f64 = 0.02;

/// Bảng gương của một đầu vào khớp (`KHONG_GUONG` = không có).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Guong {
    pub dinh: Vec<u32>,
    pub xuong: Vec<u32>,
}

/// Phản chiếu véc-tơ qua x = 0.
fn lat_v(v: DVec3) -> DVec3 {
    DVec3::new(-v.x, v.y, v.z)
}

impl Guong {
    /// Dựng bảng gương; chỉ ghép xương `duoc_doi` với nhau (xương đứng yên không cần gương).
    pub fn moi(vao: &VaoKhop) -> Guong {
        let dinh = guong_dinh(vao.nen, DUNG_SAI_DINH);
        let so_x = vao.dau.len();
        let doi = |b: u32| vao.duoc_doi.get(b as usize).copied().unwrap_or(false);
        let (mut cap, mut tong) = (HashMap::<(u32, u32), f64>::new(), vec![0.0f64; so_x]);
        for (i, &j) in dinh.iter().enumerate().filter(|(i, &j)| j != KHONG_GUONG && *i < vao.da.so_dinh()) {
            let ((xa, wa), (xb, wb)) = (vao.da.hang(i), vao.da.hang(j as usize));
            for (&b, &w) in xa.iter().zip(wa).filter(|(&b, _)| doi(b)) {
                tong[b as usize] += w as f64;
                for (&c, &w2) in xb.iter().zip(wb).filter(|(&c, _)| doi(c)) {
                    *cap.entry((b, c)).or_default() += w.min(w2) as f64;
                }
            }
        }
        // Ứng viên tốt nhất của từng xương; hoà thì lấy chỉ số nhỏ (tất định dù HashMap không có thứ tự).
        let mut tot = vec![(KHONG_GUONG, 0.0f64); so_x];
        for (&(b, c), &s) in &cap {
            let (t, j) = (&mut tot[b as usize], s / (tong[b as usize] + tong[c as usize] - s).max(1e-30));
            if j > t.1 || (j == t.1 && c < t.0) {
                *t = (c, j);
            }
        }
        let mot: Vec<u32> = tot.iter().map(|&(c, j)| if j >= KHOP_XUONG { c } else { KHONG_GUONG }).collect();
        let xuong = (0..so_x).map(|b| match mot[b] {
            c if c != KHONG_GUONG && mot[c as usize] == b as u32 => c,
            _ => KHONG_GUONG,
        }).collect();
        Guong { dinh, xuong }
    }

    /// Hai đích dày `a`, `b` (cùng số đỉnh) gương nhau trong `DUNG_SAI_DICH`.
    pub fn la_cap(&self, a: &[DVec3], b: &[DVec3]) -> bool {
        let lon = a.iter().map(|v| v.length()).fold(0.0, f64::max);
        let nguong = DUNG_SAI_DICH * lon;
        if lon <= 0.0 || a.len() != b.len() || a.len() != self.dinh.len() {
            return false;
        }
        (0..a.len()).all(|i| match self.dinh[i] {
            KHONG_GUONG => a[i].length() <= nguong && b[i].length() <= nguong,
            j => (lat_v(a[i]) - b[j as usize]).length() <= nguong,
        })
    }

    /// Lật nghiệm `k` sang bên kia: xương b → gương c; R' = M R M, t' = M t + (I − R')(M đầu_b − đầu_c) (giữ đúng
    /// biến đổi gương dù đầu hai xương lệch gương vài mm). Có xương không có gương → None.
    pub fn lat(&self, k: &KhopXuong, vao: &VaoKhop) -> Option<Vec<(u32, Trs)>> {
        k.xuong.iter().map(|&(b, trs)| {
            let c = *self.xuong.get(b as usize).filter(|&&c| c != KHONG_GUONG)?;
            let (hb, hc) = (vao.dau.get(b as usize)?.as_dvec3(), vao.dau.get(c as usize)?.as_dvec3());
            let r = trs.r.as_dquat();
            let r2 = DQuat::from_xyzw(r.x, -r.y, -r.z, r.w).normalize();
            let t2 = lat_v(trs.t.as_dvec3()) + (lat_v(hb) - hc) - r2 * (lat_v(hb) - hc);
            Some((c, Trs { t: t2.as_vec3(), r: r2.as_quat(), s: trs.s }))
        }).collect()
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia_luoi::luoi_gia;

    #[test]
    fn ghep_dung_bang_gia() {
        let g = luoi_gia();
        let duoc = vec![true; g.dau.len()];
        let vao = VaoKhop { nen: &g.nen, da: &g.da, dau: &g.dau, duoc_doi: &duoc };
        let gu = Guong::moi(&vao);
        assert_eq!(gu.dinh, g.guong_dinh);
        assert_eq!(gu.xuong, g.guong_xuong);
        // Lật hai lần = như cũ.
        let trs = Trs { t: glam::Vec3::new(0.001, -0.002, 0.0005), r: glam::Quat::from_rotation_y(0.1) * glam::Quat::from_rotation_x(0.05), s: glam::Vec3::ONE };
        let k = KhopXuong { xuong: vec![(4, trs)], ..Default::default() };
        let mot = gu.lat(&k, &vao).unwrap();
        let hai = gu.lat(&KhopXuong { xuong: mot, ..Default::default() }, &vao).unwrap();
        assert_eq!(hai[0].0, 4);
        assert!(hai[0].1.t.distance(trs.t) < 1e-7 && hai[0].1.r.dot(trs.r).abs() > 1.0 - 1e-6);
    }
}
