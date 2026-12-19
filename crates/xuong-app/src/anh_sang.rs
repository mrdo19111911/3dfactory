//! Ánh sáng của khung nhìn: bộ đèn + độ mạnh ánh môi trường (`Canh::moi_truong`) cho cảnh, dựng từ gói đèn đang chọn
//! (`goi/anh_sang.rs`; hộp chọn "Ánh sáng: …" trên dải Góc nhìn → `LenhXem::AnhSang(mã)`). Mã đang chọn nằm ở
//! `XemGocNhin::anh_sang`. Trạng thái app: không lưu vào dự án, không vào hoàn tác.
//!
//! Quy ước độ rọi của `xuong_ve::den` (albedo × E × cos, không chia π; trung bình max(cos, 0) trên cầu = 1/4; môi trường
//! độ mạnh k có độ rọi trung bình k): ba gói mặc định chọn số để độ rọi trung bình trên cầu ≈ 1 → cùng phơi sáng
//! `PHOI_SANG_MAC_DINH`, độ sáng trên người gần nhau (đo lại bằng ảnh: `ke_hoach/bao_cao/anh_deu_xong.txt`).
pub use xuong_anh_sang::goi::AnhSangCanh;
