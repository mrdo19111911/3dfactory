//! Mô hình hàm cho vùng lưỡi (chỉ để ngắm khe răng). Nguồn chính: vùng hàm thật MAT-5.7 (`ham_that`); dự
//! phòng: công thức lái ngay `CongThuc::Xuong` của jawOpen (MAT-1.2, `ham_tam`) — khối cứng quay quanh tâm thái
//! dương, trọng số = min(1, Σ hệ số × nhóm), nhóm vắng mặt bỏ qua.

use crate::kieu::{LoiMat, NutArkit, VaoVung, Vec3};
use crate::luoi_kieu::HamLuoi;
use xuong_mat::ap::vi_tri_khop;
use xuong_mat::cong_thuc::{cong_thuc_goc, CongThuc};

/// Mô hình hàm THẬT (MAT-5.7, `ham::dung_hinh_ham`): quay quanh bản lề lồi cầu `goc_mo` × jawOpen (trục x),
/// trọng số `HinhHam::w` — đúng phép LBS mà `VungHam` áp (lưỡi w = 1, cưỡi hàm cứng). Vùng lưỡi CHỈ dùng mô
/// hình này để ngắm khe răng; không cộng chuyển động hàm (vùng hàm đã dời lưỡi).
pub fn ham_that(vao: &VaoVung) -> Result<HamLuoi, LoiMat> {
    let h = crate::ham::dung_hinh_ham(vao, &crate::ham_kieu::ThamSoHam::default())?;
    let goc = h.goc_mo.min(crate::ham_kieu::GOC_TOI_DA);
    Ok(HamLuoi { tam: h.ban_le, truc_goc: Vec3::X * goc, doi: Vec3::ZERO, trong_so: h.w })
}

/// Hàm thật nếu dựng được, không thì hàm tạm.
pub fn ham_luoi(vao: &VaoVung) -> Result<HamLuoi, LoiMat> {
    ham_that(vao).or_else(|_| ham_tam(vao))
}

/// Mô hình hàm tạm từ công thức jawOpen.
pub fn ham_tam(vao: &VaoVung) -> Result<HamLuoi, LoiMat> {
    let Some(CongThuc::Xuong(k)) = cong_thuc_goc(NutArkit::JawOpen) else {
        return Err(LoiMat::ThieuDuLieu("công thức jawOpen".into()));
    };
    let dinh = &vao.luoi.dinh;
    let d64: Vec<_> = dinh.iter().map(|p| p.as_dvec3()).collect();
    let mut tam = Vec3::ZERO;
    for (ten, h) in &k.tam {
        let kh = vao.khop.tim(ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp {ten}")))?;
        kh.kiem(dinh.len())?;
        tam += vi_tri_khop(kh, &d64).as_vec3() * *h as f32;
    }
    let mut trong_so = vec![0.0f32; dinh.len()];
    for (ten, h) in &k.nhom {
        if let Some((cs, w)) = vao.nhom.nhom(ten) {
            for (&i, &x) in cs.iter().zip(w) {
                if let Some(o) = trong_so.get_mut(i as usize) {
                    *o += *h as f32 * x;
                }
            }
        }
    }
    trong_so.iter_mut().for_each(|x| *x = x.clamp(0.0, 1.0));
    if !tam.is_finite() || trong_so.iter().all(|&x| x == 0.0) {
        return Err(LoiMat::ThieuDuLieu("hàm: tâm không hữu hạn hoặc không đỉnh nào theo hàm".into()));
    }
    Ok(HamLuoi { tam, truc_goc: k.truc_goc.as_vec3(), doi: k.doi.as_vec3(), trong_so })
}
