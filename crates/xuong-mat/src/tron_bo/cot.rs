//! Gộp da các vùng thành cột theo xương (tách khỏi `tron_bo.rs`).

use crate::kieu::{LoiMat, RaVung};
use xuong_kieu::kieu::Vec3;

/// Một mục da của cột xương: đỉnh, trọng số k, k·(p − đầu xương) ở lưới nghỉ.
#[derive(Clone, Copy, Debug)]
pub(super) struct MucDa {
    pub(super) dinh: u32,
    pub(super) k: f32,
    pub(super) kq: Vec3,
}

/// Gộp da các vùng thành cột theo xương (sắp đếm: đếm, cộng dồn, rải).
pub(super) fn dung_cot(ra: &[RaVung], dau_vung: &[usize], dau: &[Vec3], nen: &[Vec3]) -> Result<(Vec<usize>, Vec<MucDa>), LoiMat> {
    let mut dem = vec![0usize; dau.len() + 1];
    for (k, r) in ra.iter().enumerate() {
        let so = r.xuong.len();
        for i in 0..r.da.so_dinh().min(nen.len()) {
            let (xs, ws) = r.da.hang(i);
            for (&b, &w) in xs.iter().zip(ws) {
                if b as usize >= so {
                    return Err(LoiMat::KichThuoc { vat: format!("da vùng {k}: chỉ số xương"), can: so, co: b as usize + 1 });
                }
                if w != 0.0 {
                    dem[dau_vung[k] + b as usize + 1] += 1;
                }
            }
        }
    }
    for g in 0..dau.len() {
        dem[g + 1] += dem[g];
    }
    let mut ghi = dem.clone();
    let mut muc = vec![MucDa { dinh: 0, k: 0.0, kq: Vec3::ZERO }; dem[dau.len()]];
    for (k, r) in ra.iter().enumerate() {
        for i in 0..r.da.so_dinh().min(nen.len()) {
            let (xs, ws) = r.da.hang(i);
            for (&b, &w) in xs.iter().zip(ws).filter(|(_, &w)| w != 0.0) {
                let g = dau_vung[k] + b as usize;
                muc[ghi[g]] = MucDa { dinh: i as u32, k: w, kq: (nen[i] - dau[g]) * w };
                ghi[g] += 1;
            }
        }
    }
    Ok((dem, muc))
}
