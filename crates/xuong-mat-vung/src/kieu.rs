//! Interface công khai của 8 vùng mặt: mỗi vùng là một struct rỗng cài `xuong_mat::kieu::VungMat`.

pub use xuong_mat::kieu::{
    BangLai, LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat,
};
/// Toán tử bề mặt dùng khi các vùng thật thay phần giả (mặt nạ, khung đỉnh, cặp khép).
pub use xuong_mat_hinh::kieu::{CapKhep, KhungDinh, MatNa};

/// Cách đặt một vùng giả trên đầu bất kỳ (toạ độ TƯƠNG ĐỐI: tâm đầu = 0, đơn vị = nửa chiều cao đầu).
/// GIẢ: các mục MAT-5.x thay bằng xương thật từ `xuong-mat-xuong`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatVung {
    pub vung: VungTen,
    /// Tâm vùng phía trái nhân vật (+x) khi `doi_xung`, hoặc tâm giữa.
    pub tam: Vec3,
    /// Bán kính ảnh hưởng (tương đối).
    pub ban_kinh: f32,
    /// true = hai xương .L/.R đối xứng; false = một xương giữa.
    pub doi_xung: bool,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dat_vung_sao_chep() {
        let d = DatVung { vung: VungTen::Mi, tam: Vec3::X, ban_kinh: 0.2, doi_xung: true };
        let e = d;
        assert_eq!(d, e);
    }
}
