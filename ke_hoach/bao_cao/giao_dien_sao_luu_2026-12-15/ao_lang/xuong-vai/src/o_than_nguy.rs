//! Tam giác thân NGUY (VAI-2.7): có tam giác khác cách ≤ m mà (a) hai pháp tuyến có thể ngược nhau quá ~96° — nếp
//! gập LBS tự chồng, hai phần thân áp nhau — hoặc (b) LÚC DỰNG cách xa nhau (> `HE_SO_XA`·m) — phần thân khác chồng
//! lên cùng hướng (khớp gập rất sâu). Ở đó đi bộ (cực tiểu cục bộ trên một tấm) có thể sai. Duyệt cặp nút cây (tự
//! cặp và cặp hộp cách ≤ m); cắt tỉa khi cận dưới tích pháp tuyến (theo hộp) ≥ ngưỡng VÀ hộp lúc dựng của hai nút
//! cách ≤ `HE_SO_XA`·m; tới cặp lá → xét từng cặp tam giác. Mặt cong trơn và cạnh lồi 90° (nắp trụ) bị cắt sớm.
//! Song song (2026-12-12; trước đây ~1,3 s/khung trên thân A 72k tam giác — ngón tay, tai, môi có hai mặt ngược nhau
//! cách < m): mở cặp theo chiều rộng tới ≥ `CAP_MOI_LUONG`·số luồng việc, các luồng lấy việc động (bộ đếm nguyên
//! tử), mỗi luồng ghi tập bit riêng rồi HỢP lại. Tập tam giác nguy là hợp các cặp thoả → không phụ thuộc thứ tự hay
//! số luồng (trùng bit với bản tuần tự).

use crate::kieu::Vec3;
use crate::mat_tam::MatTam;
use crate::o_than::{NutCay, OThan};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Hai tam giác sát nhau (≤ m) mà lúc dựng cách nhau > HE_SO_XA·m → phần thân khác (chồng lớp cùng hướng).
pub const HE_SO_XA: f32 = 3.0;
/// Cận dưới tích vô hướng hai pháp tuyến nhỏ hơn ngưỡng này (≈ 96°) → có thể ngược nhau.
pub const NGUONG_NGUOC: f32 = -0.1;
/// Số cặp nút (việc) mỗi luồng khi chia — nhiều việc nhỏ để cân tải (vùng ngón tay nặng hơn hẳn).
pub const CAP_MOI_LUONG: usize = 64;

/// Cận dưới của n1·n2 với n1 ∈ hộp a, n2 ∈ hộp b.
#[inline]
fn cham_nho_nhat(a: &NutCay, b: &NutCay) -> f32 {
    let (x, y) = (a.n_lo * b.n_lo, a.n_lo * b.n_hi);
    let (z, w) = (a.n_hi * b.n_lo, a.n_hi * b.n_hi);
    x.min(y).min(z).min(w).element_sum()
}

/// Khoảng cách² giữa hai hộp.
#[inline]
fn kc2_hai_hop(a: &NutCay, b: &NutCay) -> f32 {
    (a.lo - b.hi).max(b.lo - a.hi).max(Vec3::ZERO).length_squared()
}

/// Thân của một lần đánh dấu (chỉ đọc).
struct Xet<'a> {
    m: f32,
    dinh: &'a [Vec3],
    tam: &'a [[u32; 3]],
    mat: &'a [MatTam],
}

impl OThan {
    /// Đánh dấu tam giác và nút nguy ở khung này (sau `khop`). `m` = khoảng xét (mét).
    pub fn danh_dau_nguy(&mut self, m: f32, dinh: &[Vec3], tam: &[[u32; 3]], mat: &[MatTam]) {
        self.tem = self.tem.wrapping_add(1);
        if self.tem == 0 || self.tam_nguy.len() != self.la.len() || self.nut_nguy.len() != self.nut.len() {
            (self.tam_nguy.clear(), self.tam_nguy.resize(self.la.len(), 0));
            (self.nut_nguy.clear(), self.nut_nguy.resize(self.nut.len(), 0));
            self.o_nguy.iter_mut().for_each(|v| v.fill(0));
            self.tem = 1;
        }
        self.co_nguy = false;
        if !self.co_cay {
            return;
        }
        let x = Xet { m, dinh, tam, mat };
        let bit = self.tap_nguy(&x);
        for (k, &w) in bit.iter().enumerate() {
            let mut w = w;
            while w != 0 {
                self.tam_nguy[k * 64 + w.trailing_zeros() as usize] = self.tem;
                w &= w - 1;
            }
        }
        // Nút nguy = có lá con nguy (cha luôn đứng trước con → duyệt ngược).
        for i in (0..self.nut.len()).rev() {
            let n = self.nut[i];
            let nguy = if n.so > 0 {
                self.la[n.con as usize..(n.con + n.so) as usize].iter().any(|&t| self.tam_nguy[t as usize] == self.tem)
            } else {
                self.nut_nguy[n.con as usize] == self.tem || self.nut_nguy[n.con as usize + 1] == self.tem
            };
            if nguy {
                self.nut_nguy[i] = self.tem;
            }
        }
        self.co_nguy = self.nut_nguy.first() == Some(&self.tem);
        if self.co_nguy {
            self.ve_o_nguy(m);
        }
    }

    /// Tập bit (theo chỉ số tam giác) các tam giác nguy: mở cặp theo chiều rộng rồi chia luồng.
    fn tap_nguy(&self, x: &Xet) -> Vec<u64> {
        let so_tu = self.la.len().div_ceil(64);
        let mut bit = vec![0u64; so_tu];
        let luong = std::thread::available_parallelism().map_or(1, |v| v.get());
        let muc = CAP_MOI_LUONG * luong;
        let mut hang = vec![(0u32, 0u32)];
        while !hang.is_empty() && (hang.len() < muc || luong == 1) {
            let mut sau = Vec::with_capacity(hang.len() * 3);
            hang.iter().for_each(|&c| self.mot_cap(c, x, &mut sau, &mut bit));
            hang = sau;
            if luong == 1 {
                // Một luồng: duyệt sâu hết luôn (không cần chia việc).
                while let Some(c) = hang.pop() {
                    self.mot_cap(c, x, &mut hang, &mut bit);
                }
            }
        }
        if hang.is_empty() {
            return bit;
        }
        let ke = AtomicUsize::new(0);
        let rieng: Vec<Vec<u64>> = std::thread::scope(|s| {
            let tay: Vec<_> = (0..luong.min(hang.len()))
                .map(|_| s.spawn(|| {
                    let (mut b, mut ngan) = (vec![0u64; so_tu], Vec::new());
                    loop {
                        let i = ke.fetch_add(1, Ordering::Relaxed);
                        let Some(&c) = hang.get(i) else { break b };
                        ngan.push(c);
                        while let Some(c) = ngan.pop() {
                            self.mot_cap(c, x, &mut ngan, &mut b);
                        }
                    }
                }))
                .collect();
            tay.into_iter().map(|h| h.join().expect("luồng đánh dấu nguy")).collect()
        });
        for r in rieng {
            bit.iter_mut().zip(r).for_each(|(a, b)| *a |= b);
        }
        bit
    }

    /// Xét một cặp nút: cắt tỉa, cặp lá → đánh dấu vào `bit`, còn lại → đẩy cặp con vào `ra`.
    fn mot_cap(&self, (a, b): (u32, u32), x: &Xet, ra: &mut Vec<(u32, u32)>, bit: &mut [u64]) {
        let (na, nb) = (self.nut[a as usize], self.nut[b as usize]);
        if a != b && kc2_hai_hop(&na, &nb) > x.m * x.m {
            return;
        }
        let ((a0, a1), (b0, b1)) = (self.nghi_hop[a as usize], self.nghi_hop[b as usize]);
        let gan_nghi = a == b || (a0 - b1).max(b0 - a1).max(Vec3::ZERO).length_squared() <= (HE_SO_XA * x.m).powi(2);
        if gan_nghi && cham_nho_nhat(&na, &nb) >= NGUONG_NGUOC {
            return;
        }
        match (na.so > 0, nb.so > 0) {
            (true, true) => self.cap_la(&na, &nb, x, bit),
            _ if a == b => ra.extend([(na.con, na.con), (na.con + 1, na.con + 1), (na.con, na.con + 1)]),
            (false, true) => ra.extend([(na.con, b), (na.con + 1, b)]),
            (true, false) => ra.extend([(a, nb.con), (a, nb.con + 1)]),
            (false, false) => {
                if (na.hi - na.lo).max_element() >= (nb.hi - nb.lo).max_element() {
                    ra.extend([(na.con, b), (na.con + 1, b)]);
                } else {
                    ra.extend([(a, nb.con), (a, nb.con + 1)]);
                }
            }
        }
    }

    /// Cặp lá: đánh dấu (vào `bit`) từng cặp tam giác (khác nhau) có hộp cách ≤ m và (n1·n2 < `NGUONG_NGUOC` hoặc
    /// lúc dựng cách nhau > `HE_SO_XA`·m).
    fn cap_la(&self, a: &NutCay, b: &NutCay, x: &Xet, bit: &mut [u64]) {
        let (m, m2) = (x.m, x.m * x.m);
        let hop = |t: u32| {
            let [p, q, r] = x.tam[t as usize].map(|i| x.dinh[i as usize]);
            (p.min(q).min(r), p.max(q).max(r))
        };
        let mut dat = |t: u32| bit[t as usize / 64] |= 1u64 << (t % 64);
        for &t in &self.la[a.con as usize..(a.con + a.so) as usize] {
            let (n1, (lo1, hi1)) = (x.mat[t as usize].n, hop(t));
            for &u in &self.la[b.con as usize..(b.con + b.so) as usize] {
                let ((ct, rt), (cu, ru)) = (self.nghi_tam[t as usize], self.nghi_tam[u as usize]);
                let xa = (ct - cu).length() - rt - ru > HE_SO_XA * m;
                if u == t || (n1.dot(x.mat[u as usize].n) >= NGUONG_NGUOC && !xa) {
                    continue;
                }
                let (lo2, hi2) = hop(u);
                if (lo1 - hi2).max(lo2 - hi1).max(Vec3::ZERO).length_squared() <= m2 {
                    (dat(t), dat(u));
                }
            }
        }
    }
}
