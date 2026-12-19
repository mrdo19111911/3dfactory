//! Gizmo xoay (XEM-6.2) — vẽ: sinh `Doan` (3 vòng đỏ/lục/lam, vòng sáng, cung đã kéo) để đưa vào `Canh::doan`
//! qua đường vẽ đoạn có sẵn. Chỉ GHI NỐI vào bộ đệm của người gọi → không cấp phát khi bộ đệm đã đủ chỗ.

use std::f32::consts::TAU;

use super::{ban_kinh_the_gioi, Gizmo, Truc, SO_DOAN_VONG};
use crate::kieu::{Doan, MayQuay};

/// Màu gốc 3 vòng X/Y/Z (RGB tuyến tính).
pub const MAU_VONG: [[f32; 3]; 3] = [[0.85, 0.12, 0.12], [0.25, 0.75, 0.1], [0.12, 0.3, 0.95]];
/// Màu cung đã kéo + 2 bán kính đầu/cuối.
pub const MAU_CUNG: [f32; 3] = [1.0, 0.85, 0.2];
/// Nửa vòng phía sau vẽ tối đi còn ngần này.
const TOI_SAU: f32 = 0.35;
/// Vòng đang sáng: pha thêm ngần này phần màu trắng.
const PHA_SANG: f32 = 0.55;
/// Cung đã kéo vẽ ở bán kính nhỏ hơn vòng một chút.
const TI_LE_CUNG: f32 = 0.85;

/// Số đoạn tối đa một lần `ve_vao` ghi (3 vòng + cung + 2 bán kính) — để người gọi dành sẵn chỗ.
pub const SO_DOAN_TOI_DA: usize = 3 * SO_DOAN_VONG + SO_DOAN_VONG + 2;

fn nhan(m: [f32; 3], k: f32) -> [f32; 3] {
    m.map(|c| c * k)
}

fn pha_trang(m: [f32; 3], k: f32) -> [f32; 3] {
    m.map(|c| c + (1.0 - c) * k)
}

impl Gizmo {
    /// Ghi nối các đoạn của gizmo vào `ra` (không xoá đoạn cũ của người gọi). Tâm sau máy / vùng rỗng → không ghi gì.
    /// `cao_px` = chiều cao vùng 3D (px) để giữ bán kính `ban_kinh_px` cố định trên màn hình.
    pub fn ve_vao(&self, may: &MayQuay, cao_px: u32, ra: &mut Vec<Doan>) {
        let Some(r) = ban_kinh_the_gioi(may, self.tam, self.ban_kinh_px, cao_px) else { return };
        ra.reserve(SO_DOAN_TOI_DA);
        let ve_mat = (may.mat() - self.tam).normalize_or_zero();
        let buoc = TAU / SO_DOAN_VONG as f32;
        for truc in Truc::CA {
            let goc = MAU_VONG[truc as usize];
            let mau = if self.sang == Some(truc) { pha_trang(goc, PHA_SANG) } else { goc };
            let mut p0 = self.diem_vong(truc, 0.0, r);
            for k in 1..=SO_DOAN_VONG {
                let p1 = self.diem_vong(truc, k as f32 * buoc, r);
                let m = if self.phia_truoc((p0 + p1) * 0.5, ve_mat, r) { mau } else { nhan(mau, TOI_SAU) };
                ra.push((p0, p1, m));
                p0 = p1;
            }
        }
        if let Some(k) = self.keo {
            self.ve_cung(k.truc, k.goc_dau, k.goc, r, ra);
        }
    }

    /// Cung đã kéo (tối đa một vòng, phần cuối) + bán kính tới điểm đầu và điểm hiện tại.
    fn ve_cung(&self, truc: Truc, goc_dau: f32, goc: f32, r: f32, ra: &mut Vec<Doan>) {
        let rc = r * TI_LE_CUNG;
        let cuoi = goc_dau + goc;
        let dai = goc.abs().min(TAU);
        let n = ((dai / TAU * SO_DOAN_VONG as f32).ceil() as usize).clamp(1, SO_DOAN_VONG);
        let dau = cuoi - dai * goc.signum();
        let mut p0 = self.diem_vong(truc, dau, rc);
        for i in 1..=n {
            let p1 = self.diem_vong(truc, dau + (cuoi - dau) * i as f32 / n as f32, rc);
            ra.push((p0, p1, MAU_CUNG));
            p0 = p1;
        }
        ra.push((self.tam, self.diem_vong(truc, goc_dau, r), MAU_CUNG));
        ra.push((self.tam, self.diem_vong(truc, cuoi, r), MAU_CUNG));
    }
}
