//! Chế độ ánh sáng của khung nhìn (`LenhXem::AnhSang`, bộ chọn "Ánh sáng: Đều | 1 đèn | 2 đèn" trên dải Góc nhìn):
//! bộ đèn + độ mạnh ánh môi trường (`Canh::moi_truong`) cho cảnh. Trạng thái app: không lưu vào dự án, không vào hoàn tác.
//!
//! Quy ước độ rọi của `xuong_ve::den` (albedo × E × cos, không chia π; trung bình max(cos, 0) trên cầu = 1/4; môi trường
//! độ mạnh k có độ rọi trung bình k): chọn số để mỗi chế độ có độ rọi trung bình trên cầu ≈ 1 → cùng phơi sáng
//! `PHOI_SANG_MAC_DINH`, độ sáng trên người gần nhau (đo lại bằng ảnh: `ke_hoach/bao_cao/anh_deu_xong.txt`).
use xuong_bang::kieu::CheDoAnhSang;
use xuong_ve::kieu::{Den, Vec3};

/// Đều: chỉ môi trường, không đèn → không bóng đổ, không bóng tiếp xúc.
pub const MOI_DEU: f32 = 1.0;
/// 1 đèn: đèn chính `Den::default` (hướng, có bóng) cường độ 4/3 + môi trường 2/3 (4/3 · 1/4 + 2/3 = 1).
pub const DEN_MOT: f32 = 4.0 / 3.0;
pub const MOI_MOT: f32 = 2.0 / 3.0;
/// 2 đèn: đèn chính 1 (có bóng) + đèn phụ 0,5 (không bóng) + môi trường 5/8 ((1 + 0,5) · 1/4 + 5/8 = 1).
pub const DEN_HAI: (f32, f32) = (1.0, 0.5);
pub const MOI_HAI: f32 = 0.625;
/// Hướng tia đèn phụ (chưa chuẩn hoá): đèn đặt phía đối diện đèn chính theo trục ngang (−x), chếch ra trước (+z),
/// hơi cao (tia đi xuống nhẹ) → làm sáng phía khuất của đèn chính, không đổ bóng.
pub const HUONG_PHU: Vec3 = Vec3::new(0.7, -0.2, -0.7);

/// Ánh sáng của cảnh theo chế độ đang chọn.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhSangCanh {
    pub che_do: CheDoAnhSang,
    pub den: Vec<Den>,
    /// Độ mạnh ánh môi trường (`Canh::moi_truong`), > 0 ở mọi chế độ.
    pub moi_truong: f32,
}

impl AnhSangCanh {
    pub fn moi(che_do: CheDoAnhSang) -> Self {
        let chinh = |cuong_do| Den { cuong_do, ..Den::default() };
        let (den, moi_truong) = match che_do {
            CheDoAnhSang::Deu => (Vec::new(), MOI_DEU),
            CheDoAnhSang::MotDen => (vec![chinh(DEN_MOT)], MOI_MOT),
            CheDoAnhSang::HaiDen => {
                let phu = Den { huong: HUONG_PHU.normalize(), cuong_do: DEN_HAI.1, bong: false, ..Den::default() };
                (vec![chinh(DEN_HAI.0), phu], MOI_HAI)
            }
        };
        AnhSangCanh { che_do, den, moi_truong }
    }
}

impl Default for AnhSangCanh {
    fn default() -> Self {
        AnhSangCanh::moi(CheDoAnhSang::default())
    }
}
