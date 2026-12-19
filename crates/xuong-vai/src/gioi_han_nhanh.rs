//! GIỚI HẠN GIÃN NHANH — kết quả TRÙNG BIT `xuong_pbd::buoc_phu::gioi_han_gian` (cùng gói, cùng g), chỉ bỏ các phép
//! thử chắc chắn rỗng. Bản gốc quét MỌI cạnh xuôi rồi ngược tới 64 cặp lượt; trên váy thật nó chiếm ~60 % thời gian bộ
//! giải (đo 2026-12-15: tắt nó, bước con vay 14 → 5,5 ms) vì lượt nào cũng thử lại hàng nghìn cạnh không vượt.
//! Quan sát: phép thử một cạnh chỉ đổi kết quả khi một đầu của nó vừa dời. Giữ cờ "ứng viên" mỗi vị trí cạnh: lượt đầu
//! mọi cạnh; cạnh vừa chiếu → cờ cho MỌI cạnh chung đầu (kể cả chính nó, vì sau chiếu f32 có thể còn nhích vượt). Cạnh
//! không cờ ⇒ hai đầu chưa dời từ lần thử trước (lúc đó không chiếu) ⇒ thử lại cũng không chiếu: bỏ qua y hệt no-op của
//! bản gốc. Thứ tự xuôi/ngược và điều kiện dừng giữ nguyên ⇒ cùng dãy phép chiếu ⇒ trùng bit. Chi phí: O(E/64) quét cờ
//! mỗi lượt + O(số phép chiếu × bậc đỉnh) thay vì O(E) phép thử mỗi lượt.

use crate::kieu::Vec3;
use xuong_pbd::buoc_phu::LUOT_GIOI_HAN;
use xuong_pbd::nhan::GoiKeo;

/// Bộ đệm: kề đỉnh → vị trí cạnh trong gói (CSR) + cờ ứng viên (bitset, quét 64 cạnh một từ).
#[derive(Clone, Debug, Default)]
pub struct GioiHanNhanh {
    dau: Vec<u32>,
    ke: Vec<u32>,
    ung: Vec<u64>,
    so: usize,
    /// Cộng dồn số phép chiếu (chẩn đoán).
    pub so_chieu: u64,
    kich: f32,
}

/// Phép chiếu một cạnh — chép NGUYÊN VĂN `gioi_han_gian` (để trùng bit).
#[inline(always)]
fn mot(x: &mut [Vec3], r: &GoiKeo, he: f32, kich: f32) -> bool {
    let (a, b) = (r.a as usize, r.b as usize);
    let d = x[a] - x[b];
    let (l2, lim2) = (d.length_squared(), r.l0 * r.l0 * he);
    if !(l2 > lim2 * kich) {
        return false;
    }
    let w = r.wa + r.wb;
    if !(l2 > lim2) || !(w > 0.0) || !l2.is_finite() {
        return false;
    }
    let l = l2.sqrt();
    let k = (l - lim2.sqrt()) / (l * w);
    x[a] -= d * (k * r.wa);
    x[b] += d * (k * r.wb);
    true
}

impl GioiHanNhanh {
    /// Dựng bảng kề cho gói `goi` trên `n` đỉnh (gọi lại khi gói đổi). O(n + E).
    pub fn dung(&mut self, n: usize, goi: &[GoiKeo]) {
        self.dau.clear();
        self.dau.resize(n + 1, 0);
        for r in goi {
            self.dau[r.a as usize + 1] += 1;
            self.dau[r.b as usize + 1] += 1;
        }
        (0..n).for_each(|i| self.dau[i + 1] += self.dau[i]);
        self.ke.clear();
        self.ke.resize(self.dau[n] as usize, 0);
        let mut vt: Vec<u32> = self.dau[..n].to_vec();
        for (p, r) in goi.iter().enumerate() {
            for v in [r.a as usize, r.b as usize] {
                self.ke[vt[v] as usize] = p as u32;
                vt[v] += 1;
            }
        }
        self.so = goi.len();
        self.ung.clear();
        self.ung.resize(goi.len().div_ceil(64), 0);
    }

    /// Như `gioi_han_gian(x, goi, g)` (trùng bit, cùng số lượt trả về). `dung` phải đã gọi với đúng gói này.
    pub fn chay(&mut self, x: &mut [Vec3], goi: &[GoiKeo], g: f32) -> u32 {
        self.chay_dung_sai(x, goi, g, 0.0, LUOT_GIOI_HAN)
    }

    /// Như `chay` nhưng chỉ chiếu cạnh dài hơn giới hạn quá tỉ lệ `dung_sai` (chiếu vẫn về ĐÚNG giới hạn). `dung_sai`
    /// = 0 → trùng bit `chay`. Lý do: bản gốc trên váy thật không bao giờ dừng sớm (đo 2026-12-16: luôn đủ 64 cặp lượt
    /// mỗi bước con, ~440 phép chiếu/lượt) vì các cạnh vừa chiếu bị láng giềng đẩy vượt lại một lượng rất nhỏ.
    /// `toi_da` = số cặp lượt tối đa.
    pub fn chay_dung_sai(&mut self, x: &mut [Vec3], goi: &[GoiKeo], g: f32, dung_sai: f32, toi_da: u32) -> u32 {
        self.kich = (1.0 + dung_sai) * (1.0 + dung_sai);
        if !(g > 0.0) {
            return 0;
        }
        assert_eq!(self.so, goi.len(), "GioiHanNhanh: chưa dựng cho gói này");
        let he = (1.0 + g) * (1.0 + g);
        self.ung.fill(!0);
        if let Some(c) = self.ung.last_mut().filter(|_| goi.len() % 64 != 0) {
            *c = (1u64 << (goi.len() % 64)) - 1;
        }
        for luot in 0..toi_da {
            let mut vuot = false;
            // Xuôi: từng từ, bit tăng dần; bit bật sau vị trí hiện tại (cùng lượt) vẫn được lấy như bản gốc.
            for w in 0..self.ung.len() {
                let mut tu = 0u32;
                while tu < 64 {
                    let bits = self.ung[w] & (!0u64 << tu);
                    if bits == 0 {
                        break;
                    }
                    let b = bits.trailing_zeros();
                    vuot |= self.thu(x, goi, w * 64 + b as usize, he);
                    tu = b + 1;
                }
            }
            // Ngược: bit giảm dần; chỉ lấy bit trước vị trí hiện tại.
            for w in (0..self.ung.len()).rev() {
                let mut den = 64u32;
                while den > 0 {
                    let bits = self.ung[w] & (!0u64 >> (64 - den));
                    if bits == 0 {
                        break;
                    }
                    let b = 63 - bits.leading_zeros();
                    vuot |= self.thu(x, goi, w * 64 + b as usize, he);
                    den = b;
                }
            }
            if !vuot {
                return luot + 1;
            }
        }
        toi_da
    }

    /// Thử cạnh ở vị trí `p` (đang có cờ): xoá cờ, chiếu; chiếu được → bật cờ mọi cạnh chung đầu.
    #[inline(always)]
    fn thu(&mut self, x: &mut [Vec3], goi: &[GoiKeo], p: usize, he: f32) -> bool {
        self.ung[p / 64] &= !(1u64 << (p % 64));
        let r = &goi[p];
        if !mot(x, r, he, self.kich) {
            return false;
        }
        self.so_chieu += 1;
        for v in [r.a as usize, r.b as usize] {
            for &q in &self.ke[self.dau[v] as usize..self.dau[v + 1] as usize] {
                self.ung[q as usize / 64] |= 1u64 << (q % 64);
            }
        }
        true
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_pbd::buoc_phu::gioi_han_gian;

    /// Lưới dải 12×12 bị kéo giãn ngẫu nhiên tất định, hàng đầu ghim (w = 0): trùng bit với bản gốc.
    #[test]
    fn trung_bit_ban_goc() {
        let (m, mut s) = (12usize, 0x9e37_79b9u32);
        let mut ngau = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s as f32 / u32::MAX as f32) - 0.5 };
        let x0: Vec<Vec3> = (0..m * m).map(|i| Vec3::new((i % m) as f32 * 0.01, -((i / m) as f32) * 0.01, 0.0)).collect();
        let mut goi = Vec::new();
        for i in 0..m * m {
            let w = |k: usize| if k < m { 0.0 } else { 1.0 };
            for j in [i + 1, i + m] {
                if j < m * m && (j != i + 1 || (i + 1) % m != 0) {
                    goi.push(GoiKeo { a: i as u32, b: j as u32, l0: x0[i].distance(x0[j]), wa: w(i), wb: w(j), alpha: 0.0, nghich_mau: 0.0 });
                }
            }
        }
        let x: Vec<Vec3> = x0.iter().enumerate().map(|(i, p)| *p * Vec3::new(1.0, 1.3, 1.0) + Vec3::new(ngau(), ngau(), ngau()) * 0.004 * (i >= m) as u32 as f32).collect();
        let mut gh = GioiHanNhanh::default();
        gh.dung(m * m, &goi);
        for g in [0.0, 0.01, 0.04, 0.2] {
            let (mut a, mut b) = (x.clone(), x.clone());
            let luot = gioi_han_gian(&mut a, &goi, g);
            assert!(g == 0.0 || luot > 1, "phép thử phải có chiếu (g {g})");
            assert_eq!(luot, gh.chay(&mut b, &goi, g));
            assert!(a.iter().zip(&b).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)), "lệch bit g {g}");
        }
    }
}
