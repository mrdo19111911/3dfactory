//! Dữ liệu giả cho khép (MAT-2.4): đầu giả `gia::dau_gia` thêm hai vỏ mí (chỏm cầu quanh nhãn cầu, bán kính
//! nhãn cầu + 1,5 mm) có khe mí hình hạnh nhân, khe giữa = `khe` (dây cung), hai khoé hàn chung một đỉnh.

use crate::gia::dau_gia;
use crate::kieu::{CapKhep, Vec3};

/// Tâm và bán kính hai nhãn cầu của `dau_gia` (trái nhân vật = +x trước).
pub const NHAN_CAU: [(Vec3, f32); 2] = [(Vec3::new(0.032, 0.02, 0.062), 0.012), (Vec3::new(-0.032, 0.02, 0.062), 0.012)];
/// Vỏ mí cách mặt nhãn cầu.
pub const DAY_MI: f32 = 0.0015;
/// Số cột (dọc khe) và số hàng mỗi mí.
const COT: usize = 17;
const HANG: usize = 12;
/// Nửa góc ngang của vỏ mí và góc cao tới mép ngoài (độ).
const NUA_NGANG: f32 = 45.0;
pub const CAO: f32 = 70.0;

/// Một mí giả: cặp bờ (trên ↔ dưới), đỉnh mí trên / mí dưới (trừ hai khoé hàn), tâm + bán kính vỏ.
#[derive(Clone, Debug, PartialEq)]
pub struct MotMi {
    pub cap: CapKhep,
    pub tren: Vec<u32>,
    pub duoi: Vec<u32>,
    pub tam: Vec3,
    pub ban_kinh: f32,
}

/// Đầu giả có hai vỏ mí với khe giữa `khe` (mét).
pub fn dau_gia_mi(khe: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<MotMi>) {
    let (mut d, mut t) = dau_gia();
    let mi = NHAN_CAU.iter().map(|&(c, r)| them_mi(&mut d, &mut t, c, r + DAY_MI, khe)).collect();
    (d, t, mi)
}

/// Thêm một vỏ mí quanh tâm `c` bán kính `r` vào lưới; trả thông tin mí.
pub fn them_mi(d: &mut Vec<Vec3>, t: &mut Vec<[u32; 3]>, c: Vec3, r: f32, khe: f32) -> MotMi {
    them_mi_mu(d, t, c, r, khe, 1.0)
}

/// Như `them_mi`, góc bờ theo cột = a0 · cos(π/2 · φ/φmax)^`mu` (mu < 1: khe tròn đầy hơn; 1: hạnh nhân).
/// Cùng topology với mọi `khe`, `r`, `mu` (dùng dựng các dáng thử của MAT-2.5).
pub fn them_mi_mu(d: &mut Vec<Vec3>, t: &mut Vec<[u32; 3]>, c: Vec3, r: f32, khe: f32, mu: f32) -> MotMi {
    let a0 = (khe * 0.5 / r).clamp(0.0, 1.0).asin();
    let (phi_max, psi_max) = (NUA_NGANG.to_radians(), CAO.to_radians());
    let diem = |phi: f32, psi: f32| c + r * Vec3::new(psi.cos() * phi.sin(), psi.sin(), psi.cos() * phi.cos());
    let mut chi = [vec![0u32; HANG * COT], vec![0u32; HANG * COT]];
    let (mut tren, mut duoi) = (Vec::new(), Vec::new());
    for (ben, dau) in [(0usize, 1.0f32), (1, -1.0)] {
        for i in 0..HANG {
            for j in 0..COT {
                let phi = -phi_max + 2.0 * phi_max * j as f32 / (COT - 1) as f32;
                let khoe = j == 0 || j == COT - 1;
                if ben == 1 && i == 0 && khoe {
                    chi[1][j] = chi[0][j]; // hàn khoé
                    continue;
                }
                let a = if khoe { 0.0 } else { a0 * (std::f32::consts::FRAC_PI_2 * phi / phi_max).cos().powf(mu) };
                let psi = a + (psi_max - a) * i as f32 / (HANG - 1) as f32;
                chi[ben][i * COT + j] = d.len() as u32;
                if !(i == 0 && khoe) {
                    if ben == 0 { tren.push(d.len() as u32) } else { duoi.push(d.len() as u32) }
                }
                d.push(diem(phi, dau * psi));
            }
        }
    }
    for g in &chi {
        for i in 0..HANG - 1 {
            for j in 0..COT - 1 {
                let [a, b, cc, e] = [g[i * COT + j], g[i * COT + j + 1], g[(i + 1) * COT + j + 1], g[(i + 1) * COT + j]];
                for mut tg in [[a, b, cc], [a, cc, e]] {
                    let [p, q, s] = tg.map(|v| d[v as usize]);
                    if (q - p).cross(s - p).dot((p + q + s) / 3.0 - c) < 0.0 {
                        tg.swap(1, 2);
                    }
                    t.push(tg);
                }
            }
        }
    }
    let cap = CapKhep { tren: (1..COT - 1).map(|j| chi[0][j]).collect(), duoi: (1..COT - 1).map(|j| chi[1][j]).collect() };
    MotMi { cap, tren, duoi, tam: c, ban_kinh: r }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khe_giua_dung() {
        let (d, t, mi) = dau_gia_mi(0.008);
        assert_eq!(mi.len(), 2);
        let m = &mi[0];
        let giua = COT / 2 - 1;
        let khe = d[m.cap.tren[giua] as usize].distance(d[m.cap.duoi[giua] as usize]);
        assert!((khe - 0.008).abs() < 1e-6, "{khe}");
        assert_eq!(m.tren.len(), HANG * COT - 2);
        assert!(m.tren.iter().chain(&m.duoi).all(|&v| (d[v as usize].distance(m.tam) - m.ban_kinh).abs() < 1e-6));
        assert!(t.iter().all(|tg| tg.iter().all(|&v| (v as usize) < d.len())));
    }
}
