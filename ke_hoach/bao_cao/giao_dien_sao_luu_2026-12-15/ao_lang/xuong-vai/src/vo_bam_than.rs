//! VỎ RỜI BÁM MẶT THÂN TỪNG ĐỈNH (VAI-3.6 vòng 4) — CHƯA NỐI. Đo 2026-12-12 (3 bộ chuẩn, `chan_doan_rong`): thay
//! "một tam giác thân cứng cho cả vỏ" của `vo_theo` bằng cách dưới đây KHÔNG giảm xuyên (65–77 mm: vỏ nổi trên
//! bụng/hông, đùi gập vào khoảng trống) mà lưới đẹp giãn 362 % ở dáng A, 593 % giơ tay → `vo_theo` giữ cứng, xuyên
//! xử lý bằng `day_dep`. Giữ lại để thử với vỏ thật sát da.
//! Vỏ không ghim gần thân hơn gần vải: bám cứng cả vỏ vào một tam giác thân → khi đùi gập cả vỏ quay cứng cắm vào
//! thân (đo: lưới hiển thị xuyên 57–62 mm trong khi proxy chỉ 0–5 mm). Ở đây mỗi đỉnh đẹp bám RIÊNG:
//! 1. Chọn tam giác thân LIÊN TỤC theo lưới vỏ (`bam_mat_chon::chon_tam`: lọc hướng + lan theo cạnh vỏ) — đỉnh kề bám
//!    vùng thân kề nhau. Ngoài bán kính → tam giác gần nhất không lọc.
//! 2. Bản sao VÙNG thân (không phải từng tam giác rời): mọi tam giác thân chạm đỉnh của tam giác đã chọn, đỉnh dùng
//!    CHUNG → pháp tuyến đỉnh của bản sao (`ap_proxy` tính trên proxy) trùng pháp tuyến thân ở 3 đỉnh tam giác chọn.
//!    Mỗi đỉnh bản sao là đỉnh proxy MỚI ghim cứng đúng vào đỉnh thân (cao 0), không ràng buộc kéo/uốn.
//! 3. Toạ độ (trọng tâm, cao dọc pháp tuyến nội suy, phần dư khung) bằng `bam_mat_mot::bam_mot` (Newton có kiểm
//!    nghiệm) — cùng công thức dựng lại với `bam_proxy::ap_bam_proxy` → nghỉ dựng lại đúng, khi thân biến dạng đỉnh
//!    giữ độ cao trên mặt thân (không quay cứng cả vỏ).
//! Vòng trước "neo từng đỉnh" (giãn 10³ %, xuyên 55–82 mm) dùng tam giác thân gần nhất không lọc + bản sao TỪNG tam giác
//! (pháp tuyến = pháp tuyến mặt, gãy giữa tam giác kề) + cao 0 (toàn bộ độ lệch nằm trong khung xoay cứng).
//! Tất định: thứ tự chỉ số cố định.

use crate::kieu::{AnhXaBam, Vec3};

/// Bán kính tìm tam giác thân có lọc hướng cho vỏ rời (m).
pub const BAN_KINH_VO: f32 = 0.3;

/// Chỗ bám một đỉnh đẹp vào proxy: tam giác proxy, trọng tâm, cao, phần dư khung.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChoVo {
    pub tam: u32,
    pub bary: Vec3,
    pub cao: f32,
    pub lech: Vec3,
}

/// Proxy đang dựng (thêm bản sao vùng thân vào đây).
pub struct ProxyDung<'a> {
    pub dinh: &'a mut Vec<Vec3>,
    pub tam: &'a mut Vec<[u32; 3]>,
    pub ghim_dinh: &'a mut Vec<u32>,
    pub ghim_bam: &'a mut AnhXaBam,
    pub neo: &'a mut Vec<u32>,
}
