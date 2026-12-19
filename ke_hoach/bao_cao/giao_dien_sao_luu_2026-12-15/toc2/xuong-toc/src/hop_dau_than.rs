//! Hộp đầu của thân: dời nguyên văn từ `tests/chung_than/mod.rs::hop_dau`.

use crate::kieu::Vec3;
use xuong_kieu::kieu::{NhanVat, TenVrm};

/// Hộp bao các đỉnh có trọng số Head ≥ 0,5.
pub fn hop_dau(nv: &NhanVat) -> (Vec3, Vec3) {
    let da = nv.da.as_ref().expect("thân có da");
    let h = nv.khung.vrm_xuong(TenVrm::Head).expect("có Head") as u32;
    let ds: Vec<Vec3> = (0..nv.dinh.len())
        .filter(|&i| {
            let (xs, ws) = da.hang(i);
            xs.iter().zip(ws).any(|(&b, &w)| b == h && w >= 0.5)
        })
        .map(|i| nv.dinh[i])
        .collect();
    crate::hop_dau::hop_bao(&ds)
}
