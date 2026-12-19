//! Khoảng cách có dấu tới HỢP các khối của một lưới thật (TOC-1.5): hàn đỉnh, tách thành phần liên thông,
//! mỗi thành phần một `KcLuoi`, kc = min qua các thành phần.
//!
//! Vì sao: `KcLuoi` (TOC-1.4) chỉ đúng với MỘT lưới kín. Thân thật có khối kín lồng bên trong (nhãn cầu,
//! tròng mắt nằm trong hốc mắt của da) → với `KcLuoi` trên cả lưới, điểm trong đầu mà gần mặt sau nhãn cầu
//! nhất bị tính là "ngoài" (dấu theo pháp tuyến nhãn cầu), sai tới hàng chục mm. Thân = hợp các khối, nên
//! kc của hợp = min các kc thành phần: đúng tuyệt đối ở ngoài thân, ở trong là cận (độ sâu ≥ |min|), vẫn
//! 1-Lipschitz — đủ cho chặn lồi của `chon_hinh`.

use crate::han_dinh::han_dinh;
use crate::kc_luoi::KcLuoi;
use crate::kieu::{TruongKc, Vec3, KC_XA};
use crate::va_lo::va_lo;

/// Hợp các thành phần liên thông (sau hàn đỉnh) của một lưới, mỗi thành phần một `KcLuoi`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KcHop {
    phan: Vec<KcLuoi>,
    /// Hộp bao (min, max) của từng thành phần, cùng thứ tự với `phan`.
    hop: Vec<(Vec3, Vec3)>,
}

/// Gốc của `x` trong rừng hợp-tìm (nén đường đi một nửa).
fn goc(cha: &mut [u32], mut x: u32) -> u32 {
    while cha[x as usize] != x {
        let c = cha[cha[x as usize] as usize];
        cha[x as usize] = c;
        x = c;
    }
    x
}

impl KcHop {
    /// Dựng từ lưới thật: bỏ tam giác có chỉ số ngoài phạm vi, hàn đỉnh cách nhau ≤ `dung_sai_han`, vá lỗ
    /// (`va_lo`: lỗ hở làm dấu của từng thành phần sai — điểm trước khe mắt bị coi là "trong"), tách thành
    /// phần theo cạnh chung đỉnh. Thứ tự thành phần = thứ tự tam giác đầu tiên của nó (xác định).
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]], dung_sai_han: f32) -> KcHop {
        let hop_le: Vec<[u32; 3]> = tam.iter().copied().filter(|t| t.iter().all(|&i| (i as usize) < dinh.len())).collect();
        let (mut d, mut t, _) = han_dinh(dinh, &hop_le, dung_sai_han);
        va_lo(&mut d, &mut t);
        let mut cha: Vec<u32> = (0..d.len() as u32).collect();
        for tg in &t {
            for k in 0..3 {
                let (a, b) = (goc(&mut cha, tg[k]), goc(&mut cha, tg[(k + 1) % 3]));
                if a != b {
                    cha[a.max(b) as usize] = a.min(b);
                }
            }
        }
        // Nhóm tam giác theo gốc (sắp xếp ổn định theo (gốc nhỏ nhất xuất hiện), không HashMap).
        let mut nhan: Vec<(u32, u32)> = t.iter().enumerate().map(|(i, tg)| (goc(&mut cha, tg[0]), i as u32)).collect();
        let mut dau_tien = vec![u32::MAX; d.len()];
        for &(g, i) in &nhan {
            dau_tien[g as usize] = dau_tien[g as usize].min(i);
        }
        nhan.sort_by_key(|&(g, i)| (dau_tien[g as usize], i));
        let (mut phan, mut hop) = (Vec::new(), Vec::new());
        let mut i = 0;
        while i < nhan.len() {
            let j = i + nhan[i..].iter().take_while(|e| e.0 == nhan[i].0).count();
            let tg: Vec<[u32; 3]> = nhan[i..j].iter().map(|&(_, k)| t[k as usize]).collect();
            phan.push(KcLuoi::moi(&d, &tg));
            let dd = || tg.iter().flatten().map(|&i| d[i as usize]);
            hop.push((dd().fold(Vec3::INFINITY, Vec3::min), dd().fold(Vec3::NEG_INFINITY, Vec3::max)));
            i = j;
        }
        KcHop { phan, hop }
    }

    /// Số thành phần liên thông.
    pub fn so_thanh_phan(&self) -> usize {
        self.phan.len()
    }

    /// Điểm gần `p` nhất trên MỌI mặt (kể cả mặt khối lồng trong). Rỗng → `p`.
    pub fn diem_gan(&self, p: Vec3) -> Vec3 {
        let mut tot = (f32::INFINITY, p);
        for k in &self.phan {
            let q = k.diem_gan(p).0;
            let d = (q - p).length_squared();
            if d < tot.0 {
                tot = (d, q);
            }
        }
        tot.1
    }
}

/// kc có dấu của hợp = min qua thành phần (hoà → thành phần đứng trước). Rỗng → `(KC_XA, +Y)`.
impl TruongKc for KcHop {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let mut tot = (KC_XA, Vec3::Y);
        for (k, (lo, hi)) in self.phan.iter().zip(&self.hop) {
            // Bỏ qua an toàn: kc của thành phần ≥ khoảng cách tới hộp bao của nó (có dấu đúng ở ngoài hộp, vì vá lỗ
            // làm khối kín); lề 1e-5 chặn sai số f32. NaN: `xa > 0.0` sai → không bỏ qua, giữ hành vi cũ.
            let xa = (*lo - p).max(p - *hi).max(Vec3::ZERO).length();
            if xa > 0.0 && xa * (1.0 - 1e-5) - 1e-6 > tot.0 {
                continue;
            }
            let x = k.kc(p);
            if x.0 < tot.0 || x.0.is_nan() {
                tot = x;
            }
        }
        tot
    }
}

#[cfg(test)]
#[path = "kc_hop_thu.rs"]
mod kc_hop_thu;
