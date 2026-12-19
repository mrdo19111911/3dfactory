//! THỔI DẦN cho vừa dáng mảnh ôm (VAI-2.3): thay vì nhảy một lần ra mặt đích, áo đi tới khoảng hở qua nhiều bước
//! nhỏ, xen kẽ giới hạn giãn cạnh — như quả bóng bơm đều nên không đứt về hai phía.
//!
//! Luật chung:
//! 1. Hướng thoát = pháp tuyến trường kc gần nhất (`TruongKc`) TẠI VỊ TRÍ HIỆN TẠI, hỏi lại mỗi bước. (Đã thử bám
//!    một tam giác chọn liên tục `vua_dang_chon` rồi đi bộ: ở đáy quần/cổ áo, đỉnh sâu thoát nhầm phía → cạnh ×70;
//!    trường gần nhất ở mặt mức sâu hướng đúng về đáy chậu/trục cổ.)
//! 2. Hai mặt mức tiến đều về `khoang`: mặt trong L_in đi từ kc sâu nhất lên (= thân "co" theo pháp tuyến rồi nở dần),
//!    mặt ngoài L_out đi từ kc xa nhất (≤ `kc_om_max`) xuống. Mỗi bước: đỉnh có kc < L_in đẩy ra L_in; đỉnh neo
//!    (kc ≤ `kc_om_max`) có kc > L_out kéo vào, mỗi bước ≤ `buoc`; rồi `vong_canh` bước Jacobi kéo cạnh dài hơn
//!    `ti_canh` × gốc (`vua_dang_canh::keo_canh`); rồi đẩy chốt lại kc ≥ L_in (va chạm thắng cuối: nơi thân đích to
//!    hơn áo thì cạnh vẫn giãn — đúng hình).
//! 3. Số bước = ⌈khoảng phải đi lớn nhất / `buoc`⌉ (trần `BUOC_TOI_DA`).
//! 4. Bộ nhớ Lipschitz: |kc(p) − kc(p0)| ≤ |p − p0| → đỉnh mà kc cũ ± quãng đã đi vẫn chắc chắn trong dải [L_in, L_out]
//!    (hoặc chắc chắn xa > `kc_om_max`) không hỏi lại trường (kết quả y hệt hỏi lại, chỉ nhanh hơn).
//! Đỉnh xa thân > `vua_dang_chon::BAN_KINH` lúc đầu chỉ đi theo cạnh. Thứ tự cố định → lặp lại bit.

use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_canh::{ds_canh, keo_canh};
use crate::vua_dang_chon::BAN_KINH;
use crate::vua_dang_tron::{canh_trung_binh, tham_so_tron, tron_vec, KeDinh};

/// Trần số bước thổi.
pub const BUOC_TOI_DA: u32 = 48;

/// Tham số thổi dần (mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoThoi {
    /// Độ dời tối đa mỗi bước của mặt mức.
    pub buoc: f32,
    /// Tỉ số dài cạnh / gốc tối đa mà ràng buộc cạnh nhắm tới.
    pub ti_canh: f32,
    pub vong_canh: u32,
    pub he_so: f32,
    /// Đỉnh xa thân hơn mức này không bị kéo vào.
    pub kc_om_max: f32,
    /// Bán kính làm trơn trường dời mỗi bước (0 = tắt).
    pub ban_kinh_tron: f32,
}

impl Default for ThamSoThoi {
    fn default() -> Self {
        ThamSoThoi { buoc: 0.005, ti_canh: 1.2, vong_canh: 6, he_so: 0.9, kc_om_max: 0.08, ban_kinh_tron: 0.03 }
    }
}

/// Số đo thổi dần.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoThoi {
    pub so_buoc: u32,
    /// Kc sâu nhất / xa nhất (neo) lúc đầu (mm).
    pub sau_mm: f32,
    pub xa_mm: f32,
    /// Số lần hỏi trường kc.
    pub so_hoi: u64,
}

/// Bộ nhớ lần hỏi trường gần nhất mỗi đỉnh: (vị trí, kc, hướng thoát).
struct Nho<'a> {
    kc: &'a dyn TruongKc,
    o: Vec<Option<(Vec3, f32, Vec3)>>,
    so_hoi: u64,
}

impl Nho<'_> {
    fn hoi(&mut self, i: usize, p: Vec3) -> Option<(f32, Vec3)> {
        self.so_hoi += 1;
        let (d, h) = self.kc.kc(p);
        let ok = p.is_finite() && d.is_finite() && h.is_finite();
        self.o[i] = ok.then_some((p, d, h));
        ok.then_some((d, h))
    }

    /// Kc chắc chắn trong [lo, hi] (hoặc ≥ lo và > `xa`) theo Lipschitz → None; không thì hỏi lại.
    fn can(&mut self, i: usize, p: Vec3, lo: f32, hi: f32, xa: f32) -> Option<Option<(f32, Vec3)>> {
        if let Some((p0, d0, _)) = self.o[i] {
            let m = (p - p0).length();
            if d0 - m >= lo && (d0 + m <= hi || d0 - m > xa) {
                return None;
            }
        }
        Some(self.hoi(i, p))
    }
}

/// Thổi dần một mảnh ôm (luật ở đầu tệp). `goc` = vị trí gốc (dài cạnh nghỉ).
pub fn thoi_dan(dinh: &mut [Vec3], goc: &[Vec3], ke: &KeDinh, kc: &dyn TruongKc, khoang: f32, ts: &ThamSoThoi) -> SoDoThoi {
    let n = dinh.len();
    let mut nho = Nho { kc, o: vec![None; n], so_hoi: 0 };
    let (mut dmin, mut dmax) = (khoang, khoang);
    let mut co = vec![false; n];
    for i in 0..n {
        if let Some((d, _)) = nho.hoi(i, dinh[i]) {
            co[i] = d.abs() <= BAN_KINH;
            if co[i] {
                dmin = dmin.min(d);
                if d <= ts.kc_om_max {
                    dmax = dmax.max(d);
                }
            }
        }
    }
    let xa = (khoang - dmin).max(dmax - khoang);
    let so_buoc = ((xa / ts.buoc).ceil() as u32).clamp(1, BUOC_TOI_DA);
    let canh = ds_canh(goc, ke);
    let bac = if n == 0 { 0.0 } else { ke.ke.len() as f32 / n as f32 };
    let tron = if ts.ban_kinh_tron > 0.0 { tham_so_tron(canh_trung_binh(goc, ke), ts.ban_kinh_tron, bac, 64) } else { (1.0, 0) };
    let (mut sua, mut dem) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    let (mut u0, mut w) = (vec![Vec3::ZERO; n], vec![0.0f32; n]);
    let mut thieu: Vec<Option<(f32, Vec3)>> = vec![None; n];
    for k in 1..=so_buoc {
        let f = k as f32 / so_buoc as f32;
        let (l_in, l_out) = (dmin + (khoang - dmin) * f, dmax + (khoang - dmax) * f);
        // Lượng dời mong muốn (neo: kc ≤ kc_om_max). Đỉnh chắc chắn trong dải: neo đứng yên; chắc chắn xa: tự do.
        u0.fill(Vec3::ZERO);
        w.fill(0.0);
        thieu.fill(None);
        for i in 0..n {
            if !co[i] || !dinh[i].is_finite() {
                continue;
            }
            let Some(x) = nho.can(i, dinh[i], l_in, l_out, ts.kc_om_max) else {
                let (p0, d0, _) = nho.o[i].unwrap();
                w[i] = (d0 + (dinh[i] - p0).length() <= ts.kc_om_max) as u32 as f32;
                continue;
            };
            let Some((d, h)) = x else { continue };
            if d < l_in {
                (u0[i], w[i]) = ((l_in - d) * h, 1.0);
                thieu[i] = Some((l_in - d, h));
            } else if d <= ts.kc_om_max {
                w[i] = 1.0;
                if d > l_out {
                    u0[i] = -(d - l_out).min(ts.buoc) * h;
                }
            }
        }
        let u = if tron.1 > 0 { tron_vec(&u0, &w, ke, tron.0, tron.1) } else { u0.clone() };
        for i in 0..n {
            let mut v = u[i];
            // Đỉnh vi phạm dời ít nhất phần của chính nó dọc hướng thoát (làm trơn không làm nó đứng lại).
            if let Some((t, h)) = thieu[i] {
                let t = t - v.dot(h);
                if t > 0.0 {
                    v += t * h;
                }
            }
            if dinh[i].is_finite() && v.is_finite() {
                dinh[i] += v;
            }
        }
        keo_canh(dinh, &canh, ts.ti_canh, ts.vong_canh, ts.he_so, (&mut sua, &mut dem));
        for i in 0..n {
            if !co[i] || !dinh[i].is_finite() {
                continue;
            }
            if let Some(Some((d, h))) = nho.can(i, dinh[i], l_in, f32::INFINITY, f32::INFINITY) {
                if d < l_in {
                    dinh[i] += (l_in - d) * h;
                }
            }
        }
    }
    SoDoThoi { so_buoc, sau_mm: dmin * 1e3, xa_mm: dmax * 1e3, so_hoi: nho.so_hoi }
}
