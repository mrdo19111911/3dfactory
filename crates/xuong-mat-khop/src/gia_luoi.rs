//! Lưới giả cho test khớp L3: chỏm cầu r = 9 cm (lưới 61 × 46 đỉnh, bước 2 mm, mặt +z), xương 0 = `head` (tâm cầu,
//! trọng số nền nhỏ khắp nơi) + 15 xương mặt trên da (5 cột x × 3 hàng y, đối xứng qua x = 0), trọng số Gauss
//! w = exp(−d²/2σ²) − e⁻² (σ = 8 mm, bằng 0 từ d = 2σ nên ≤ 6 ảnh hưởng, KHÔNG cắt theo hạng — cắt theo hạng làm
//! lệch gương ở đỉnh hoà trọng số), chuẩn hoá. Có bảng gương đỉnh/xương và LBS tham chiếu (f32, viết riêng, không dùng
//! đường tính của bộ giải) để test sinh đích và tự đo.

use crate::kieu::{Da, Hinh, Trs, Vec3};

pub const R_CAU: f32 = 0.09;
const NX: usize = 61;
const NY: usize = 46;
const BUOC: f32 = 0.002;
const SIGMA: f32 = 0.008;
const COT_X: [f32; 5] = [-0.03, -0.015, 0.0, 0.015, 0.03];
const HANG_Y: [f32; 3] = [-0.015, 0.0, 0.015];

/// Lưới giả có da.
pub struct LuoiGia {
    pub nen: Vec<Vec3>,
    pub da: Da,
    pub dau: Vec<Vec3>,
    /// Đỉnh/xương gương qua x = 0.
    pub guong_dinh: Vec<u32>,
    pub guong_xuong: Vec<u32>,
}

fn tren_cau(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, (R_CAU * R_CAU - x * x - y * y).sqrt())
}

/// Dựng lưới giả (tất định).
pub fn luoi_gia() -> LuoiGia {
    let toa = |k: usize, n: usize| (k as f32 - (n - 1) as f32 / 2.0) * BUOC;
    let nen: Vec<Vec3> = (0..NY).flat_map(|iy| (0..NX).map(move |ix| tren_cau(toa(ix, NX), toa(iy, NY)))).collect();
    let guong_dinh = (0..NY).flat_map(|iy| (0..NX).map(move |ix| (iy * NX + NX - 1 - ix) as u32)).collect();
    let mut dau = vec![Vec3::ZERO];
    let mut guong_xuong = vec![0u32];
    for (iy, &y) in HANG_Y.iter().enumerate() {
        for (ix, &x) in COT_X.iter().enumerate() {
            dau.push(tren_cau(x, y));
            guong_xuong.push((1 + iy * COT_X.len() + COT_X.len() - 1 - ix) as u32);
        }
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for p in &nen {
        let mut hang: Vec<(u32, f32)> = vec![(0, 0.05)];
        let gauss = |d: &Vec3| (-(p.distance_squared(*d)) / (2.0 * SIGMA * SIGMA)).exp() - (-2.0f32).exp();
        hang.extend(dau.iter().enumerate().skip(1).map(|(b, d)| (b as u32, gauss(d))).filter(|h| h.1 > 0.0));
        let tong: f32 = hang.iter().map(|h| h.1).sum();
        for (b, w) in hang {
            da.xuong.push(b);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    LuoiGia { nen, da, dau, guong_dinh, guong_xuong }
}

/// LBS tham chiếu: p + Σ w (dau + R (p − dau) + t − p) với tư thế lệch `tu_the` (xương vắng = đứng yên).
pub fn lbs_gia(nen: &[Vec3], da: &Da, dau: &[Vec3], tu_the: &[(u32, Trs)]) -> Vec<Vec3> {
    let mut tt = vec![Trs::DON_VI; dau.len()];
    for &(b, t) in tu_the {
        tt[b as usize] = t;
    }
    (0..nen.len())
        .map(|i| {
            let (xs, ws) = da.hang(i);
            let p = nen[i];
            xs.iter().zip(ws).fold(p, |q, (&b, &w)| {
                let (h, t) = (dau[b as usize], &tt[b as usize]);
                q + (h + t.r * (p - h) + t.t - p) * w
            })
        })
        .collect()
}

/// Hình (thưa, bỏ delta < 1e-9 m) từ lưới đạt `dat` so với `nen`.
pub fn hinh_tu_luoi(ten: &str, nen: &[Vec3], dat: &[Vec3]) -> Hinh {
    let mut h = Hinh { ten: ten.into(), chi_so: Vec::new(), delta: Vec::new() };
    for (i, (a, b)) in dat.iter().zip(nen).enumerate() {
        if a.distance(*b) > 1e-9 {
            h.chi_so.push(i as u32);
            h.delta.push(*a - *b);
        }
    }
    h
}

/// Lệch lớn nhất (mm) giữa hai lưới.
pub fn lech_max_mm(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| p.distance(*q) * 1000.0).fold(0.0, f32::max)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn luoi_gia_doi_xung_va_da_hop_le() {
        let g = luoi_gia();
        g.da.kiem(g.nen.len(), g.dau.len()).unwrap();
        assert!((5..=8).contains(&g.da.nhieu_nhat()), "{}", g.da.nhieu_nhat());
        for (i, &j) in g.guong_dinh.iter().enumerate() {
            let (p, q) = (g.nen[i], g.nen[j as usize]);
            assert!((p.x + q.x).abs() < 1e-7 && (p.y - q.y).abs() < 1e-7);
        }
        for (b, &c) in g.guong_xuong.iter().enumerate() {
            assert!((g.dau[b].x + g.dau[c as usize].x).abs() < 1e-7);
        }
    }
}
