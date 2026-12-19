//! Độ nén cạnh của lưới biến dạng so với lưới nghỉ → độ đậm nếp tự động mỗi đỉnh (MAT-9.2).
//! `BoNenCanh::moi` dựng MỘT LẦN các cạnh duy nhất dạng CSR theo đỉnh nhỏ a (hàng a = các (b > a, 1/L0²), đọc
//! tuần tự) + 1/bậc đỉnh; `moi_chon` chỉ giữ cạnh chạm tập đỉnh cần (vd đỉnh trong 8 vùng nếp) → mỗi khung chỉ
//! tốn theo số đỉnh cần, không theo cả lưới. `tinh` là một vòng phẳng theo hàng, không cấp phát: vị trí a nạp
//! một lần, tổng của a giữ trong thanh ghi (không chuỗi phụ thuộc ghi-đọc bộ nhớ trên cùng một ô), 1 sqrt/cạnh,
//! không rẽ nhánh dữ liệu, không chia. Hàng xử lý theo a tăng và mọi cạnh có b > a nên giá trị của một đỉnh
//! đã đủ khi tới hàng của nó → chuẩn hoá (× 1/bậc) ngay tại chỗ, không cần lượt riêng.
//! (Đã đo: tách 3 lượt để vector hoá sqrt chậm hơn ở opt-level "s" của workspace.)

use crate::kieu::Vec3;

/// Mức nén đạt độ đậm 1 (cạnh ngắn đi 20 %).
pub const NEN_DAY: f32 = 0.2;
/// Vùng chết của tỉ số độ dài (sai số làm tròn f32 của L²·(1/L0²)): lưới nghỉ cho đúng 0, không 1e-8.
const CHET: f32 = 1e-6;
const HE_SO: f32 = 1.0 / (NEN_DAY - CHET);

/// Lưới biến dạng khác số đỉnh lưới nghỉ, hoặc mảng ra sai độ dài.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaiSoDinh {
    pub can: usize,
    pub co: usize,
}

/// Dữ liệu dựng sẵn từ lưới nghỉ.
#[derive(Clone, Debug, Default)]
pub struct BoNenCanh {
    /// Đỉnh có ít nhất một cạnh giữ lại, tăng dần (mỗi đỉnh một hàng, có thể rỗng).
    hang: Vec<u32>,
    /// Đầu hàng trong `canh` (hang.len() + 1 phần tử).
    dau: Vec<u32>,
    /// (b, 1/L0²) của các cạnh (a, b), a < b; bỏ cạnh suy biến (L0 = 0).
    canh: Vec<(u32, f32)>,
    /// 1 / số cạnh kề với đỉnh CẦN (0 nếu đỉnh không cần hoặc không có cạnh).
    nghich_bac: Vec<f32>,
}

/// Độ nén một cạnh từ r = L²/L0²: (1 − √r − CHET) / (NEN_DAY − CHET) kẹp [0, 1]; NaN → 0.
#[inline(always)]
fn nen_mot(r: f32) -> f32 {
    ((1.0 - CHET - r.sqrt()) * HE_SO).max(0.0).min(1.0)
}

impl BoNenCanh {
    /// Dựng cho mọi đỉnh. Tam giác trỏ ngoài số đỉnh bị bỏ qua.
    pub fn moi(nghi: &[Vec3], tam: &[[u32; 3]]) -> Self {
        Self::moi_chon(nghi, tam, &vec![true; nghi.len()])
    }

    /// Dựng chỉ cho đỉnh có `chon[i]` (thiếu → không chọn): giữ cạnh chạm ít nhất một đỉnh chọn, nên đỉnh chọn
    /// có đủ cạnh kề và cho cùng giá trị như `moi`; đỉnh không chọn ra 0.
    pub fn moi_chon(nghi: &[Vec3], tam: &[[u32; 3]], chon: &[bool]) -> Self {
        let n = nghi.len();
        let co = |i: u32| chon.get(i as usize).copied().unwrap_or(false);
        let mut cap: Vec<u64> = Vec::with_capacity(tam.len() * 3);
        for t in tam.iter().filter(|t| t.iter().all(|&i| (i as usize) < n)) {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if a != b && (co(a) || co(b)) {
                    cap.push(((a.min(b) as u64) << 32) | a.max(b) as u64);
                }
            }
        }
        cap.sort_unstable();
        cap.dedup();
        let (mut so_hang, mut canh, mut bac) = (vec![0u32; n], Vec::with_capacity(cap.len()), vec![0u32; n]);
        for e in cap {
            let (a, b) = ((e >> 32) as usize, e as u32 as usize);
            let l2 = nghi[a].distance_squared(nghi[b]);
            if l2 > 0.0 && l2.is_finite() {
                canh.push((b as u32, 1.0 / l2));
                so_hang[a] += 1;
                bac[a] += 1;
                bac[b] += 1;
            }
        }
        let (mut hang, mut dau) = (Vec::new(), vec![0u32]);
        for i in (0..n).filter(|&i| bac[i] > 0) {
            hang.push(i as u32);
            dau.push(dau[dau.len() - 1] + so_hang[i]);
        }
        let nghich_bac = (0..n).map(|i| if bac[i] > 0 && co(i as u32) { 1.0 / bac[i] as f32 } else { 0.0 }).collect();
        BoNenCanh { hang, dau, canh, nghich_bac }
    }

    /// Số đỉnh của lưới nghỉ.
    pub fn so_dinh(&self) -> usize {
        self.nghich_bac.len()
    }

    /// Số cạnh dùng (đã bỏ trùng, suy biến, cạnh không chạm đỉnh chọn).
    pub fn so_canh(&self) -> usize {
        self.canh.len()
    }

    /// Mỗi đỉnh: trung bình trên các cạnh kề của (1 − L/L0) / NEN_DAY kẹp [0, 1] (NaN → 0; vùng chết 1e-6).
    /// Nén đều 20 % → 1; giãn → 0. Ghi vào `ra` (không cấp phát).
    pub fn tinh(&self, bien: &[Vec3], ra: &mut [f32]) -> Result<(), SaiSoDinh> {
        let n = self.so_dinh();
        if bien.len() != n || ra.len() != n {
            let co = if bien.len() != n { bien.len() } else { ra.len() };
            return Err(SaiSoDinh { can: n, co });
        }
        ra.fill(0.0);
        for (&a, h) in self.hang.iter().zip(self.dau.windows(2)) {
            let a = a as usize;
            let pa = bien[a];
            let mut s = 0.0f32;
            for &(b, k) in &self.canh[h[0] as usize..h[1] as usize] {
                let c = nen_mot(pa.distance_squared(bien[b as usize]) * k);
                s += c;
                ra[b as usize] += c;
            }
            ra[a] = ((ra[a] + s) * self.nghich_bac[a]).min(1.0);
        }
        Ok(())
    }
}

/// Tiện ích một lần (cấp phát): dựng `BoNenCanh` rồi `tinh`. Khác số đỉnh → toàn 0 theo số đỉnh lưới nghỉ.
pub fn do_nen_canh(nghi: &[Vec3], bien: &[Vec3], tam: &[[u32; 3]]) -> Vec<f32> {
    let bo = BoNenCanh::moi(nghi, tam);
    let mut ra = vec![0.0; nghi.len()];
    if bo.tinh(bien, &mut ra).is_err() {
        ra.fill(0.0);
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{co_gian_x, mang};

    #[test]
    fn nen_20_phan_tram_ra_1() {
        let (d, t) = mang(5, 0.01);
        // Nén đều 20 % cả hai trục → mọi cạnh ngắn 20 %.
        let nen: Vec<Vec3> = d.iter().map(|p| *p * 0.8).collect();
        assert!(do_nen_canh(&d, &nen, &t).iter().all(|&x| (x - 1.0).abs() < 1e-4));
        // Nén mạnh hơn 20 % vẫn 1; giãn → đúng 0.
        assert!(do_nen_canh(&d, &d.iter().map(|p| *p * 0.5).collect::<Vec<_>>(), &t).iter().all(|&x| x == 1.0));
        assert!(do_nen_canh(&d, &co_gian_x(&d, 1.2), &t).iter().all(|&x| x == 0.0));
    }

    #[test]
    fn canh_duy_nhat_va_bac() {
        let (d, t) = mang(4, 0.01);
        let bo = BoNenCanh::moi(&d, &t);
        // Lưới n×n chia tam giác: 2n(n−1) cạnh trục + (n−1)² cạnh chéo.
        assert_eq!(bo.so_canh(), 2 * 4 * 3 + 9);
        let mut ra = vec![9.0; 16];
        bo.tinh(&d, &mut ra).unwrap();
        assert!(ra.iter().all(|&x| x == 0.0), "lưới nghỉ → 0");
        assert_eq!(bo.tinh(&d[..15], &mut ra), Err(SaiSoDinh { can: 16, co: 15 }));
        assert_eq!(bo.tinh(&d, &mut ra[..3]), Err(SaiSoDinh { can: 16, co: 3 }));
    }

    #[test]
    fn nen_mot_nua_va_nan() {
        let (d, t) = mang(3, 0.01);
        let bo = BoNenCanh::moi(&d, &t);
        let mut ra = vec![0.0; 9];
        // Nén đều 10 % → 0,5.
        bo.tinh(&d.iter().map(|p| *p * 0.9).collect::<Vec<_>>(), &mut ra).unwrap();
        assert!(ra.iter().all(|&x| (x - 0.5).abs() < 1e-4), "{ra:?}");
        let mut nan = d.clone();
        nan[4] = Vec3::NAN;
        bo.tinh(&nan, &mut ra).unwrap();
        assert!(ra.iter().all(|x| (0.0..=1.0).contains(x)));
        // Nén chỉ trục x 20 %: cạnh x = 1, cạnh y = 0 → trung bình ∈ (0, 1).
        bo.tinh(&co_gian_x(&d, 0.8), &mut ra).unwrap();
        assert!(ra.iter().all(|&x| x > 0.0 && x < 1.0));
    }

    #[test]
    fn khop_cong_thuc_tham_chieu() {
        // So với công thức trực tiếp (2 sqrt/cạnh) trên lưới méo ngẫu nhiên.
        let (d, t) = mang(6, 0.01);
        let mut x = 12345u32;
        let mut rnd = || { x = x.wrapping_mul(1664525).wrapping_add(1013904223); (x >> 8) as f32 / (1u32 << 24) as f32 };
        let bien: Vec<Vec3> = d.iter().map(|p| *p * (0.7 + 0.6 * rnd()) + Vec3::splat(0.002 * rnd())).collect();
        let (mut tong, mut dem) = (vec![0.0f32; d.len()], vec![0u32; d.len()]);
        // Cạnh duy nhất lấy độc lập bằng BTreeSet.
        let canh: std::collections::BTreeSet<(usize, usize)> =
            t.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]) as usize, t[k].max(t[(k + 1) % 3]) as usize))).collect();
        for (a, b) in canh {
            let c = ((1.0 - CHET - bien[a].distance(bien[b]) / d[a].distance(d[b])) / (NEN_DAY - CHET)).clamp(0.0, 1.0);
            tong[a] += c;
            tong[b] += c;
            dem[a] += 1;
            dem[b] += 1;
        }
        let ra = do_nen_canh(&d, &bien, &t);
        for i in 0..d.len() {
            assert!((ra[i] - tong[i] / dem[i] as f32).abs() < 1e-5, "đỉnh {i}");
        }
        // Chế độ chọn đỉnh: đỉnh chọn trùng bit với bản đầy đủ, đỉnh khác = 0, ít cạnh hơn.
        let chon: Vec<bool> = (0..d.len()).map(|i| i % 5 == 0).collect();
        let bc = BoNenCanh::moi_chon(&d, &t, &chon);
        assert!(bc.so_canh() < BoNenCanh::moi(&d, &t).so_canh());
        let mut rc = vec![0.0; d.len()];
        bc.tinh(&bien, &mut rc).unwrap();
        for i in 0..d.len() {
            assert_eq!(rc[i].to_bits(), if chon[i] { ra[i] } else { 0.0 }.to_bits(), "đỉnh {i}");
        }
    }
}
