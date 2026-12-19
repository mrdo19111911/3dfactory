//! Interface vùng lưỡi (MAT-5.8): tham số, hằng tên khớp, mô hình hàm dùng để ngắm khe răng, và kết quả thiết
//! kế (tư thế 5 đốt). Mọi độ dài tỉ lệ theo RỘNG MIỆNG (khoảng cách hai khoé); không chỉ số đỉnh/toạ độ riêng.
//!
//! Bố cục `RaVung` của vùng lưỡi (đọc bởi `luoi_lai`):
//! - xương 0 `luoi.goc` (mọi đỉnh không phải lưỡi, đứng yên), 1..=5 `luoi.1`…`luoi.5` (đốt gốc → đầu lưỡi,
//!   đầu xương = trọng tâm đốt), 6 `MCH-luoi.mo_ham` (không lái đỉnh nào: giữ tham số cổng há hàm);
//! - dòng `(TongueOut, k, Trs)`: tư thế đốt k khi tongueOut = 1 và jawOpen = `jo_du`;
//! - dòng `(JawOpen, k, Trs)`: độ dốc theo jawOpen sau `jo_du` (t = m/1 jawOpen, s − 1 = co giãn/1 jawOpen),
//!   nhân thêm tongueOut;
//! - dòng `(JawOpen, 6, Trs { t: (jo_bat_dau, jo_du, g0) })`: cổng — lưỡi chỉ thè khi hàm há.

use crate::kieu::Vec3;

/// Số đốt lưỡi.
pub const SO_DOT: usize = 5;
/// Chuỗi khớp rigify của lưỡi, GỐC → ĐẦU lưỡi (rigify đặt `tongue` ở đầu lưỡi, `.002` ở gốc).
pub const CHUOI_LUOI: [&str; 4] = ["joint_tongue.002_tail", "joint_tongue.001_tail", "joint_tongue_tail", "joint_tongue_head"];
/// Hai khoé miệng (đo rộng miệng).
pub const MOC_KHOE: [&str; 2] = ["joint_lip.T.L.001_tail", "joint_lip.T.R.001_tail"];
/// Giữa môi trên, giữa môi dưới (mặt trước môi).
pub const MOC_MOI: [&str; 2] = ["joint_lip.T.L_head", "joint_lip.B.L_head"];
/// Chỉ số xương cổng trong `RaVung::xuong`.
pub const XUONG_CONG: u16 = SO_DOT as u16 + 1;

/// Tham số vùng lưỡi (không thứ nguyên, độ dài theo rộng miệng `r`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoLuoi {
    /// jawOpen mà lưỡi thè đủ (lời tiêu chuẩn: jawOpen ≥ 0,3).
    pub jo_du: f32,
    /// Đầu lưỡi đặt trước mặt môi bao nhiêu (× r).
    pub qua_moi: f32,
    /// Phân bố dời dọc lưỡi: đốt k dời (k/4)^mu × dời đầu lưỡi (mu > 1: phần trước giãn nhiều, gốc gần yên).
    pub mu: f32,
    /// Hệ số bề ngang các đốt thè ra.
    pub hep: f32,
    /// Bề dày đốt qua khe răng = `day_khe` × khe răng cửa.
    pub day_khe: f32,
    /// Cổng mở bắt đầu khi khe răng cửa đạt tỉ lệ này của khe ở `jo_du`.
    pub khe_mo: f32,
    /// Trần thè khi hàm khép (× r) — "tự giới hạn".
    pub tran_kin: f32,
    /// Biên an toàn với răng khi hàm khép (× r).
    pub bien: f32,
}

impl Default for ThamSoLuoi {
    fn default() -> Self {
        ThamSoLuoi { jo_du: 0.3, qua_moi: 0.35, mu: 2.0, hep: 0.5, day_khe: 0.5, khe_mo: 0.5, tran_kin: 0.03, bien: 0.01 }
    }
}

/// Mô hình hàm mà lưỡi dùng để ngắm khe răng: khối cứng quay `truc_goc × jawOpen` quanh `tam`, dời
/// `doi × jawOpen`, trộn theo trọng số đỉnh. Nguồn (`luoi_ham`): vùng hàm thật MAT-5.7, dự phòng công thức
/// tạm `CongThuc::Xuong` (MAT-1.2). Chỉ dùng để NGẮM; chuyển động hàm do vùng hàm cộng.
#[derive(Clone, Debug, PartialEq)]
pub struct HamLuoi {
    pub tam: Vec3,
    pub truc_goc: Vec3,
    pub doi: Vec3,
    /// Trọng số theo hàm của từng đỉnh (0..1).
    pub trong_so: Vec<f32>,
}

impl HamLuoi {
    /// Vị trí điểm `p` có trọng số hàm `w` ở jawOpen = `jo`.
    pub fn dat_diem(&self, p: Vec3, w: f32, jo: f32) -> Vec3 {
        if w == 0.0 || jo == 0.0 {
            return p;
        }
        let q = glam::Quat::from_scaled_axis(self.truc_goc * jo) * (p - self.tam) + self.tam + self.doi * jo;
        p + (q - p) * w
    }

    /// Vị trí đỉnh `i` của `dinh` ở jawOpen = `jo`.
    pub fn dat(&self, dinh: &[Vec3], i: usize, jo: f32) -> Vec3 {
        self.dat_diem(dinh[i], self.trong_so.get(i).copied().unwrap_or(0.0), jo)
    }
}

/// Tư thế của 5 đốt ở một độ há: dời trọng tâm đốt và co giãn quanh trọng tâm (trục thế giới).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TuTheDot {
    pub t: [Vec3; SO_DOT],
    pub s: [Vec3; SO_DOT],
}

/// Kết quả thiết kế: tư thế ở `jo_du` và ở jawOpen = 1, cổng [jo_bat_dau, jo_du], trần khi khép g0 (0..1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DichLuoi {
    pub du: TuTheDot,
    pub mot: TuTheDot,
    pub jo_bat_dau: f32,
    pub jo_du: f32,
    pub g0: f32,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ham_quay_dung_goc() {
        let h = HamLuoi { tam: Vec3::ZERO, truc_goc: Vec3::X * 0.5, doi: Vec3::ZERO, trong_so: vec![1.0, 0.0] };
        let d = [Vec3::Z, Vec3::Z];
        let p = h.dat(&d, 0, 1.0);
        assert!((p - Vec3::new(0.0, -(0.5f32).sin(), 0.5f32.cos())).length() < 1e-6, "{p}");
        assert_eq!(h.dat(&d, 1, 1.0), Vec3::Z);
        assert_eq!(h.dat(&d, 0, 0.0), Vec3::Z);
        assert!(ThamSoLuoi::default().jo_du <= 0.3);
    }
}
