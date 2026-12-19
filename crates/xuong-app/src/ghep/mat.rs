//! GD-7.4 — Ghép tầng mặt. Danh mục 52 núm ARKit lấy THẬT từ `xuong_mat::kieu::NutArkit` (MAT-7.1).
//! Tầng `Mat` (đọc Than) gom trọng số theo TÊN: `DuAn::mat` (núm ARKit + thanh hình mặt) rồi `DuAn::nut_gat_tay`
//! (chỉnh tay đè lên) → `du_lieu.hinh_ten`; tầng GanDa cộng các nút gạt cùng tên của nhân vật vào lưới nghỉ.
//! Kéo núm chỉ làm bẩn Mat → GanDa → Ve (không dựng lại thân/khung/da).
//! CHƯA nối (cần MAT xuất trait cho app): rig mặt theo vùng (`VungMat`, xương mặt 150–200), nhìn theo + chớp
//! (`xuong-mat-song`, cần giờ phát). Nhân vật không có nút gạt tên ARKit thì núm không đổi hình (không lỗi).
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::kieu_ghep::DuLieuTang;
use std::collections::BTreeMap;
use std::sync::Arc;
use xuong_bang::kieu::ThanhXem;
use xuong_mat::kieu::NutArkit;

/// 52 núm ARKit cho bảng tạo mặt (nhóm "ARKit", 0..1, mặc định 0), đúng thứ tự của MAT.
pub fn danh_muc_num() -> Vec<ThanhXem> {
    NutArkit::tat_ca()
        .map(|n| ThanhXem { ten: n.ten().into(), nhom: "ARKit".into(), min: 0.0, max: 1.0, mac_dinh: 0.0, gia_tri: 0.0 })
        .collect()
}

/// Trọng số theo tên của dự án: `mat` rồi `nut_gat_tay` đè. Giá trị kẹp vào [0,1], NaN → 0.
pub fn hinh_theo_ten(d: &DuAn) -> Vec<(String, f32)> {
    let mut m: BTreeMap<&str, f32> = d.mat.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    m.extend(d.nut_gat_tay.iter().map(|(k, v)| (k.as_str(), *v)));
    m.into_iter().map(|(k, v)| (k.to_owned(), if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) })).collect()
}

/// Tầng `TangId::Mat`.
#[derive(Debug, Default)]
pub struct TangMat {}

impl MayTang for TangMat {
    fn tang(&self) -> TangId {
        TangId::Mat
    }

    fn tinh(&mut self, du_an: &DuAn, _vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let du_lieu = DuLieuTang { hinh_ten: Some(Arc::new(hinh_theo_ten(du_an))), ..Default::default() };
        Ok(KetQuaTang { tang: Some(TangId::Mat), du_lieu, ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nut_duoc_kep_vao_0_1() {
        let mut d = DuAn::default();
        d.mat.insert("a".into(), 5.0);
        d.mat.insert("b".into(), -3.0);
        d.mat.insert("c".into(), f32::NAN);
        d.nut_gat_tay.insert("d".into(), f32::INFINITY);
        let h: std::collections::BTreeMap<_, _> = hinh_theo_ten(&d).into_iter().collect();
        assert_eq!((h["a"], h["b"], h["c"], h["d"]), (1.0, 0.0, 0.0, 1.0));
    }
}
