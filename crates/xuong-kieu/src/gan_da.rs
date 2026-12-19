//! Trait gắn da xuyên miền (KIEN_TRUC §3, §6): DA cài (LBS nhanh, DQS, CoR); MAT, VAI, XEM, app dùng.
//! Bản tham chiếu đơn giản là `lbs::lbs_dinh`; mọi bản cài phải khớp nó (LBS) trong ngưỡng của DA.

use crate::luoi::NhanVat;
use glam::{Mat4, Vec3};

/// Bộ gắn da. Object-safe: dùng dưới dạng `Box<dyn GanDa>`.
pub trait GanDa {
    /// Chuẩn bị một lần cho nhân vật (đọc `nv.da`, `nv.dinh`, `nv.khung`): CoR tính tâm xoay, LBS có thể rỗng.
    /// Gọi lại khi lưới nghỉ/da/khung đổi.
    fn chuan_bi(&mut self, nv: &NhanVat);
    /// Gắn da một khung: `ma_tran_da` = `dong_hoc::ma_tran_da` (một ma trận mỗi xương), `dinh_nghi` = lưới nghỉ
    /// đã cộng nút gạt (`lbs::cong_hinh`), `ra.len() == dinh_nghi.len()`. Không cấp phát.
    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]);
}

#[cfg(test)]
mod thu {
    use super::*;

    struct DungYen;
    impl GanDa for DungYen {
        fn chuan_bi(&mut self, _nv: &NhanVat) {}
        fn gan(&self, _m: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
            ra.copy_from_slice(dinh_nghi);
        }
    }

    #[test]
    fn object_safe() {
        let mut g: Box<dyn GanDa> = Box::new(DungYen);
        g.chuan_bi(&NhanVat::default());
        let mut ra = [Vec3::ZERO];
        g.gan(&[], &[Vec3::ONE], &mut ra);
        assert_eq!(ra[0], Vec3::ONE);
    }
}
