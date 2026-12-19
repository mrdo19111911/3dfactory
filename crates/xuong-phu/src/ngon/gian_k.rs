//! Giới hạn bảng K của khớp ngón theo ĐỘ GIÃN CẠNH (luật chung, không tên xương): ở mỗi ô (φ, ψ) của bảng (gập
//! riêng khớp ấy, mọi xương khác nghỉ — như `can::can_bang`), da theo K là x(K) = x₀ + K·u (tuyến tính vì múi chỉ
//! dời). Mỗi cạnh e của vùng khớp được phép dài tới B_e = max(`tran` × dài nghỉ, dài lúc K = 0): phần đẩy bù thể
//! tích không được kéo cạnh quá `tran` lần, và không kéo thêm cạnh mà LBS đã giãn sẵn. K mới = K · s, s ∈ [0, 1] lớn
//! nhất thoả mọi cạnh (|e₀ + s·K·e_u|² ≤ B_e² là bậc hai lồi theo s, giải đóng). Chi phí như một lần đo bảng K.

use glam::DVec3;
use xuong_kieu::kieu::NhanVat;

use crate::ban_le_tinh::{HeSo, NghiSua};
use crate::can::{luoi_truc, q_tu_truc_goc64, thu_gon, vung, Mo};
use crate::kieu::{GhiPhu, LoiPhu};

/// Các cạnh (chỉ số cục bộ, a < b, không trùng) của tập tam giác.
fn canh_cua(tam: &[[u32; 3]]) -> Vec<[u32; 2]> {
    let mut ra: Vec<[u32; 2]> = tam.iter().flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]])
        .map(|[a, b]| if a < b { [a, b] } else { [b, a] }).collect();
    ra.sort_unstable();
    ra.dedup();
    ra
}

/// s ∈ [0, 1] lớn nhất để |e₀ + s·d| ≤ b (biết |e₀| ≤ b).
fn s_toi_da(e0: DVec3, d: DVec3, b: f64) -> f64 {
    let (a2, a1, a0) = (d.length_squared(), e0.dot(d), e0.length_squared() - b * b);
    if a2 <= 0.0 || a2 + 2.0 * a1 + a0 <= 0.0 {
        return 1.0;
    }
    let delta = (a1 * a1 - a2 * a0).max(0.0);
    ((-a1 + delta.sqrt()) / a2).clamp(0.0, 1.0)
}

/// Kẹp `bang_k` của mọi ghi trong `ghi` (đã đo trên `nv`) theo luật ở đầu file; làm tròn 5 số lẻ như `can_bang`.
pub fn gioi_han_k(nv: &NhanVat, ghi: &mut [GhiPhu], tran: f64) -> Result<(), LoiPhu> {
    let mo = Mo::moi(nv)?;
    let truc = luoi_truc();
    for g in ghi.iter_mut() {
        let ng = NghiSua::moi(g, mo.kh, mo.kh)?;
        let Some(bang) = g.bang_k.as_mut() else { continue };
        let mui: Vec<usize> = ng.mui.iter().map(|m| m.0).collect();
        let tam_i = vung(mo.kh, mo.da, mo.tam, ng.idu, &mui);
        let (chon, tam) = thu_gon(mo.tam, &tam_i, mo.dinh.len());
        let canh = canh_cua(&tam);
        let nghi: Vec<f64> = canh.iter().map(|&[a, b]| (mo.dinh[chon[a as usize]] - mo.dinh[chon[b as usize]]).length())
            .collect();
        for (k, &v) in bang.k.iter_mut().zip(&truc).filter(|(k, _)| **k != 0.0) {
            let q = q_tu_truc_goc64(v);
            let (x0, x1) = (mo.lbs_con(&chon, &ng, q, HeSo::EpK(0.0)), mo.lbs_con(&chon, &ng, q, HeSo::EpK(*k)));
            let s = canh.iter().zip(&nghi).map(|(&[a, b], &l)| {
                let (a, b) = (a as usize, b as usize);
                let e0 = x0[a] - x0[b];
                s_toi_da(e0, (x1[a] - x1[b]) - e0, (tran * l).max(e0.length()))
            }).fold(1.0f64, f64::min);
            *k = (*k * s * 1e5).round_ties_even() / 1e5;
        }
    }
    Ok(())
}
