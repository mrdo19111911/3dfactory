//! Trọng số da MƯỢT THEO KHÔNG GIAN cho phần LBS của bám mặt (`bam_mat`): w(p) = chuẩn hoá Σᵥ K(|p − v|)·wᵥ trên
//! các đỉnh thân v, K Gauss bán kính σ(p) = kẹp(`ti_sigma`·d(p), `sigma_min`, `sigma_max`), d(p) = kc nghỉ tới thân.
//! Hai đỉnh áo kề → gần như cùng trọng số (không nhảy theo tam giác thân gần nhất như nội suy trọng tâm); đỉnh xa
//! thân trộn biến đổi xương trên vùng rộng (giữa hai đùi → trộn hai đùi). Lưới ô trên đỉnh thân, duyệt ô theo thứ tự
//! cố định, cộng f64 → lặp lại từng bit. Giữ ≤ `SO_XUONG_TOI_DA` xương, xếp giảm dần (hoà → xương nhỏ trước).

use crate::chuyen_trong_so::SO_XUONG_TOI_DA;
use crate::kieu::{Da, Vec3};

/// Tham số trọng số mượt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoDaMuot {
    pub sigma_min: f32,
    pub sigma_max: f32,
    pub ti_sigma: f32,
    /// Cạnh ô lưới (m).
    pub o: f32,
}

impl Default for ThamSoDaMuot {
    fn default() -> Self {
        ThamSoDaMuot { sigma_min: 0.01, sigma_max: 0.08, ti_sigma: 0.5, o: 0.04 }
    }
}

/// Lưới ô đỉnh thân: ô (sắp theo khoá) → đỉnh.
struct Luoi {
    goc: Vec3,
    o: f32,
    kich: [i32; 3],
    dau: Vec<u32>,
    dinh: Vec<u32>,
}

impl Luoi {
    fn moi(dinh: &[Vec3], o: f32) -> Luoi {
        let lo = dinh.iter().fold(Vec3::INFINITY, |m, &p| m.min(p));
        let hi = dinh.iter().fold(Vec3::NEG_INFINITY, |m, &p| m.max(p));
        let kich = (((hi - lo) / o).floor() + 1.0).to_array().map(|x| (x as i32).max(1));
        let n = (kich[0] * kich[1] * kich[2]) as usize;
        let mut l = Luoi { goc: lo, o, kich, dau: vec![0; n + 1], dinh: vec![0; dinh.len()] };
        let khoa: Vec<usize> = dinh.iter().map(|&p| l.khoa(l.o_cua(p))).collect();
        khoa.iter().for_each(|&k| l.dau[k + 1] += 1);
        (0..n).for_each(|k| l.dau[k + 1] += l.dau[k]);
        let mut ghi = l.dau.clone();
        for (i, &k) in khoa.iter().enumerate() {
            l.dinh[ghi[k] as usize] = i as u32;
            ghi[k] += 1;
        }
        l
    }

    fn o_cua(&self, p: Vec3) -> [i32; 3] {
        let f = ((p - self.goc) / self.o).floor().to_array();
        [0, 1, 2].map(|i| (f[i] as i32).clamp(0, self.kich[i] - 1))
    }

    fn khoa(&self, c: [i32; 3]) -> usize {
        ((c[2] * self.kich[1] + c[1]) * self.kich[0] + c[0]) as usize
    }
}

/// Da mượt cho đỉnh áo `ao` (kc nghỉ tới thân `kc`, không hữu hạn → `sigma_max`) từ da thân.
pub fn da_muot(ao: &[Vec3], kc: &[f32], than_dinh: &[Vec3], than_da: &Da, ts: &ThamSoDaMuot) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    if than_dinh.is_empty() {
        da.con_tro.resize(ao.len() + 1, 0);
        return da;
    }
    let luoi = Luoi::moi(than_dinh, ts.o);
    let so_xuong = than_da.xuong.iter().copied().max().map_or(0, |m| m as usize + 1);
    let (mut tong, mut cham) = (vec![0.0f64; so_xuong], Vec::<u32>::new());
    for (&p, &d) in ao.iter().zip(kc) {
        let d = if d.is_finite() { d } else { ts.sigma_max / ts.ti_sigma.max(1e-6) };
        let s = (ts.ti_sigma * d).clamp(ts.sigma_min, ts.sigma_max);
        let r = d + 3.0 * s;
        let (a, b) = (luoi.o_cua(p - Vec3::splat(r)), luoi.o_cua(p + Vec3::splat(r)));
        let k = 1.0 / (2.0 * (s as f64) * (s as f64));
        for z in a[2]..=b[2] {
            for y in a[1]..=b[1] {
                let (d0, d1) = (luoi.khoa([a[0], y, z]), luoi.khoa([b[0], y, z]));
                for &v in &luoi.dinh[luoi.dau[d0] as usize..luoi.dau[d1 + 1] as usize] {
                    let r2 = than_dinh[v as usize].distance_squared(p);
                    if r2 > r * r {
                        continue;
                    }
                    let g = (-(r2 as f64 - (d * d) as f64) * k).exp();
                    let (xs, ws) = than_da.hang(v as usize);
                    for (&x, &w) in xs.iter().zip(ws) {
                        if tong[x as usize] == 0.0 {
                            cham.push(x);
                        }
                        tong[x as usize] += g * w as f64;
                    }
                }
            }
        }
        let mut h: Vec<(u32, f64)> = cham.iter().map(|&x| (x, tong[x as usize])).filter(|e| e.1 > 0.0).collect();
        cham.iter().for_each(|&x| tong[x as usize] = 0.0);
        cham.clear();
        h.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        h.truncate(SO_XUONG_TOI_DA);
        let t: f64 = h.iter().map(|e| e.1).sum();
        for (x, w) in h {
            da.xuong.push(x);
            da.trong_so.push((w / t) as f32);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}
