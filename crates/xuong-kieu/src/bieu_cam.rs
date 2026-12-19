//! Biểu cảm bằng xương mặt nhìn từ phía bộ xuất (XUAT) — MAT/app cài trait này, XUAT không phụ thuộc MAT.

use crate::chuyen_dong::TuThe;

/// Danh sách biểu cảm (52 ARKit hoặc preset VRM) và tư thế xương mặt của từng cái ở trọng số 1. Object-safe.
pub trait BieuCamXuong {
    /// Số biểu cảm; `i` dưới đây chạy trong 0..so().
    fn so(&self) -> usize;
    /// Tên biểu cảm `i`, đúng chính tả ARKit ("eyeBlinkLeft"…) hoặc preset VRM.
    fn ten(&self, i: usize) -> &str;
    /// Chỉ số (trong `BoKhung::xuong`) các xương mặt mà biểu cảm điều khiển.
    fn xuong_mat(&self) -> &[usize];
    /// Ghi tư thế biểu cảm `i` ở trọng số 1 vào `ra`: chỉ sửa `ra.cuc_bo[b]` với b thuộc `xuong_mat()`
    /// (TRS cục bộ TUYỆT ĐỐI); các xương khác giữ nguyên giá trị người gọi đã đặt (thường là nghỉ).
    fn tu_the(&self, i: usize, ra: &mut TuThe);
}

#[cfg(test)]
mod thu {
    use super::*;

    struct Rong;
    impl BieuCamXuong for Rong {
        fn so(&self) -> usize {
            1
        }
        fn ten(&self, _i: usize) -> &str {
            "jawOpen"
        }
        fn xuong_mat(&self) -> &[usize] {
            &[]
        }
        fn tu_the(&self, _i: usize, _ra: &mut TuThe) {}
    }

    #[test]
    fn object_safe() {
        let b: Box<dyn BieuCamXuong> = Box::new(Rong);
        assert_eq!(b.so(), 1);
        assert_eq!(b.ten(0), "jawOpen");
        let mut tt = TuThe::default();
        b.tu_the(0, &mut tt);
        assert!(tt.cuc_bo.is_empty());
    }
}
