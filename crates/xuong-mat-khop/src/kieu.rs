//! Interface công khai của khớp bảng lái theo L3 + hình sửa (phần dư và phối hợp).
//!
//! Khớp L3 (MAT-6.1) chỉ cần: lưới nghỉ, da CSR (đỉnh → xương, ≤ 8 ảnh hưởng), vị trí ĐẦU từng xương (tâm xoay) và
//! mặt nạ xương được dời. Tư thế lệch là TRS hệ THẾ GIỚI quanh đầu xương (như `xuong_mat::tron`), nên KHÔNG phụ thuộc
//! cây cha–con: đổi cây (câu MAT-O) không đổi interface này.

pub use xuong_mat::kieu::{BangLai, Da, Hinh, HinhKhung, HinhSua, LoiMat, NutArkit, RaVung, Trs, TrongNut, Vec3, VungMat};
pub use xuong_mat_hinh::kieu::KhungDinh;

/// Tuỳ chọn giải khớp (Levenberg–Marquardt trên 6 bậc/xương: dời + xoay, co giãn giữ 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TuyChonKhop {
    /// Số vòng Gauss–Newton tối đa (mỗi vòng một hệ chuẩn tắc + Cholesky).
    pub so_vong: usize,
    /// Bỏ delta phần dư nhỏ hơn ngưỡng này (mét) khỏi hình sửa (MAT-6.2).
    pub nguong_du: f32,
    /// Đỉnh thuộc "vùng đích" khi |delta| ≥ tỉ lệ này × |delta| lớn nhất của hình.
    pub ty_le_ho_tro: f32,
    /// Chọn xương khi (Σ trọng số trong vùng đích) / (Σ trọng số mọi đỉnh) ≥ tỉ lệ này.
    pub ty_le_chon: f32,
    /// Luôn chọn xương chủ của đỉnh có |delta| ≥ tỉ lệ này × |delta| lớn nhất.
    pub ty_le_chu: f32,
    /// Điều hoà Tikhonov: μ = hệ số × vết(JᵀJ)/số ẩn, phạt |tham số|² để xương ít ảnh hưởng không bay xa.
    pub dieu_hoa: f64,
    /// Cánh tay đòn quy đổi góc xoay ra mét (m): ẩn xoay = góc × cánh tay, để dời và xoay cùng thang.
    pub canh_tay: f64,
    /// Dừng khi chi phí giảm ít hơn tỉ lệ này trong một vòng.
    pub dung_tuong_doi: f64,
    /// Số vòng tối đa mỗi lần minimax (khởi động từ nghiệm trước nên cần ít vòng).
    pub so_vong_minimax: usize,
    /// Số lần nâng nặng minimax sau lần giải đầu (0 = bình phương tối thiểu thuần).
    pub so_lan_minimax: usize,
    /// Hệ số nặng ban đầu của đỉnh NGOÀI vùng đích (đích ≈ 0): > 1 phạt việc kéo theo đỉnh không cần dời (rò).
    pub nang_ngoai: f64,
    /// Đích RMS / max (mm) dùng để chấm và chọn nghiệm giữa các lần minimax (MAT-6.1: 1,0 / 3,0).
    pub rms_dich_mm: f64,
    pub max_dich_mm: f64,
}

impl Default for TuyChonKhop {
    fn default() -> Self {
        TuyChonKhop {
            so_vong: 40,
            nguong_du: 1e-5,
            ty_le_ho_tro: 0.02,
            ty_le_chon: 0.25,
            ty_le_chu: 0.25,
            dieu_hoa: 1e-5,
            canh_tay: 0.01,
            dung_tuong_doi: 1e-6,
            so_vong_minimax: 10,
            so_lan_minimax: 4,
            nang_ngoai: 1.5,
            rms_dich_mm: 1.0,
            max_dich_mm: 3.0,
        }
    }
}

/// Đầu vào khớp: mọi mảng cùng hệ chỉ số. `da` có `nen.len()` hàng, chỉ số xương < `dau.len()`;
/// `duoc_doi[b]` = xương b được phép dời (xương thân, xương vùng khác → false).
#[derive(Clone, Copy, Debug)]
pub struct VaoKhop<'a> {
    /// Lưới nghỉ (mặt gốc — L3 chỉ đúng ở mặt gốc).
    pub nen: &'a [Vec3],
    pub da: &'a Da,
    /// Đầu xương (tâm xoay) trên lưới nghỉ.
    pub dau: &'a [Vec3],
    pub duoc_doi: &'a [bool],
}

/// Kết quả khớp một hình: TRS lệch (ở trọng số 1) của các xương đã chọn + sai số tự báo của bộ giải.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhopXuong {
    /// (chỉ số xương, TRS lệch hệ thế giới quanh đầu xương); s luôn = 1.
    pub xuong: Vec<(u32, Trs)>,
    /// Số vòng đã chạy (0 nếu nghiệm lật gương từ núm đối bên).
    pub so_vong: usize,
    /// RMS trên vùng đích, max trên mọi đỉnh (mm) — số của bộ giải, test phải tự đo lại.
    pub rms_mm: f32,
    pub max_mm: f32,
    /// RMS trên mọi đỉnh bị dời (đích ≠ 0 hoặc nghiệm dời > `NGUONG_DOI`), mm.
    pub rms_moi_mm: f32,
    /// Rò: dời lớn nhất (mm) của đỉnh ngoài vùng đích, và số đỉnh ngoài vùng đích dời > `NGUONG_RO_MM`.
    pub ro_mm: f32,
    pub so_dinh_ro: usize,
    /// Nghiệm lật gương từ núm đối bên (cặp L/R có đích gương nhau), không giải riêng.
    pub lat_guong: bool,
}

/// Đỉnh coi là "bị dời" khi nghiệm dời nó quá ngưỡng này (m).
pub const NGUONG_DOI: f64 = 1e-7;
/// Ngưỡng đếm đỉnh rò (mm).
pub const NGUONG_RO_MM: f64 = 0.05;
/// |delta| đích lớn hơn ngưỡng này (m) là dữ liệu hỏng (mặt người dời cỡ mm–cm).
pub const GIOI_HAN_DELTA: f32 = 1.0;

/// Kết quả khớp một núm của một vùng: các dòng bảng lái mới của núm + sai số so với L3 (mm), đo qua `tron`.
#[derive(Clone, Debug, PartialEq)]
pub struct KetQuaKhop {
    pub nut: NutArkit,
    pub bang: BangLai,
    pub rms_mm: f32,
    pub max_mm: f32,
}

/// Cặp khép của một hình sửa (MAT-6.2): đỉnh bờ "trên" `tren[k]` chạm đỉnh `duoi[k]` trong hình đích ở mặt gốc;
/// `lech_khung[k]` = vị trí trên − vị trí dưới trong hình đích, ghi trong khung đỉnh của `duoi[k]` (mặt gốc) để
/// đi theo dáng. Ở dáng khác, `sua_theo_dang` kéo từng cặp về đúng độ lệch này (giữ khép như hình đích).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapLech {
    pub tren: Vec<u32>,
    pub duoi: Vec<u32>,
    pub lech_khung: Vec<[f32; 3]>,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mac_dinh() {
        let t = TuyChonKhop::default();
        assert_eq!(t.so_vong, 40);
        assert!(t.ty_le_chon > 0.0 && t.canh_tay > 0.0);
    }
}
