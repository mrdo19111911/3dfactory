//! Phép đo môi ĐỘC LẬP với hàm tạo hình (MAT-5.6): chỉ dùng hình học lưới sau biến dạng + nhãn trên/dưới của lưới
//! nghỉ (`HinhMoi::tren`, `u`, `s` để chọn vùng), không dùng trường dời, `t`, `m` hay cặp khép.
//!
//! Xuyên: mỗi đỉnh môi dưới, tìm điểm gần nhất trên mặt môi trên (tam giác có 3 đỉnh nhãn trên); nếu đỉnh nằm phía
//! SAU mặt đó (tích với pháp tuyến tam giác < 0), cách < `GH_XUYEN`, và hai mặt quay vào nhau (pháp tuyến đỉnh ·
//! pháp tuyến tam giác < `COS_DOI`) thì độ xuyên = khoảng cách; tương tự môi trên vào môi dưới.
//! Khe: chia bề ngang miệng thành cột theo u; mỗi cột lấy khoảng cách nhỏ nhất từ đỉnh môi trên (gần đường miệng)
//! tới mặt môi dưới; khe = lớn nhất qua các cột.

use crate::kieu::Vec3;
use crate::moi_kieu::HinhMoi;
use xuong_mat_hinh::be_mat::gan_nhat_tam;
use xuong_mat_hinh::khung_dinh::phap_tuyen;

/// Chỉ xét điểm cách mặt kia < mức này (m) khi đo xuyên.
pub const GH_XUYEN: f32 = 1.5e-3;
/// Hai mặt "quay vào nhau" khi tích pháp tuyến < mức này.
pub const COS_DOI: f32 = 0.5;
/// Hộp miệng: |s| < `HOP_DOC` (m), |u| < 1 + `HOP_NGANG` (m)/(nửa rộng).
const HOP_DOC: f32 = 0.015;
const HOP_NGANG: f32 = 0.002;

/// Vùng đo: tam giác và đỉnh của từng môi trong hộp miệng.
#[derive(Clone, Debug, Default)]
pub struct VungDo {
    pub tam_tren: Vec<[u32; 3]>,
    pub tam_duoi: Vec<[u32; 3]>,
    /// Đỉnh được đo (|u| < `u_max`).
    pub dinh_tren: Vec<u32>,
    pub dinh_duoi: Vec<u32>,
}

/// Chọn vùng đo trên lưới nghỉ: đỉnh trong hộp miệng có |u| < `u_max`; tam giác có 3 đỉnh cùng nhãn trong hộp.
pub fn vung_do(h: &HinhMoi, tam: &[[u32; 3]], u_max: f32) -> VungDo {
    let n = h.u.len();
    let hop = |i: usize| i < n && h.s[i].abs() < HOP_DOC && h.u[i].abs() < 1.0 + HOP_NGANG / (0.5 * h.rong);
    let mut vd = VungDo::default();
    for t in tam {
        if t.iter().all(|&i| hop(i as usize)) {
            match (t.iter().all(|&i| h.tren[i as usize]), t.iter().all(|&i| !h.tren[i as usize])) {
                (true, _) => vd.tam_tren.push(*t),
                (_, true) => vd.tam_duoi.push(*t),
                _ => {}
            }
        }
    }
    let mut co = vec![false; n];
    tam.iter().flatten().for_each(|&i| co[i as usize] = true);
    for i in (0..n).filter(|&i| co[i] && hop(i) && h.u[i].abs() < u_max) {
        if h.tren[i] { vd.dinh_tren.push(i as u32) } else { vd.dinh_duoi.push(i as u32) }
    }
    vd
}

/// (khoảng cách, điểm gần nhất, pháp tuyến tam giác) từ `p` tới tập tam giác (rỗng → None).
fn gan_nhat(dinh: &[Vec3], tam: &[[u32; 3]], p: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let mut tot: Option<(f32, Vec3, Vec3)> = None;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let (q, _) = gan_nhat_tam(p, a, b, c);
        let d = p.distance(q);
        if tot.is_none_or(|x| d < x.0) {
            tot = Some((d, q, (b - a).cross(c - a).normalize_or_zero()));
        }
    }
    tot
}

/// Độ xuyên (m, ≥ 0) từng đỉnh đo: thứ tự `dinh_duoi` rồi `dinh_tren`. `tam_da` = mọi tam giác da (pháp tuyến đỉnh).
pub fn xuyen_dinh(dinh: &[Vec3], tam_da: &[[u32; 3]], vd: &VungDo) -> Vec<f32> {
    let nv = phap_tuyen(dinh, tam_da);
    let mot = |i: u32, mat: &[[u32; 3]]| -> f32 {
        let p = dinh[i as usize];
        match gan_nhat(dinh, mat, p) {
            Some((d, q, n)) if d < GH_XUYEN && (p - q).dot(n) < 0.0 && nv[i as usize].dot(n) < COS_DOI => d,
            _ => 0.0,
        }
    };
    vd.dinh_duoi.iter().map(|&i| mot(i, &vd.tam_tren)).chain(vd.dinh_tren.iter().map(|&i| mot(i, &vd.tam_duoi))).collect()
}

/// Lớn nhất của (xuyên sau − xuyên trước) từng đỉnh: phần xuyên núm THÊM vào.
pub fn xuyen_them(truoc: &[f32], sau: &[f32]) -> f32 {
    truoc.iter().zip(sau).map(|(a, b)| b - a).fold(0.0, f32::max)
}

/// Khe môi (m): `so_cot` cột đều trong u ∈ [u_tu, u_den]; mỗi cột: khoảng cách nhỏ nhất từ đỉnh môi trên có
/// |s| < 5 mm (lưới nghỉ) tới mặt môi dưới; trả lớn nhất qua các cột có đỉnh. Không cột nào → 0.
pub fn khe_cot(dinh: &[Vec3], h: &HinhMoi, vd: &VungDo, u_tu: f32, u_den: f32, so_cot: usize) -> f32 {
    let mut cot = vec![f32::INFINITY; so_cot.max(1)];
    for &i in &vd.dinh_tren {
        let (u, s) = (h.u[i as usize], h.s[i as usize]);
        if u < u_tu || u >= u_den || s.abs() >= 0.005 {
            continue;
        }
        let k = (((u - u_tu) / (u_den - u_tu)) * so_cot as f32) as usize;
        if let Some((d, _, _)) = gan_nhat(dinh, &vd.tam_duoi, dinh[i as usize]) {
            cot[k.min(so_cot - 1)] = cot[k.min(so_cot - 1)].min(d);
        }
    }
    cot.into_iter().filter(|d| d.is_finite()).fold(0.0, f32::max)
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Hai tấm nằm ngang 10 × 4 mm (ô 1 mm) đối mặt nhau: tấm trên ở y = +0,1 mm quay mặt xuống, tấm dưới ở
    /// y = −0,1 mm quay mặt lên — như hai mặt trong của môi khi khép.
    fn hai_tam() -> (Vec<Vec3>, Vec<[u32; 3]>, HinhMoi) {
        let (mut dinh, mut tam) = (Vec::new(), Vec::new());
        for (y, tren) in [(1e-4f32, true), (-1e-4, false)] {
            let o = dinh.len() as u32;
            for k in 0..5 {
                for i in 0..11 {
                    dinh.push(Vec3::new((i as f32 - 5.0) * 1e-3, y, k as f32 * 1e-3));
                }
            }
            let id = |i: u32, k: u32| o + k * 11 + i;
            for k in 0..4 {
                for i in 0..10 {
                    let (a, b, c, d) = (id(i, k), id(i + 1, k), id(i + 1, k + 1), id(i, k + 1));
                    if tren { tam.extend([[a, b, c], [a, c, d]]) } else { tam.extend([[a, c, b], [a, d, c]]) }
                }
            }
        }
        let h = HinhMoi {
            rong: 0.01,
            u: dinh.iter().map(|p| p.x / 0.005).collect(),
            s: dinh.iter().map(|p| p.y).collect(),
            tren: dinh.iter().map(|p| p.y > 0.0).collect(),
            ..Default::default()
        };
        (dinh, tam, h)
    }

    #[test]
    fn xuyen_va_khe_tren_hai_tam() {
        let (dinh, tam, h) = hai_tam();
        let vd = vung_do(&h, &tam, 0.75);
        assert_eq!((vd.tam_tren.len(), vd.tam_duoi.len()), (80, 80));
        let goc = xuyen_dinh(&dinh, &tam, &vd);
        assert!(goc.iter().all(|&x| x == 0.0), "hai tấm cách 0,2 mm không xuyên");
        let k = khe_cot(&dinh, &h, &vd, -0.7, 0.7, 7);
        assert!((k - 2e-4).abs() < 1e-6, "{k}");
        // Đẩy tấm dưới lên 0,5 mm: xuyên 0,3 mm.
        let len: Vec<Vec3> = dinh.iter().map(|p| if p.y < 0.0 { *p + Vec3::Y * 5e-4 } else { *p }).collect();
        let x = xuyen_them(&goc, &xuyen_dinh(&len, &tam, &vd));
        assert!((x - 3e-4).abs() < 1e-6, "{x}");
        // Hạ tấm dưới 2 mm: khe 2,2 mm, không xuyên.
        let mo: Vec<Vec3> = dinh.iter().map(|p| if p.y < 0.0 { *p - Vec3::Y * 2e-3 } else { *p }).collect();
        assert!((khe_cot(&mo, &h, &vd, -0.7, 0.7, 7) - 2.2e-3).abs() < 1e-6);
        assert_eq!(xuyen_them(&goc, &xuyen_dinh(&mo, &tam, &vd)), 0.0);
    }
}
