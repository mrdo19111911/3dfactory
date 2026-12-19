//! Interface vùng hàm (MAT-5.7): tham số, kết quả phân lưới cứng trong miệng, bản lề (lồi cầu) và hằng của kế hoạch.
//! Luật chung, không chỉ số đỉnh / toạ độ riêng nhân vật:
//! - Hàm dưới là MỘT xương cứng `ham`, đầu xương = bản lề giữa hai lồi cầu; jawOpen quay quanh trục ngang (x),
//!   jawLeft/Right quay quanh trục đứng (y) qua bản lề, jawForward dời +z. Bảng lái lưu ở w = 1.
//! - Lưới cứng trong miệng: thành phần liên thông của tam giác `LoaiBe::Rang` thuộc hàm dưới (nghe `ORG-teeth.B`
//!   nhiều hơn `ORG-teeth.T`) đi theo hàm trọng số 1; hàm trên trọng số 0; lưỡi (`LoaiBe::Luoi`) theo hàm 1.
//! - Góc há chọn theo khe răng cửa mục tiêu (giữa khoảng kế hoạch 22–30 mm), kẹp ≤ 25° (giới hạn cứng).

use crate::kieu::Vec3;

/// Khe răng cửa kế hoạch (m): [thấp, cao]. Mục tiêu dựng = giữa khoảng.
pub const KHE_KE_HOACH: [f32; 2] = [0.022, 0.030];
/// Giới hạn cứng góc quay hàm (rad) = 25°.
pub const GOC_TOI_DA: f32 = 25.0 * std::f32::consts::PI / 180.0;
/// Chỉ số xương hàm trong `RaVung::xuong` (0 = `ham.goc` đứng yên).
pub const XUONG_HAM: usize = 1;

/// Tham số vùng hàm (mét / radian). Mặc định = số của kế hoạch MAT-5.7.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoHam {
    /// Khe răng cửa mục tiêu khi jawOpen = 1 (đo theo phương đứng giữa mép răng cửa trên và dưới).
    pub khe_muc_tieu: f32,
    /// Góc há khi nhân vật không có lưới răng (không đo được khe).
    pub goc_du_phong: f32,
    /// jawForward: quãng dời ra trước.
    pub dua_truoc: f32,
    /// jawLeft/Right: góc xoay ngang.
    pub goc_ngang: f32,
    /// Bản lề (lồi cầu, quy tắc Weinberg): từ gốc tai đi về khoé mắt ngoài một phần `bl_truoc` quãng, rồi xuống
    /// `bl_xuong` × quãng đó (11 mm và 5 mm trên quãng tai–khoé mắt ~85 mm của người trưởng thành).
    pub bl_truoc: f32,
    pub bl_xuong: f32,
    /// Dải mặt trước để tìm mép răng cửa: phần chiều sâu (z) và phần nửa bề ngang (|x|) của khối răng.
    pub dai_sau: f32,
    pub dai_ngang: f32,
    /// Mặt nạ da (chặn trọng số rigify lan ra gáy sau tai và lên gò má / thái dương), độ dài = phần quãng
    /// tai–khoé mắt L: nhân 1 ở trước gốc tai, về 0 ở `mn_sau`·L sau gốc tai (z); nhân 1 dưới bản lề, về 0 ở
    /// `mn_tren`·L trên bản lề (y). Smoothstep.
    pub mn_sau: f32,
    pub mn_tren: f32,
    /// A (`ham_nhap`, người dùng duyệt 2026-12-12): trọng số theo hàm ở gốc lưỡi (1 = tắt, lưỡi cứng) và phần chiều dài lưỡi
    /// (tính từ gốc) được làm mềm.
    pub luoi_goc: f32,
    pub luoi_mem: f32,
    /// B (`ham_nhap`, người dùng duyệt 2026-12-12): độ hạ tách khớp cắn (m; 0 = tắt) và trọng số núm trượt đạt đủ độ hạ.
    pub ha_tach: f32,
    pub ha_tach_den: f32,
}

/// Mặt nạ da đã đổi ra toạ độ (m): z_truoc (1) → z_sau (0); y_duoi (1) → y_tren (0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatNaHam {
    pub z_truoc: f32,
    pub z_sau: f32,
    pub y_duoi: f32,
    pub y_tren: f32,
}

impl Default for ThamSoHam {
    fn default() -> Self {
        ThamSoHam {
            khe_muc_tieu: 0.5 * (KHE_KE_HOACH[0] + KHE_KE_HOACH[1]),
            goc_du_phong: 15f32.to_radians(),
            dua_truoc: 0.006,
            goc_ngang: 7f32.to_radians(),
            bl_truoc: 11.0 / 85.0,
            bl_xuong: 5.0 / 85.0,
            dai_sau: 0.15,
            dai_ngang: 0.15,
            mn_sau: 0.45,
            mn_tren: 0.25,
            luoi_goc: 0.0,
            luoi_mem: 1.0,
            ha_tach: 0.0048,
            ha_tach_den: 0.04,
        }
    }
}

/// Lưới cứng trong miệng đã phân loại (chỉ số đỉnh, tăng dần, không trùng).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangHam {
    /// Răng + lợi hàm dưới (theo hàm, cứng).
    pub duoi: Vec<u32>,
    /// Răng + lợi hàm trên (đứng yên theo sọ).
    pub tren: Vec<u32>,
    /// Lưỡi (theo hàm, cứng; vùng lưỡi MAT-5.8 cộng biến dạng riêng).
    pub luoi: Vec<u32>,
}

/// Mép răng cửa (điểm giữa mặt trước): trên = thấp nhất của dải trước hàm trên, dưới = cao nhất của hàm dưới.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MepRang {
    pub tren: Vec3,
    pub duoi: Vec3,
}

/// Kết quả dựng hình học hàm (dùng lại cho vùng môi / phối hợp).
#[derive(Clone, Debug, PartialEq)]
pub struct HinhHam {
    /// Bản lề giữa hai lồi cầu (đầu xương `ham`).
    pub ban_le: Vec3,
    /// Lồi cầu [L, R].
    pub loi_cau: [Vec3; 2],
    /// Góc há ở jawOpen = 1 (rad, ≤ `GOC_TOI_DA`).
    pub goc_mo: f32,
    /// Mép răng cửa ở lưới nghỉ (None = không có lưới răng).
    pub mep: Option<MepRang>,
    pub rang: RangHam,
    /// Trọng số theo hàm của từng đỉnh (0..1).
    pub w: Vec<f32>,
}
