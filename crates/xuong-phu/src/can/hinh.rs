//! Phần hình học dùng chung khi đo bảng K: lưới trục gập, quaternion trục-góc, tổng det, vùng tam giác đổi thể
//! tích, thu gọn đỉnh (bản Rust của `_nhanh`, `_vung` trong `bo_xuong/_phu_can.py`).

use glam::{DQuat, DVec3};
use xuong_kieu::kieu::{BoKhung, Da};

use crate::ban_le_tinh::{PHI_BANG_DO, SO_PSI};

/// Lưới trục gập (hệ `duoi`): φ ∈ PHI_BANG × ψ = j·2π/SO_PSI, vectơ trục-góc φ·(cos ψ, 0, sin ψ), theo hàng φ.
pub fn luoi_truc() -> Vec<DVec3> {
    let mut ra = Vec::with_capacity(PHI_BANG_DO.len() * SO_PSI);
    for d in PHI_BANG_DO {
        let phi = (d as f64).to_radians();
        for j in 0..SO_PSI {
            let s = j as f64 * 2.0 * std::f64::consts::PI / SO_PSI as f64;
            ra.push(DVec3::new(s.cos(), 0.0, s.sin()) * phi);
        }
    }
    ra
}

/// Vectơ trục-góc → quaternion (như `dong_hoc.q_tu_truc_goc`, f64).
pub fn q_tu_truc_goc64(v: DVec3) -> DQuat {
    let goc = v.length();
    let h = if goc > 1e-12 { (goc / 2.0).sin() / goc } else { 0.5 };
    DQuat::from_xyzw(v.x * h, v.y * h, v.z * h, (goc / 2.0).cos())
}

/// Tổng a·(b×c) trên các tam giác, đỉnh lấy qua `p`.
pub(super) fn det_tong(tam: &[[u32; 3]], p: impl Fn(usize) -> DVec3) -> f64 {
    tam.iter().map(|t| p(t[0] as usize).dot(p(t[1] as usize).cross(p(t[2] as usize)))).sum()
}

/// Mặt nạ xương `i` và mọi con cháu (`_nhanh`).
pub(super) fn nhanh(kh: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; kh.so_xuong()];
    m[i] = true;
    for j in i + 1..kh.so_xuong() {
        m[j] = kh.xuong[j].cha.is_some_and(|c| m[c]);
    }
    m
}

/// Tam giác có thể đổi thể tích khi gập khớp ở đầu `i_duoi` (không phải toàn đỉnh đứng yên / toàn đỉnh theo cứng).
pub(crate) fn vung(kh: &BoKhung, da: &Da, tam: &[[u32; 3]], i_duoi: usize, mui: &[usize]) -> Vec<usize> {
    let nh = nhanh(kh, i_duoi);
    let (mut yen, mut cung) = (vec![false; da.so_dinh()], vec![false; da.so_dinh()]);
    for v in 0..da.so_dinh() {
        let (x, w) = da.hang(v);
        let (mut wn, mut wm) = (0.0f64, 0.0f64);
        for (&b, &t) in x.iter().zip(w) {
            if nh[b as usize] {
                wn += t as f64;
            }
            if mui.contains(&(b as usize)) {
                wm += t as f64;
            }
        }
        yen[v] = wn + wm < 1e-9;
        cung[v] = wn > 1.0 - 1e-6 && wm < 1e-9;
    }
    let tat_ca = |m: &[bool], t: &[u32; 3]| t.iter().all(|&i| m[i as usize]);
    (0..tam.len()).filter(|&f| !(tat_ca(&yen, &tam[f]) || tat_ca(&cung, &tam[f]))).collect()
}

/// Đỉnh dùng (tăng dần, như `np.unique`) và tam giác đánh lại số theo đó.
pub(crate) fn thu_gon(tam: &[[u32; 3]], chon_tam: &[usize], so_dinh: usize) -> (Vec<usize>, Vec<[u32; 3]>) {
    let mut so = vec![u32::MAX; so_dinh];
    chon_tam.iter().flat_map(|&f| tam[f]).for_each(|i| so[i as usize] = 0);
    let mut chon = Vec::new();
    for (i, s) in so.iter_mut().enumerate() {
        if *s == 0 {
            *s = chon.len() as u32;
            chon.push(i);
        }
    }
    (chon, chon_tam.iter().map(|&f| tam[f].map(|i| so[i as usize])).collect())
}
