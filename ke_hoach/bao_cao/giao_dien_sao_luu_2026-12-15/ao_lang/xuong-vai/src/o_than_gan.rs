//! Truy vấn trên cây hộp bao thân `o_than::OThan` (VAI-2.7): `an_toan` (có tam giác nguy nào trong bán kính d) và
//! `gan_nhat` (tam giác gần nhất CHÍNH XÁC trong bán kính r; dấu như đo vét cạn: tổng (p − q)·n/|p − q| của các tam
//! giác hoà khoảng cách, tương đối 2e-4). Duyệt sâu bằng ngăn xếp cố định, con gần trước, cắt tỉa theo hộp.

use crate::kieu::Vec3;
use crate::mat_tam::MatTam;
use crate::o_than::{kc2_hop, OThan, SO_TANG_O};
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Độ sâu ngăn xếp tối đa (cây cân bằng: thừa).
const NGAN: usize = 64;

impl OThan {
    /// Đỉnh `p` cách tam giác đi bộ `d` có chắc đúng không: không lá nào chứa tam giác nguy mà hộp cách p ≤ d.
    /// Không có cây / không tam giác nguy → true; d NaN → false.
    pub fn an_toan(&self, p: Vec3, d: f32) -> bool {
        if !self.co_cay || !self.co_nguy {
            return true;
        }
        if !(d >= 0.0) {
            return false;
        }
        let can = d * (1.0 + 1e-4) + 1e-6;
        if self.loc_o(p, can) {
            return true;
        }
        let r2 = can * can;
        let (mut ngan, mut so) = ([0u32; NGAN], 1);
        while so > 0 {
            so -= 1;
            let i = ngan[so] as usize;
            let n = self.nut[i];
            if self.nut_nguy[i] != self.tem || kc2_hop(p, n.lo, n.hi) > r2 {
                continue;
            }
            if n.so > 0 {
                if self.la[n.con as usize..(n.con + n.so) as usize].iter().any(|&t| self.tam_nguy[t as usize] == self.tem) {
                    return false;
                }
            } else if so + 2 <= NGAN {
                (ngan[so], ngan[so + 1]) = (n.con, n.con + 1);
                so += 2;
            } else {
                return false;
            }
        }
        true
    }

    /// Lọc nhanh: khối 2×2×2 ô (tầng nhỏ nhất có nửa cạnh ô ≥ r) quanh p không có ô nguy → chắc chắn không lá nguy
    /// nào cách p ≤ r (khối chứa lập phương p ± r). false = chưa biết.
    fn loc_o(&self, p: Vec3, r: f32) -> bool {
        for l in 0..SO_TANG_O {
            let c = self.o_canh * (1 << l) as f32;
            if c * 0.5 < r {
                continue;
            }
            let kl = self.o_kich.map(|k| (k + (1 << l) - 1) >> l);
            let b = ((p - self.o_goc) / c - 0.5).floor().to_array().map(|x| x as i32);
            for z in b[2].max(0)..=(b[2] + 1).min(kl[2] - 1) {
                for y in b[1].max(0)..=(b[1] + 1).min(kl[1] - 1) {
                    for x in b[0].max(0)..=(b[0] + 1).min(kl[0] - 1) {
                        if self.o_nguy[l][((z * kl[1] + y) * kl[0] + x) as usize] == self.tem {
                            return false;
                        }
                    }
                }
            }
            return true;
        }
        false
    }

    /// Tam giác gần `p` nhất trong bán kính `r`: (kc có dấu, điểm gần, tam giác). None: không có tam giác nào trong
    /// r, hoặc không có cây.
    pub fn gan_nhat(&self, p: Vec3, r: f32, dinh: &[Vec3], tam: &[[u32; 3]], mat: &[MatTam]) -> Option<(f32, Vec3, u32)> {
        self.gan_nhat_loc(p, r, dinh, tam, mat, false)
    }

    fn gan_nhat_loc(&self, p: Vec3, r: f32, dinh: &[Vec3], tam: &[[u32; 3]], mat: &[MatTam], chi_nguy: bool)
        -> Option<(f32, Vec3, u32)> {
        if !self.co_cay || !(r >= 0.0) || (chi_nguy && !self.co_nguy) {
            return None;
        }
        let (mut tot, mut s, mut bi, mut q_tot) = (r * r, 0.0f32, u32::MAX, p);
        let (mut ngan, mut so) = ([(0u32, 0.0f32); NGAN], 1);
        ngan[0] = (0, kc2_hop(p, self.nut[0].lo, self.nut[0].hi));
        while so > 0 {
            so -= 1;
            let (i, k2) = ngan[so];
            if k2 > tot * (1.0 + 2e-4) + 1e-14 || (chi_nguy && self.nut_nguy[i as usize] != self.tem) {
                continue;
            }
            let n = self.nut[i as usize];
            if n.so == 0 {
                let (a, b) = (self.nut[n.con as usize], self.nut[n.con as usize + 1]);
                let (ka, kb) = (kc2_hop(p, a.lo, a.hi), kc2_hop(p, b.lo, b.hi));
                // Con gần đẩy vào sau → lấy ra trước.
                let (xa, xb) = if ka <= kb { ((n.con + 1, kb), (n.con, ka)) } else { ((n.con, ka), (n.con + 1, kb)) };
                if so + 2 <= NGAN {
                    (ngan[so], ngan[so + 1]) = (xa, xb);
                    so += 2;
                }
                continue;
            }
            for &t in &self.la[n.con as usize..(n.con + n.so) as usize] {
                if chi_nguy && self.tam_nguy[t as usize] != self.tem {
                    continue;
                }
                let m = &mat[t as usize];
                let e = p - m.a;
                let dp = e.dot(m.n);
                // kc tới mặt phẳng là cận dưới; hình chiếu trong tam giác → điểm gần nhất chính là hình chiếu.
                if dp * dp > tot * (1.0 + 2e-4) + 1e-14 && m.n != Vec3::ZERO {
                    continue;
                }
                let (v, w) = (e.dot(m.g1), e.dot(m.g2));
                let q = if m.n != Vec3::ZERO && v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                    p - dp * m.n
                } else {
                    let [ta, tb, tc] = tam[t as usize].map(|i| dinh[i as usize]);
                    diem_gan_tam_giac(p, ta, tb, tc).0
                };
                let v = p - q;
                let l2 = v.length_squared();
                if l2 > tot * (1.0 + 2e-4) + 1e-14 {
                    continue;
                }
                let dn = if l2 > 1e-18 { v.dot(mat[t as usize].n) / l2.sqrt() } else { 0.0 };
                s = if bi == u32::MAX || l2 < tot * (1.0 - 2e-4) { dn } else { s + dn };
                if bi == u32::MAX || l2 < tot {
                    (tot, bi, q_tot) = (l2, t, q);
                }
            }
        }
        (bi != u32::MAX).then(|| (if s < 0.0 { -tot.sqrt() } else { tot.sqrt() }, q_tot, bi))
    }
}
