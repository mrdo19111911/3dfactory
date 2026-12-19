//! Lập kế hoạch ngồi theo tiến độ hông p, chung cho đoạn xuống và đoạn lên (đảo thời gian):
//! - góc chúi λ(p) = L·bb(p/p_b), L ≤ `LAM_TU_NHIEN`; tay đưa trước α(p) = A·bb(p/p_b); bb = dốc gia tốc hằng nên gia
//!   tốc xoay thân 4L/(p_b·n)² ≤ `gia_toc_tran` (p_b ≥ `P_B_MIN`);
//! - tỉ lệ lùi hông lui(p) mỗi khung (đường hông CONG; lui(1) = chỗ ngồi so với bàn chân, tức dời chân/ghế) nằm trong
//!   cửa sổ [lùi nhỏ nhất để cổ chân ≤ biên − 1°, lùi lớn nhất để trọng tâm de Leva ≥ gót + lề], làm trơn rồi chiếu lại.
//! Thứ tự ưu tiên (điều phối 2026-12-12): dời chân/ghế + đường hông cong trước; chưa đủ mới tăng λ tới trần tự nhiên;
//! vẫn thiếu mới đưa tay, biên độ nhỏ nhất đủ dùng (chia đôi); tay đã hết cỡ mà vẫn thiếu mới bớt phần cổ + đầu ngửa
//! bù (đầu cúi theo thân, bớt ít nhất đủ dùng). Còn thiếu thì giữ bản tốt nhất (cổ chân ưu tiên) và đo
//! phần dư (`thieu_mm`), không che.

use super::dung::{co_chan, tay_vuot, z_trong_tam, Dung};
use crate::kieu::{BoKhung, LoiDong};

/// Trần ngả thân tự nhiên (rad, UpperChest so với phương đứng): người ngồi xuống bình thường ngả 40–60°; điều phối
/// DONG-8.1 (2026-12-12) không chấp nhận ~120°. Chỉ khai báo ở đây.
pub const LAM_TU_NHIEN: f64 = 60.0 * std::f64::consts::PI / 180.0;
/// Tay đưa trước (so với thân) tối đa = λ + `TAY_THEM` (cánh tay ngang trước theo phương thế giới — xa nhất về trước),
/// và ≤ `TAY_TRAN` (biên gập vai 170° của bảng − 10° dự phòng).
pub const TAY_THEM: f64 = 90.0 * std::f64::consts::PI / 180.0;
pub const TAY_TRAN: f64 = 160.0 * std::f64::consts::PI / 180.0;
/// Lề trọng tâm trước gót = tỉ lệ này × dài đế (thước chấm dùng cùng mô hình de Leva nên chỉ cần lề số nhỏ).
pub const BIEN_TT_TI_LE: f64 = 0.005;
/// Thân ngả xong sớm nhất ở p_b này (không vội hơn mức cần).
pub const P_B_MIN: f64 = 0.5;
/// Gia tốc xoay thân tối đa (°/s²) — 90 % ngưỡng chấm 900 °/s² (1°/khung ở 30 fps).
pub const GIA_TOC_THAN: f64 = 0.9 * 900.0;
const LUI: (f64, f64) = (0.2, 1.5);
/// BẬC TỰ DO "đầu cúi theo thân" (giữ theo điều phối DONG-8.1, 2026-12-12): bình thường cổ + đầu ngửa bù ½λ để mắt
/// nhìn về trước; khi dời chân/ghế, đường hông cong, ngả thân tới trần và tay đưa trước vẫn chưa đủ đưa trọng tâm vào
/// đế, bớt phần bù đó đi h·λ (đầu cúi theo thân, đầu + cổ ~6,7 % khối dời ra trước). Bớt tối đa = tỉ lệ này × λ (½:
/// đầu cúi theo thân hoàn toàn); h chọn nhỏ nhất đủ dùng. Đầu xoay (½ + h)·λ cùng dốc với thân → không thêm giật.
const H_MAX: f64 = 0.5;

/// Gia tốc xoay tối đa (rad/khung²) ở `fps`.
pub fn gia_toc_tran(fps: f64) -> f64 {
    (GIA_TOC_THAN / (fps * fps)).to_radians()
}

/// Dốc bang-bang 0 → 1 trên [0, 1]: 2u² rồi 1 − 2(1 − u)²; |bb''| = 4.
pub fn bb(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    if u < 0.5 { 2.0 * u * u } else { 1.0 - 2.0 * (1.0 - u) * (1.0 - u) }
}

/// Bướu đi–về 0 → 1 → 0 trên [0, 1], vận tốc 0 ở hai đầu, |b''| = 16.
pub fn buou(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let v = if u > 0.5 { 1.0 - u } else { u };
    if v < 0.25 { 8.0 * v * v } else { 1.0 - 8.0 * (v - 0.5) * (v - 0.5) }
}

#[derive(Clone, Debug)]
pub struct KeHoach {
    pub l: f64,
    pub a: f64,
    /// Bớt bù cổ + đầu = h·λ(p) (rad): đầu xoay = (½ + h)·λ, cùng dốc với thân nên gia tốc xoay không vượt thân.
    pub h: f64,
    pub p_b: f64,
    /// lui tại p = j / (len − 1).
    pub lui: Vec<f64>,
    /// Trọng tâm sau gót / trước mũi lớn nhất (mm) trên các mẫu p < 1, và số mẫu vượt.
    pub thieu_mm: f64,
    pub so_thieu: usize,
}

impl KeHoach {
    pub fn lam(&self, p: f64) -> f64 {
        self.l * bb(p / self.p_b)
    }
    pub fn tay(&self, p: f64) -> f64 {
        self.a * bb(p / self.p_b)
    }
    pub fn bot(&self, p: f64) -> f64 {
        self.h * self.lam(p)
    }
    pub fn lui_tai(&self, p: f64) -> f64 {
        let m = (self.lui.len() - 1) as f64;
        let x = p.clamp(0.0, 1.0) * m;
        let (i, t) = ((x.floor() as usize).min(self.lui.len() - 2), x - x.floor().min(m - 1.0));
        self.lui[i] + (self.lui[i + 1] - self.lui[i]) * t
    }
}

/// Chia đôi lùi ∈ `LUI` cho điều kiện đơn điệu `tot` (đúng ở phía lùi LỚN nếu `tang`); trả biên phía đúng.
fn chia(mut tot: impl FnMut(f64) -> Result<bool, LoiDong>, tang: bool) -> Result<f64, LoiDong> {
    let (dau, cuoi) = if tang { LUI } else { (LUI.1, LUI.0) };
    if tot(dau)? {
        return Ok(dau);
    }
    if !tot(cuoi)? {
        return Ok(if tang { f64::INFINITY } else { f64::NEG_INFINITY });
    }
    let (mut sai, mut dung) = (dau, cuoi);
    for _ in 0..12 {
        let m = 0.5 * (sai + dung);
        if tot(m)? { dung = m } else { sai = m }
    }
    Ok(dung)
}

/// Cận dưới lùi (cổ chân) và cận trên lùi (trọng tâm) ở tư thế (p, λ, tay).
fn can_duoi(k: &BoKhung, d: &Dung, p: f64, lam: f64) -> Result<f64, LoiDong> {
    chia(|x| Ok(co_chan(k, d, p, lam, x)? <= d.bien_co_chan), true)
}
fn can_tren(k: &BoKhung, d: &Dung, p: f64, lam: f64, tay: f64, bot: f64) -> Result<f64, LoiDong> {
    let dich = d.de.0 + BIEN_TT_TI_LE * (d.de.1 - d.de.0);
    chia(|x| Ok(z_trong_tam(k, d, p, lam, x, tay, bot)? >= dich), false)
}

/// Kế hoạch cho đoạn xuống `n_xuong` khung và lên `n_len` khung ở `fps`.
/// `tay_tran` (rad): trần tay đưa trước do người dùng chọn (≥ `TAY_TRAN` = không trần thêm).
pub fn ke_hoach(k: &BoKhung, d: &Dung, n_xuong: usize, n_len: usize, fps: f64, tay_tran: f64) -> Result<KeHoach, LoiDong> {
    let (ga, n) = (gia_toc_tran(fps), n_xuong.min(n_len).max(1) as f64);
    let lt = LAM_TU_NHIEN.min(d.lam_max).min(ga * n * n / 4.0);
    let pb = |l: f64| ((4.0 * l / ga).sqrt() / n).clamp(P_B_MIN, 1.0);
    let tho: Vec<f64> = [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.975, 1.0].to_vec();
    let duoi = |l: f64| tho.iter().map(|&p| can_duoi(k, d, p, l * bb(p / pb(l)))).collect::<Result<Vec<_>, _>>();
    let tren = |l: f64, a: f64, h: f64| {
        tho.iter().map(|&p| { let u = bb(p / pb(l)); can_tren(k, d, p, l * u, a * u, h * l * u) }).collect::<Result<Vec<_>, _>>()
    };
    let du = |lo: &[f64], hi: &[f64]| lo.iter().zip(hi).all(|(a, b)| b >= a);
    let lo_t = duoi(lt)?;
    let (mut l, mut a, mut h) = (lt, 0.0, 0.0);
    if du(&lo_t, &tren(lt, 0.0, 0.0)?) {
        let (mut sai, mut dung) = (0.0, lt);
        for _ in 0..6 {
            let g = 0.5 * (sai + dung);
            if du(&duoi(g)?, &tren(g, 0.0, 0.0)?) { dung = g } else { sai = g }
        }
        l = dung;
    } else {
        let mut a_max = (lt + TAY_THEM).min(TAY_TRAN).min(tay_tran.max(0.0));
        if tay_vuot(k, d, a_max)? > tay_vuot(k, d, 0.0)? {
            // Khớp tay (so với dáng nghỉ của khung) chạm biên trước: tay đưa tới đâu còn trong biên thì tới đó.
            let (mut dung, mut sai) = (0.0, a_max);
            for _ in 0..10 {
                let g = 0.5 * (sai + dung);
                if tay_vuot(k, d, g)? <= tay_vuot(k, d, 0.0)? { dung = g } else { sai = g }
            }
            a_max = dung;
        }
        a = a_max;
        if du(&lo_t, &tren(lt, a_max, 0.0)?) {
            let (mut sai, mut dung) = (0.0, a_max);
            for _ in 0..6 {
                let g = 0.5 * (sai + dung);
                if du(&lo_t, &tren(lt, g, 0.0)?) { dung = g } else { sai = g }
            }
            a = dung;
        } else {
            h = H_MAX;
            if du(&lo_t, &tren(lt, a_max, H_MAX)?) {
                let (mut sai, mut dung) = (0.0, H_MAX);
                for _ in 0..6 {
                    let g = 0.5 * (sai + dung);
                    if du(&lo_t, &tren(lt, a_max, g)?) { dung = g } else { sai = g }
                }
                h = dung;
            }
        }
    }
    let mut kh = KeHoach { l, a, h, p_b: pb(l), lui: Vec::new(), thieu_mm: 0.0, so_thieu: 0 };
    kh.lui = lui_tron(k, d, &kh, n_xuong.max(n_len).max(2))?;
    do_thieu(k, d, &mut kh)?;
    Ok(kh)
}

/// lui(p) trên lưới m + 1 mẫu: cửa sổ từng mẫu, bắt đầu từ chỗ ngồi giữa cửa sổ cuối, làm trơn [1 2 1]/4 rồi chiếu lại
/// vào cửa sổ (30 lượt). Cửa sổ rỗng → cận dưới (cổ chân trong biên được ưu tiên).
fn lui_tron(k: &BoKhung, d: &Dung, kh: &KeHoach, m: usize) -> Result<Vec<f64>, LoiDong> {
    let mut cs = Vec::with_capacity(m + 1);
    for j in 0..=m {
        let p = j as f64 / m as f64;
        let lo = can_duoi(k, d, p, kh.lam(p))?.min(LUI.1);
        cs.push((lo, can_tren(k, d, p, kh.lam(p), kh.tay(p), kh.bot(p))?.max(LUI.0)));
    }
    let chieu = |x: f64, (lo, hi): (f64, f64)| if hi >= lo { x.clamp(lo, hi) } else { lo };
    let (lo1, hi1) = cs[m];
    let mut t: Vec<f64> = cs.iter().map(|&c| chieu(if hi1 >= lo1 { 0.5 * (lo1 + hi1) } else { lo1 }, c)).collect();
    for _ in 0..30 {
        let s: Vec<f64> = (0..=m).map(|j| 0.25 * (t[j.saturating_sub(1)] + 2.0 * t[j] + t[(j + 1).min(m)])).collect();
        t = s.iter().zip(&cs).map(|(&x, &c)| chieu(x, c)).collect();
    }
    Ok(t)
}

/// Đo phần trọng tâm ra ngoài đế trên các mẫu p < 1 của kế hoạch.
fn do_thieu(k: &BoKhung, d: &Dung, kh: &mut KeHoach) -> Result<(), LoiDong> {
    let m = kh.lui.len() - 1;
    for j in 0..m {
        let p = j as f64 / m as f64;
        let z = z_trong_tam(k, d, p, kh.lam(p), kh.lui[j], kh.tay(p), kh.bot(p))?;
        let v = ((d.de.0 - z).max(z - d.de.1) * 1000.0).max(0.0);
        if v > 0.0 {
            kh.so_thieu += 1;
            kh.thieu_mm = kh.thieu_mm.max(v);
        }
    }
    Ok(())
}
