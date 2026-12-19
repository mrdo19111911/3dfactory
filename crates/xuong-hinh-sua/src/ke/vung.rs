//! Vùng da KẼ (dựng một lần ở `chuan_bi`, theo cấu trúc cây xương + trọng số da, không tên).
//! - Chuỗi ngón = `xuong_phu::ngon_cai::ro::ma_chuoi` (cây con của đốt 1 mỗi chuỗi của một "bàn"). Chuỗi LỆCH = đốt 1
//!   lệch ≥ `goc_lech` với đốt 1 cùng bàn có đầu gần nhất (= chuỗi KỀ của nó).
//! - Mỗi chuỗi lệch c (bàn b, chuỗi kề k): đỉnh có trọng số trên c (w_c) VÀ ngoài c (1 − w_c) — da kẽ — nhận hệ số
//!   f = dốc(r0 / dài đốt 1 của k) · min(1, w_c / tau) · min(1, (1 − w_c) / tau), r0 = khoảng cách lúc nghỉ tới đầu đốt 1
//!   của k (× tuỳ chọn `giu_hai`: 0 quanh đầu khớp thứ hai của c). Mọi thừa số liên tục theo vị trí/trọng số ⇒ độ dời
//!   liên tục (không gãy ở mép vùng — bản đầu lọc đỉnh bằng ngưỡng trọng số cứng làm cạnh max 4,0 → 10,5).

use crate::kieu::NhanVat;
use xuong_phu::ngon_cai::ro::{goc_ke, ma_chuoi};

use super::CauHinhKe;

/// Vùng kẽ đã dựng. Rỗng ⇒ không sửa gì.
#[derive(Clone, Debug, Default)]
pub struct Vung {
    /// Mỗi chuỗi lệch: [đốt 1 chuỗi lệch, bàn, đốt 1 chuỗi kề].
    pub chuoi: Vec<[u32; 3]>,
    /// Đỉnh trượt: (đỉnh, chỉ số trong `chuoi`, r0 tới đầu đốt 1 chuỗi kề lúc nghỉ, hệ số f ∈ (0, 1]).
    pub truot: Vec<(u32, u32, f32, f32)>,
}

/// smoothstep 1 → 0 khi x đi từ a tới b.
fn doc_giam(x: f64, [a, b]: [f64; 2]) -> f64 {
    let s = ((x - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
    1.0 - s * s * (3.0 - 2.0 * s)
}

impl Vung {
    /// Dựng vùng cho `nv` theo `ch`.
    pub fn dung(nv: &NhanVat, ch: &CauHinhKe) -> Vung {
        let Some(da) = nv.da.as_ref() else { return Vung::default() };
        let kh = &nv.khung;
        let (chu, goc) = ma_chuoi(kh);
        let mut vg = Vung::default();
        for (i, &(b, d)) in goc.iter().enumerate() {
            if goc_ke(kh, &goc, i) < ch.goc_lech {
                continue;
            }
            let p = kh.dau(d);
            let Some(k) = goc.iter().filter(|g| g.0 == b && g.1 != d).map(|g| g.1)
                .min_by(|x, y| kh.dau(*x).distance(p).total_cmp(&kh.dau(*y).distance(p))) else { continue };
            let ci = vg.chuoi.len() as u32;
            vg.chuoi.push([d as u32, b as u32, k as u32]);
            let (tam, l) = (kh.dau(k), kh.xuong[k].dai.max(1e-6) as f64);
            // khớp thứ hai của chuỗi lệch (con chính của đốt 1 trong chuỗi): da quanh nó không bị kéo
            let hai = kh.con(d).find(|&j| chu[j] == Some(i) && kh.xuong[j].lop == xuong_kieu::kieu::LopXuong::Chinh).map(|j| kh.dau(j));
            for v in 0..nv.dinh.len().min(da.so_dinh()) {
                let (xs, ws) = da.hang(v);
                let wc: f32 = xs.iter().zip(ws).filter(|(x, _)| chu[**x as usize] == Some(i)).map(|(_, w)| *w).sum();
                let tong: f32 = ws.iter().sum();
                let wo = tong - wc;
                if wc <= 0.0 || wo <= 0.0 {
                    continue;
                }
                let r0 = nv.dinh[v].distance(tam);
                let giu = hai.map_or(1.0, |h| 1.0 - doc_giam(nv.dinh[v].distance(h) as f64 / l, ch.giu_hai));
                let f = doc_giam(r0 as f64 / l, ch.truot) * giu * (wc / ch.tau).min(1.0) as f64 * (wo / ch.tau).min(1.0) as f64;
                if f > 1e-6 {
                    vg.truot.push((v as u32, ci, r0, f as f32));
                }
            }
        }
        vg
    }
}
