//! BÁM POISSON THEO CẠNH cho mảnh ôm (VAI-3.6, vòng cuối 2026-12-14; cờ `ThamSoBamMat::poisson`, mặc định TẮT — xem
//! `_thu/vai/vong_cuoi/C_tom_tat.log`). Mỗi cạnh áo e = (a, b) (trên đại diện đỉnh trùng) có đích T_e từ gradient biến
//! dạng 3×3 (nghỉ → tư thế) của ĐÚNG tam giác thân mà thước "giãn vượt thân" dùng (`ThanNghi::gan_nhat(trung điểm
//! nghỉ, 0,2 m)`), cột thứ ba = pháp tuyến ĐƠN VỊ (kiểu Sumner–Popović 2004). Cạnh gần thân (≤ `KC_DU`): T_e = F·X đủ
//! véc-tơ; cạnh xa: chỉ độ dài |F·X|, hướng theo `bám` (trường xoay của tam giác xa không khả tích). Giải
//!     min Σ_e w_e|x_a − x_b − T_e|² + κ Σ_i (pha_i + ε)·|x_i − bám_i|²,  w_e = (l̄/l0)²  (sai số TƯƠNG ĐỐI đều)
//! theo y = x − bám bằng `giai_lap::giai_tq`, khởi động ấm từ y khung trước, rồi `irls` lượt cân lại cạnh lệch
//! tương đối lớn. Cạnh không có tam giác thân: đích = cạnh của `bám`. Thứ tự cố định, f64 trong CG → lặp lại từng bit.

use crate::giai_lap::{giai_tq, LapLuoi, NhoLap, ThamSoLap};
use crate::gian_vuot::ThanNghi;
use crate::kieu::Vec3;
use xuong_kieu::kieu::Mat3;
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Neo tối thiểu (tỉ lệ κ) cho đỉnh pha 0 — chỉ để khử hạng thiếu (1e-3 đã cản giãn đều cả mảnh, đo trên trụ giả).
const NEO_MIN: f32 = 1e-6;
/// Bán kính tìm tam giác thân — bằng `ThamSoVuot::default().ban_kinh` của thước.
const BAN_KINH: f32 = 0.2;
/// IRLS: số lượt cân lại, mức sai số tương đối chuẩn, trần hệ số.
const IRLS: u32 = 2;
const R_IRLS: f32 = 0.1;
const W_IRLS: f32 = 100.0;
/// Cạnh gần thân (m): đích đủ véc-tơ — bằng `ThamSoBamMat::kc_mo` mặc định (vùng có bám).
const KC_DU: f32 = 0.045;

/// Một cạnh: hai đỉnh đại diện, tam giác thân (u32::MAX = không), hệ số c với X_a − X_b = c₀e₁ + c₁e₂ + c₂n̂ (nghỉ).
#[derive(Clone, Copy, Debug, PartialEq)]
struct CanhP {
    a: u32,
    b: u32,
    tam: u32,
    c: Vec3,
    /// Trung điểm cạnh nghỉ cách tam giác thân ≤ `KC_DU`: đích đủ véc-tơ F·X; xa hơn: chỉ độ dài.
    gan: bool,
    /// Trọng số cạnh (l̄/l0)² — sai số TƯƠNG ĐỐI như nhau trên mọi cạnh (cạnh ngắn không gánh hết phần lệch).
    w: f32,
    /// |e₁⁰c.x + e₂⁰c.y| lúc nghỉ: phần cạnh nằm TRONG mặt tam giác thân (0 = cạnh vuông góc mặt, không dùng cho `co_phap`).
    lp0: f32,
}

/// Dữ liệu Poisson của một mảnh (dựng một lần ở dáng nghỉ).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BamPoisson {
    lap: LapLuoi,
    canh: Vec<CanhP>,
    /// Ô CSR của `lap` → chỉ số cạnh.
    o_canh: Vec<u32>,
    pub ts: ThamSoLap,
    /// Số lượt cân lại (IRLS) sau lượt giải đầu.
    pub irls: u32,
    /// Vòng 2 (cờ, mặc định TẮT): (a) phần pháp tuyến của đích cạnh co theo tỉ số da r_e = |phần trong mặt|/lp0 khi r_e < 1
    /// (đích nằm đúng biên của thước); (b) neo đỉnh yếu đi ở vùng da co: w_i = (pha_i + ε)·clamp(min_e r_e, 0,3, 1)⁴.
    pub co_phap: bool,
    pub neo_chong: bool,
}

/// Hệ số của `d` trong cơ sở (e₁, e₂, n̂) của tam giác `t`; None khi suy biến.
fn he_so(t: [Vec3; 3], d: Vec3) -> Option<Vec3> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let n = e1.cross(e2);
    let ln = n.length();
    if !(ln > 1e-14) || !ln.is_finite() {
        return None;
    }
    let m = Mat3::from_cols(e1, e2, n / ln);
    let det = m.determinant();
    if !(det.abs() > 1e-14) {
        return None;
    }
    let c = m.inverse() * d;
    c.is_finite().then_some(c)
}

impl BamPoisson {
    /// `ao`, `ao_tam` = mảnh ở dáng nghỉ đã vừa; `tn` = thân nghỉ của thước; `lap` = Laplace áo (cùng đại diện đỉnh trùng).
    pub fn moi(ao: &[Vec3], tn: &ThanNghi, lap: &LapLuoi, ts: ThamSoLap) -> BamPoisson {
        let mut canh = lap
            .canh()
            .map(|(a, b)| {
                let (pa, pb) = (ao[a as usize], ao[b as usize]);
                let g = (pa + pb) * 0.5;
                let tc = tn.gan_nhat(g, BAN_KINH).and_then(|ti| {
                    let t = tn.tam[ti as usize].map(|i| tn.dinh[i as usize]);
                    let gan = diem_gan_tam_giac(g, t[0], t[1], t[2]).0.distance(g) <= KC_DU;
                    he_so(t, pa - pb).map(|c| {
                        let lp0 = ((t[1] - t[0]) * c.x + (t[2] - t[0]) * c.y).length();
                        (ti, c, gan, if lp0 > 1e-3 * pa.distance(pb) { lp0 } else { 0.0 })
                    })
                });
                let (tam, c, gan, lp0) = tc.unwrap_or((u32::MAX, Vec3::ZERO, false, 0.0));
                CanhP { a, b, tam, c, gan, w: pa.distance(pb), lp0 }
            })
            .collect::<Vec<_>>();
        let tb = canh.iter().map(|e| e.w as f64).sum::<f64>() / canh.len().max(1) as f64;
        canh.iter_mut().for_each(|e| e.w = ((tb as f32 / e.w).clamp(0.1, 10.0)).powi(2));
        // `canh` theo thứ tự `lap.canh()` = (a, b) tăng dần → tìm nhị phân ô CSR.
        let o_canh: Vec<u32> = lap.o().map(|(i, j)| canh.binary_search_by_key(&(i.min(j), i.max(j)), |e| (e.a, e.b)).map_or(0, |k| k as u32)).collect();
        let mut lap = lap.clone();
        lap.dat_trong_so_o(o_canh.iter().map(|&k| canh[k as usize].w));
        BamPoisson { lap, canh, o_canh, ts, irls: IRLS, co_phap: false, neo_chong: false }
    }

    /// Một khung: `bam` = vị trí bám/LBS mượt (đầu ra `BamMat::dung`), `pha` = hệ số bám, thân tư thế `than_dinh`/
    /// `than_tam`; `nho.y` = y = x − bám (vào: khung trước, ra: khung này); kết quả x vào `ra`. Trả tổng vòng CG.
    /// `ts_irls` > 0 lượt: cân lại cạnh lệch TƯƠNG ĐỐI lớn (w·min(1 + (r/R_IRLS)², W_IRLS)) rồi giải lại — kéo đuôi
    /// phân bố (p99) xuống thay vì chỉ trung bình bình phương.
    pub fn khung(&self, than_dinh: &[Vec3], than_tam: &[[u32; 3]], bam: &[Vec3], pha: &[f32], ra: &mut [Vec3], nho: &mut NhoPoisson) -> u32 {
        let n = bam.len();
        if n != self.lap.n || self.canh.is_empty() {
            ra.copy_from_slice(bam);
            return 0;
        }
        nho.dich.clear();
        if self.neo_chong {
            (nho.nu.clear(), nho.nu.resize(n, 1.0));
        }
        for e in &self.canh {
            let hien = bam[e.a as usize] - bam[e.b as usize];
            if e.tam == u32::MAX {
                nho.dich.push(hien);
                continue;
            }
            let t = than_tam[e.tam as usize].map(|i| than_dinh[i as usize]);
            let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
            let n_hat = e1.cross(e2).normalize_or_zero();
            let d = if self.co_phap || self.neo_chong {
                // Tỉ số da r_e = |phần trong mặt lúc này| / lp0 (đúng cái thước đo); `co_phap`: phần pháp tuyến co theo r_e ≤ 1.
                let trong = e1 * e.c.x + e2 * e.c.y;
                let r = if e.lp0 > 0.0 { trong.length() / e.lp0 } else { 1.0 };
                let r = if r.is_finite() { r.min(1.0) } else { 1.0 };
                if self.neo_chong {
                    let (a, b) = (e.a as usize, e.b as usize);
                    (nho.nu[a], nho.nu[b]) = (nho.nu[a].min(r), nho.nu[b].min(r));
                }
                if self.co_phap { trong + n_hat * (e.c.z * r) } else { trong + n_hat * e.c.z }
            } else {
                e1 * e.c.x + e2 * e.c.y + n_hat * e.c.z
            };
            // Cạnh xa thân: CHỈ ĐỘ DÀI |F·X| (cái thước đo), hướng giữ theo `bám` — trường xoay của tam giác thân xa
            // (tay / thân lẫn nhau) không khả tích, đo 2026-12-14 làm vượt tệ hơn khi lấy đủ véc-tơ.
            let d = if e.gan { d } else { hien.normalize_or_zero() * d.length() };
            nho.dich.push(if d.is_finite() { d } else { hien });
        }
        (nho.w.clear(), nho.w.extend(pha.iter().map(|&p| p.clamp(0.0, 1.0) + NEO_MIN)));
        if self.neo_chong {
            nho.w.iter_mut().zip(&nho.nu).for_each(|(w, &nu)| *w *= nu.clamp(0.3, 1.0).powi(4));
        }
        if nho.y.len() != n {
            (nho.y.clear(), nho.y.resize(n, Vec3::ZERO));
        }
        (nho.we.clear(), nho.we.extend(self.canh.iter().map(|e| e.w)));
        let mut vong = 0;
        for lan in 0..=self.irls {
            if lan > 0 {
                // Cân lại theo sai số tương đối của nghiệm vừa giải.
                for (k, e) in self.canh.iter().enumerate() {
                    let (a, b) = (e.a as usize, e.b as usize);
                    let l = nho.dich[k].length().max(1e-6);
                    let r = ((bam[a] + nho.y[a]) - (bam[b] + nho.y[b]) - nho.dich[k]).length() / l;
                    nho.we[k] = e.w * (1.0 + (r / R_IRLS).powi(2)).min(W_IRLS);
                }
                (nho.lap2.clone_from(&self.lap), nho.lap2.dat_trong_so_o(self.o_canh.iter().map(|&k| nho.we[k as usize])));
            }
            let lap = if lan > 0 { &nho.lap2 } else { &self.lap };
            (nho.vp.clear(), nho.vp.resize(n, Vec3::ZERO));
            for (k, e) in self.canh.iter().enumerate() {
                let (a, b) = (e.a as usize, e.b as usize);
                let lech = (nho.dich[k] - (bam[a] - bam[b])) * nho.we[k];
                if lech.is_finite() {
                    (nho.vp[a] += lech, nho.vp[b] -= lech);
                }
            }
            vong += giai_tq(lap, &nho.w, &nho.vp, &self.ts, &mut nho.y, &mut nho.lap);
        }
        for i in 0..n {
            let p = bam[i] + nho.y[i];
            ra[i] = if p.is_finite() { p } else { bam[i] };
        }
        vong
    }
}

/// Bộ nhớ một mảnh qua các khung (giữ y làm khởi động ấm).
#[derive(Clone, Debug, Default)]
pub struct NhoPoisson {
    y: Vec<Vec3>,
    vp: Vec<Vec3>,
    w: Vec<f32>,
    we: Vec<f32>,
    dich: Vec<Vec3>,
    /// min_e r_e mỗi đỉnh (chỉ khi `neo_chong`).
    nu: Vec<f32>,
    lap2: LapLuoi,
    lap: NhoLap,
}
