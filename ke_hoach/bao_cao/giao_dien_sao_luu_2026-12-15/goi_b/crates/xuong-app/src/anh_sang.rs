//! Ánh sáng của khung nhìn: bộ đèn + độ mạnh ánh môi trường (`Canh::moi_truong`) cho cảnh, dựng từ gói đèn đang chọn
//! (`goi/anh_sang.rs`; hộp chọn "Ánh sáng: …" trên dải Góc nhìn → `LenhXem::AnhSang(mã)`). Mã đang chọn nằm ở
//! `XemGocNhin::anh_sang`. Trạng thái app: không lưu vào dự án, không vào hoàn tác.
//!
//! Quy ước độ rọi của `xuong_ve::den` (albedo × E × cos, không chia π; trung bình max(cos, 0) trên cầu = 1/4; môi trường
//! độ mạnh k có độ rọi trung bình k): ba gói mặc định chọn số để độ rọi trung bình trên cầu ≈ 1 → cùng phơi sáng
//! `PHOI_SANG_MAC_DINH`, độ sáng trên người gần nhau (đo lại bằng ảnh: `ke_hoach/bao_cao/anh_deu_xong.txt`).
use crate::goi::anh_sang::{doc, GoiDen, MAC_DINH, MA_MAC_DINH};
use xuong_ve::kieu::{Den, Vec3};

/// Ánh sáng của cảnh theo gói đèn đang chọn.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhSangCanh {
    pub den: Vec<Den>,
    /// Độ mạnh ánh môi trường (`Canh::moi_truong`).
    pub moi_truong: f32,
}

impl AnhSangCanh {
    /// Đèn của gói `g`: hướng chuẩn hoá bằng `normalize()` (như `Den::default`), màu trắng, đèn hướng (không điểm).
    pub fn tu_goi(g: &GoiDen) -> Self {
        let den = g
            .den
            .iter()
            .map(|d| Den { huong: Vec3::from_slice(&d.huong).normalize(), cuong_do: d.cuong_do, bong: d.bong, ..Den::default() })
            .collect();
        AnhSangCanh { den, moi_truong: g.moi_truong }
    }
}

impl Default for AnhSangCanh {
    /// Gói nhúng `deu`.
    fn default() -> Self {
        let nd = MAC_DINH.iter().find(|(m, _)| *m == MA_MAC_DINH).map(|(_, nd)| *nd).unwrap_or_default();
        AnhSangCanh::tu_goi(&doc(MA_MAC_DINH, nd).expect("gói nhúng deu đọc được (test goi_anh_sang)"))
    }
}
