//! Kiểu THÊM cho mô phỏng mảnh rộng (VAI-3.3) và váy → lò xo (VAI-3.4). Tách khỏi `kieu.rs` (đã dài).
//!
//! HỆ TOẠ ĐỘ: mọi vị trí đưa vào `BoMoPhongRong` (mảnh, thân, trường kc) ở hệ CỤC BỘ nhân vật gốc tại hông
//! (`xuong_pbd::kieu` luật 3). Di chuyển đều của gốc (đi thẳng tốc độ không đổi) là hệ quán tính → bỏ được.

use crate::kieu::{MoPhongRong, Vec3};
use xuong_kieu::kieu::Mat4;
use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::{DemBoQua, Ghim};
use xuong_va_cham::kieu::VaChamTheGioi;

/// Số đỉnh proxy tối đa khi mô phỏng (VAI-3.2).
pub const TOI_DA_PROXY: usize = 5000;
/// Độ mềm uốn mặc định của mảnh rộng (compliance, 1/(N·m)); 0 = cứng như giấy (váy nón đứng nguyên dáng).
pub const MEM_UON_RONG: f32 = 0.0;
/// Ngưỡng |kc| tới thân để chọn đỉnh ghim (mét).
pub const NGUONG_GHIM: f32 = 0.01;

/// Bộ mô phỏng mảnh rộng CÓ BỘ ĐỆM (không cấp phát mỗi khung): trạng thái + bộ giải XPBD giữ qua các khung.
#[derive(Debug)]
pub struct BoMoPhongRong {
    pub mp: MoPhongRong,
    pub giai: BoGiai,
    /// Ghim (đích cuối khung) của khung gần nhất (cùng thứ tự `mp.ghim.dinh`).
    pub ghim: Vec<Ghim>,
    /// Bộ đệm: đích ghim đầu khung + ghim nội suy của bước con.
    pub dich_dau: Vec<Vec3>,
    pub ghim_con: Vec<Ghim>,
    /// Pháp tuyến đỉnh thân của khung gần nhất (bộ đệm).
    pub pt_than: Vec<Vec3>,
    /// Cộng dồn số lần bỏ qua/kẹp của bộ giải.
    pub dem: DemBoQua,
    /// Cộng dồn số đích ghim không hữu hạn (thân hỏng; ghim đó bị bộ giải bỏ qua và đếm).
    pub ghim_hong: u64,
}

/// Tư thế thân giả một thời điểm: biến đổi hông (so với lúc nghỉ, hệ cục bộ) + collider ĐÃ Ở HỆ CỤC BỘ
/// (viên nang: 0 = thân, 1 = đùi trái, 2 = đùi phải).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TuTheDiBo {
    pub hong: Mat4,
    pub vc: VaChamTheGioi,
}

/// Chu kỳ đi bộ GIẢ (chưa có chuyển động thật của miền Chuyển động): hai đùi viên nang đung đưa ngược pha,
/// hông lắc ngang + nhún + xoay quanh trục đứng. Mét, rad, giây; hệ cục bộ gốc hông.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiBoGia {
    /// Chu kỳ một sải kép (s).
    pub chu_ky: f32,
    /// Biên độ đung đưa đùi quanh trục x (rad).
    pub bien_dui: f32,
    /// Biên độ lắc ngang hông (m, trục x).
    pub lac_ngang: f32,
    /// Biên độ nhún (m, trục y, tần số gấp đôi).
    pub nhun: f32,
    /// Biên độ xoay hông quanh y (rad).
    pub xoay: f32,
    /// Pha ban đầu (rad).
    pub pha: f32,
    /// Thời gian tăng dần biên độ từ 0 (s) — tránh giật lúc bắt đầu.
    pub khoi_dong: f32,
    /// Khớp hông (đầu đùi) so với gốc hông, bên trái (+x); bên phải đối xứng.
    pub khop_dui: Vec3,
    /// Dài đùi (m) và bán kính viên nang đùi (m).
    pub dai_dui: f32,
    pub r_dui: f32,
    /// Viên nang thân: đầu dưới/đầu trên (so với gốc hông) và bán kính.
    pub than_a: Vec3,
    pub than_b: Vec3,
    pub r_than: f32,
}

/// Số đo một lần chạy mô phỏng mảnh rộng (cộng dồn max qua các khung đã đo).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoRong {
    pub so_khung: u32,
    /// Độ xuyên lớn nhất vào collider (mm, ≥ 0) của đỉnh MÔ PHỎNG (proxy).
    pub xuyen_max_mm: f32,
    /// Tổng (qua khung) số đỉnh proxy xuyên > 1 mm.
    pub so_xuyen_1mm: u64,
    /// Như trên cho lưới ĐẸP (dựng lại từ proxy).
    pub xuyen_dep_max_mm: f32,
    pub so_xuyen_dep_1mm: u64,
    /// Số đỉnh proxy lớn nhất (qua khung) CHẠM đùi: kc tới viên nang đùi (hình 1, 2) < 2 × độ dày vải —
    /// để biết collider đùi thật sự làm việc (0 = váy không chạm đùi, phép thử xuyên vô nghĩa).
    pub cham_dui_max: u32,
    /// Giãn lớn nhất (tỉ lệ, 0.05 = 5 %) của ràng buộc kéo proxy.
    pub gian_max: f64,
    /// Dời lớn nhất một đỉnh trong khung CUỐI (mm/khung).
    pub dich_cuoi_mm: f32,
    /// Có x/v không hữu hạn ở khung nào (không che: dừng tại đó).
    pub nan: bool,
    /// Thời gian bước trung bình (ms/khung, chỉ phần bước, không gồm đo).
    pub ms_khung: f64,
    /// Băm FNV bit vị trí proxy cuối (lặp lại bit).
    pub bam: u64,
}
