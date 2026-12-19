//! Áp một `Lenh` lên `DuAn`, trả lệnh ĐẢO (áp lệnh đảo thì dự án về như trước, so `==` từng bit). Mục GD-1.1.
//!
//! Quy ước đã chốt:
//! - Lệnh đảo dựng từ trạng THẬT của dự án trước khi áp; ô `cu` trong lệnh vào bị BỎ QUA (bảng có thể điền lệch).
//!   Ô `cu` của lệnh đảo = giá trị ngay sau khi áp (chỉ để hiển thị; `ap` cũng không đọc nó).
//! - "Khoá chưa có" (thanh/xương chưa chỉnh = mặc định): `DatThanh.moi = None` / `XoayXuong.moi = None`
//!   nghĩa là XOÁ khoá; `Some(NaN/vô cực)` (kể cả một thành phần quaternion) bị TỪ CHỐI. `DatNutGat` cùng
//!   quy ước (`None` = xoá khoá, `Some(NaN/vô cực)` = từ chối, khoá cũ giữ nguyên); `DatThamSo` (`DuAn::tham_so`) cũng vậy.
//!   Lệnh đảo của việc đặt một khoá chưa có mang `moi: None`.
//! - `XoayXuong` lưu quaternion hữu hạn NGUYÊN TRẠNG (không chuẩn hoá): chuẩn hoá khi nhận sẽ làm lệnh đảo
//!   (mang giá trị cũ chưa chuẩn hoá) không đưa dự án về đúng từng bit — chuẩn hoá thuộc nơi dùng (tầng xương).
//!   Hệ quả GD-4.1: các bảng trong `DuAn` không bao giờ chứa NaN/vô cực → JSON ghi được, khứ hồi `==` đạt;
//!   khoá vắng mặt trong tệp = mặc định của thanh.
//! - NaN / vô cực ở `DatGiay`/`DatThanh`/`XoayXuong`/`DatNutGat`: TỪ CHỐI = dự án không đổi; lệnh đảo không đổi gì.
//! - `DatThanh` với tầng khác `Than`/`Mat`: không đổi gì, lệnh đảo = chính nó. Tên thanh bắt đầu `@` KHÔNG còn nghĩa
//!   đặc biệt (cài đặt tầng đi qua `DatCachGanDa` / `BatMoPhongVai`, lưu ở `DuAn::cai_dat`).
//! - `DatCachGanDa` / `BatMoPhongVai`: ghi `DuAn::cai_dat`; lệnh đảo mang giá trị cũ; đặt trùng = không đổi gì.
//! - `DatCoNguoi`: chỉ nhận giá trị trong `CO_NGUOI` (NaN/vô cực/ngoài khoảng = không đổi gì).
//! - `DatNgoaiHinh`: ghi cả `DuAn::ngoai_hinh` (có số ngoài 0..1 = không đổi gì); lệnh đảo mang giá trị cũ.
//! - `MacDo`: mặc món đã mặc / cởi món chưa mặc = không đổi; lệnh đảo `MacDo { mac: <trạng thái cũ> }` cũng
//!   không đổi gì.
//! - `Phat`: trạng thái phát KHÔNG nằm trong `DuAn` → không đổi dự án, lệnh đảo = chính nó, `sua_du_an` = false
//!   (bấm phát/dừng không vào lịch sử hoàn tác). App tự xử lý `Phat` ngoài `ap`.
//! - `Xem(_)`, `BatDauKeo`, `KetThucKeo`: không đổi dự án, lệnh đảo = chính nó.
//! - `ApMau`: phần `Some` của `moi` được thay cả (xem `DuAn::ap_tom_tat`); lệnh đảo `ApMau { moi: tom_tat }`.
use crate::kieu::{DuAn, Lenh, TangId};
use std::collections::BTreeMap;

/// Khoảng cỡ người được nhận; bảng chỉ cho kéo 150–220 cm, nằm trong khoảng này với mọi dáng người lớn.
pub const CO_NGUOI: std::ops::RangeInclusive<f32> = 0.7..=1.4;

/// Áp `lenh` lên `du_an`; trả lệnh đảo. Lệnh không sửa dự án trả chính nó. Không bao giờ panic.
pub fn ap(du_an: &mut DuAn, lenh: &Lenh) -> Lenh {
    match lenh {
        Lenh::DatThanh { tang, ten, moi, .. } => {
            let bang = match tang {
                TangId::Than => &mut du_an.than,
                TangId::Mat => &mut du_an.mat,
                _ => return lenh.clone(),
            };
            let (cu, sau) = dat_khoa_so(bang, ten, *moi);
            Lenh::DatThanh { tang: *tang, ten: ten.clone(), cu: sau, moi: cu }
        }
        Lenh::DatCachGanDa(c) => Lenh::DatCachGanDa(std::mem::replace(&mut du_an.cai_dat.cach_gan, *c)),
        Lenh::BatMoPhongVai(b) => Lenh::BatMoPhongVai(std::mem::replace(&mut du_an.cai_dat.mo_phong_vai, *b)),
        Lenh::ChonToc { moi, .. } => {
            let cu = du_an.toc.clone();
            crate::toc_theo_kieu::doi_kieu(du_an, moi.clone());
            Lenh::ChonToc { cu: moi.clone(), moi: cu }
        }
        Lenh::MacDo { id, mac } => {
            let co = du_an.do_mac.contains(id);
            if *mac {
                du_an.do_mac.insert(id.clone());
            } else {
                du_an.do_mac.remove(id);
            }
            Lenh::MacDo { id: id.clone(), mac: co }
        }
        Lenh::ChonClip { moi, .. } => {
            let cu = std::mem::replace(&mut du_an.clip, moi.clone());
            Lenh::ChonClip { cu: moi.clone(), moi: cu }
        }
        Lenh::DatGiay(g) => {
            let cu = du_an.giay;
            if g.is_finite() {
                du_an.giay = *g;
            }
            Lenh::DatGiay(cu)
        }
        Lenh::DatCoNguoi { moi, .. } => {
            let cu = du_an.co_nguoi;
            if CO_NGUOI.contains(moi) {
                du_an.co_nguoi = *moi;
            }
            Lenh::DatCoNguoi { cu: du_an.co_nguoi, moi: cu }
        }
        Lenh::DatNgoaiHinh(n) => {
            let cu = du_an.ngoai_hinh;
            if n.hop_le() {
                du_an.ngoai_hinh = *n;
            }
            Lenh::DatNgoaiHinh(cu)
        }
        Lenh::DatDoLot(d) => {
            let cu = du_an.do_lot;
            if d.hop_le() {
                du_an.do_lot = *d;
            }
            Lenh::DatDoLot(cu)
        }
        Lenh::XoayXuong { xuong, moi, .. } => {
            let cu = du_an.xoay_tay.get(xuong).copied();
            match moi {
                None => {
                    du_an.xoay_tay.remove(xuong);
                }
                Some(q) if q.is_finite() => {
                    du_an.xoay_tay.insert(xuong.clone(), *q);
                }
                Some(_) => {} // NaN/vô cực: từ chối
            }
            let sau = du_an.xoay_tay.get(xuong).copied();
            Lenh::XoayXuong { xuong: xuong.clone(), cu: sau, moi: cu }
        }
        Lenh::DatNutGat { ten, moi, .. } => {
            let (cu, sau) = dat_khoa_so(&mut du_an.nut_gat_tay, ten, *moi);
            Lenh::DatNutGat { ten: ten.clone(), cu: sau, moi: cu }
        }
        Lenh::DatThamSo { khoa, moi, .. } => {
            let (cu, sau) = dat_khoa_so(&mut du_an.tham_so, khoa, *moi);
            Lenh::DatThamSo { khoa: khoa.clone(), cu: sau, moi: cu }
        }
        Lenh::ApMau { moi, .. } => {
            let cu = du_an.tom_tat(moi);
            let toc_cu = du_an.toc.clone();
            du_an.ap_tom_tat(moi);
            // mẫu đổi kiểu tóc cũng phải nhớ / trả mức Chân tóc theo kiểu (`toc_theo_kieu`)
            let toc_moi = std::mem::replace(&mut du_an.toc, toc_cu);
            crate::toc_theo_kieu::doi_kieu(du_an, toc_moi);
            let sau = du_an.tom_tat(moi);
            Lenh::ApMau { cu: Box::new(sau), moi: Box::new(cu) }
        }
        Lenh::DatTach { moi, .. } => {
            let cu = du_an.tach;
            if moi.as_ref().is_none_or(|n| n.hop_le()) {
                du_an.tach = *moi;
            }
            Lenh::DatTach { cu: du_an.tach, moi: cu }
        }
        Lenh::DatNangToc { moi, .. } => {
            let cu = du_an.toc_nang_mm;
            if xuong_bang::kieu::TOC_NANG_KHOANG.contains(moi) {
                du_an.toc_nang_mm = *moi;
            }
            Lenh::DatNangToc { cu: du_an.toc_nang_mm, moi: cu }
        }
        Lenh::Phat(_) | Lenh::Xem(_) | Lenh::BatDauKeo | Lenh::KetThucKeo => lenh.clone(),
    }
}

/// Đặt khoá số theo quy ước: `None` = xoá khoá, `Some(hữu hạn)` = ghi, `Some(NaN/vô cực)` = từ chối.
/// Trả (giá trị trước, giá trị sau); `None` = khoá vắng mặt.
fn dat_khoa_so(bang: &mut BTreeMap<String, f32>, ten: &str, moi: Option<f32>) -> (Option<f32>, Option<f32>) {
    let cu = bang.get(ten).copied();
    match moi {
        None => {
            bang.remove(ten);
        }
        Some(v) if v.is_finite() => {
            bang.insert(ten.to_owned(), v);
        }
        Some(_) => {}
    }
    (cu, bang.get(ten).copied())
}

/// Lệnh có sửa dự án (vào lịch sử hoàn tác) không. `Xem`, `Phat`, `BatDauKeo`, `KetThucKeo` → false.
pub fn sua_du_an(lenh: &Lenh) -> bool {
    !matches!(lenh, Lenh::Xem(_) | Lenh::Phat(_) | Lenh::BatDauKeo | Lenh::KetThucKeo)
}
