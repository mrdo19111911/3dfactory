//! Dữ liệu giả: đầu giả của `xuong_mat::gia` + đường viền môi trên giả (đỉnh sát khe miệng, phía trước).

pub use xuong_mat::gia::{dau_gia, DauGia};

use crate::kieu::DuongMat;

/// Đường giả: các đỉnh đầu nằm sát trên khe miệng (|y − y_miệng| < 5 mm, z > 6 cm), xếp theo x tăng.
pub fn duong_moi_gia(g: &DauGia) -> DuongMat {
    let y_mieng = xuong_mat::gia::TAM_DAU.y - 0.036;
    let mut dinh: Vec<u32> = g.khoang[0]
        .clone()
        .filter(|&i| {
            let p = g.nv.dinh[i as usize];
            (p.y - y_mieng).abs() < 0.005 && p.z > 0.06 && p.y > y_mieng
        })
        .collect();
    dinh.sort_by(|&a, &b| g.nv.dinh[a as usize].x.total_cmp(&g.nv.dinh[b as usize].x));
    DuongMat { ten: "moi.tren.gia".into(), dinh, kin: false }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn duong_co_dinh() {
        let g = dau_gia();
        let d = duong_moi_gia(&g);
        assert!(d.dinh.len() >= 4, "{}", d.dinh.len());
    }
}
