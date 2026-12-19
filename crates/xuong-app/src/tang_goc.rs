//! Lệnh → tầng gốc bị bẩn (chưa lan); bảng lệnh → tầng ở đầu `tang.rs`, nơi `tang_goc` cũng được xuất lại.
use crate::kieu::{DuAnTomTat, Lenh, TangId};

/// Tầng gốc bị bẩn do mẫu thư viện (phần `Some` của tóm tắt).
fn goc_mau(m: &DuAnTomTat, ra: &mut Vec<TangId>) {
    let cap = [
        (m.than.is_some(), TangId::Than),
        (m.mat.is_some(), TangId::Mat),
        (m.toc.is_some(), TangId::Toc),
        (m.do_mac.is_some(), TangId::Vai),
        (m.clip.is_some(), TangId::Dong),
    ];
    ra.extend(cap.into_iter().filter(|c| c.0).map(|c| c.1));
}

/// Tầng gốc mà lệnh làm bẩn (chưa lan). Rỗng = lệnh không làm bẩn tầng nào.
pub fn tang_goc(lenh: &Lenh) -> Vec<TangId> {
    let mut ra = Vec::new();
    match lenh {
        Lenh::DatThanh { tang, .. } => ra.push(*tang),
        Lenh::DatNutGat { .. } => ra.push(TangId::Mat),
        Lenh::DatCachGanDa(_) => ra.push(TangId::Da),
        Lenh::ChonToc { .. } | Lenh::DatNangToc { .. } => ra.push(TangId::Toc),
        Lenh::MacDo { .. } | Lenh::BatMoPhongVai(_) | Lenh::DatDoLot(_) => ra.push(TangId::Vai),
        Lenh::ChonClip { .. } | Lenh::DatGiay(_) | Lenh::XoayXuong { .. } => ra.push(TangId::Dong),
        Lenh::ApMau { cu, moi } => {
            goc_mau(cu, &mut ra);
            goc_mau(moi, &mut ra);
        }
        Lenh::Xem(_) | Lenh::Phat(_) | Lenh::BatDauKeo | Lenh::KetThucKeo | Lenh::DatCoNguoi { .. } | Lenh::DatNgoaiHinh(_) | Lenh::DatTach { .. } => {}
        // tham số gói: móc `nhip_tham_so` (goi/tham_so.rs) tự áp gói lên app và làm bẩn tầng cần thiết
        Lenh::DatThamSo { .. } => {}
    }
    ra
}
