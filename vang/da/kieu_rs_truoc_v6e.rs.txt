//! Interface công khai của bộ đo da + cổng (02_da.md mục 3). Mọi module đo dùng các kiểu ở đây.
//!
//! Chuyển từ Python: `do_da.VungKhop`, số đo của `_thu/soi_py/soi/khuyu.py::do` (V, r, lật, xuyên, nếp, lồi/lõm)
//! và `soi_do.lat_va_gian` (giãn/bẹp/cạnh).

use xuong_kieu::kieu::*;

pub use crate::cong::chay_cong;

/// Mọi chỉ số của MỘT vùng khớp ở MỘT tư thế (so với nghỉ). Lý tưởng: v_v0 = r_r0 = 1, số đếm = 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChiSo {
    /// Thể tích vùng / thể tích nghỉ (nắp quạt + phân kỳ).
    pub v_v0: f32,
    /// Bán kính lát nhỏ nhất / giá trị nghỉ (bắt "giấy gói kẹo").
    pub r_r0: f32,
    /// Số tam giác lật (pháp tuyến ngược pháp tuyến nghỉ đã xoay theo da).
    pub lat: u32,
    /// Số cặp tam giác tự xuyên THÊM so với lúc nghỉ.
    pub xuyen_them: u32,
    /// Số cạnh nhị diện > 60° mà lúc nghỉ < 30°.
    pub nep_moi: u32,
    /// Số tam giác có diện tích giãn > 2 lần.
    pub gian2: u32,
    /// Số tam giác có diện tích bẹp < 0,5 lần.
    pub bep05: u32,
    /// Tỉ lệ độ dài cạnh mới/nghỉ lớn nhất và nhỏ nhất.
    pub canh_max: f32,
    pub canh_min: f32,
    /// Đỉnh trong 7 cm quanh tâm khớp: xa tâm thêm nhiều nhất (mm, ≥ 0) / gần tâm thêm nhiều nhất (mm, ≤ 0).
    pub loi_mm: f32,
    pub lom_mm: f32,
}

/// Vùng quanh khớp ở ĐẦU xương `xuong` (vd cẳng tay → khuỷu). `tu`/`den`: bội số chiều dài xương ấy, âm = phía cha.
#[derive(Clone, Debug, PartialEq)]
pub struct VungKhop {
    pub xuong: usize,
    pub tu: f32,
    pub den: f32,
}

impl VungKhop {
    /// Mặc định như Python: [−0,4; 0,4].
    pub fn moi(xuong: usize) -> Self {
        VungKhop { xuong, tu: -0.4, den: 0.4 }
    }

    /// Vùng mặc định quanh xương mang tên VRM `t` của khung `k`; khung không gán `t` → None.
    pub fn tu_vrm(k: &BoKhung, t: TenVrm) -> Option<Self> {
        k.vrm_xuong(t).map(VungKhop::moi)
    }

    /// Như Python (nhận cả tên): tên xương trước, rồi tên VRM dạng chuỗi ("leftLowerArm"); lạ → None.
    pub fn tu_ten(k: &BoKhung, ten: &str) -> Option<Self> {
        k.vi_tri(ten).or_else(|| k.vrm(ten)).map(VungKhop::moi)
    }
}

/// Ngưỡng một ô (tư thế × cấp cổng). `None` = không xét chỉ số đó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nguong {
    pub v_min: Option<f32>,
    pub v_max: Option<f32>,
    pub r_min: Option<f32>,
    pub lat_max: Option<u32>,
    pub xuyen_max: Option<u32>,
    pub nep_max: Option<u32>,
    pub gian2_max: Option<u32>,
    pub bep05_max: Option<u32>,
    pub canh_max_max: Option<f32>,
    pub canh_min_min: Option<f32>,
    pub loi_max_mm: Option<f32>,
    pub lom_min_mm: Option<f32>,
}

/// Ngưỡng TOÀN CỤC của cổng (không theo vùng khớp) — 02_da.md bảng A dòng "mọi tư thế". `None` = không xét.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NguongChung {
    /// Lệch trái/phải lớn nhất ở các tư thế đối xứng (mm). Cổng P: 0,05.
    pub lech_trai_phai_mm: Option<f32>,
    /// |V/V0 − 1| toàn thân lớn nhất (bỏ thành phần liên thông < 2 % SỐ ĐỈNH — theo đỉnh, không theo thể tích;
    /// `the_tich_than::TI_LE_BO_MAC_DINH`). Cổng P: 0,02.
    pub the_tich_than: Option<f32>,
    /// Số xương mỗi đỉnh khi cắt da (`xuong_da::cat_k`). Cổng P: 4.
    pub cat_k: Option<usize>,
    /// Phần trọng số BỎ KHỎI HÀNG lớn nhất trên một đỉnh (0..1; kể cả phần được dồn sang họ hàng — nghĩa gốc
    /// bảng A, `cong::cat::w_bo_max`). Cổng P: 0,03.
    pub cat_k_w_max: Option<f32>,
    /// Lệch đỉnh lớn nhất do cắt k (mm). Cổng P: 1.
    pub cat_k_lech_mm: Option<f32>,
}

/// Kết quả đo cắt da còn k xương/đỉnh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaCatK {
    pub k: usize,
    /// Phần trọng số bỏ khỏi hàng lớn nhất trên một đỉnh (0..1, `cong::cat::w_bo_max`).
    pub w_cat_max: f32,
    /// Lệch đỉnh lớn nhất so với da không cắt, trên các tư thế chuẩn (mm).
    pub lech_mm: f32,
}

/// Kết quả TOÀN CỤC của cổng + ngưỡng đã dùng (trường `KetQuaCong::chung`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaChung {
    pub lech_trai_phai_mm: f32,
    pub the_tich_than: f32,
    pub cat_k: Option<KetQuaCatK>,
    pub nguong: NguongChung,
    /// Tên các chỉ số toàn cục trượt ngưỡng (rỗng = đạt).
    pub truot: Vec<String>,
}

/// Cấp cổng: N = không tệ hơn nền (chạy mỗi lần sửa), P = mức phim (đích cuối). Mặc định N.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CapCong {
    #[default]
    N,
    P,
}

/// Kết quả một tư thế chuẩn ở một vùng khớp.
#[derive(Clone, Debug, PartialEq)]
pub struct KetQuaTuThe {
    pub tu_the: String,
    /// Tên xương của vùng khớp.
    pub vung: String,
    pub chi_so: ChiSo,
    pub nguong: Nguong,
    /// Tên các chỉ số trượt ngưỡng (rỗng = đạt).
    pub truot: Vec<String>,
}

/// Kết quả chạy cổng trên cả bộ tư thế chuẩn. Có `Default` để dựng `KetQuaCong { cap, ..Default::default() }`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaCong {
    pub cap: CapCong,
    pub o: Vec<KetQuaTuThe>,
    /// Lệch trái/phải lớn nhất ở các tư thế đối xứng (mm).
    pub lech_trai_phai_mm: f32,
    /// |V/V0 − 1| toàn thân lớn nhất.
    pub the_tich_than: f32,
    pub dat: bool,
    /// Chỉ số toàn cục (lệch T/P, thể tích toàn thân, cắt k) + ngưỡng + phần trượt (DA-3.15).
    pub chung: KetQuaChung,
}

/// Một bộ đo (mỗi module đo có thể cài). `ma_tran_da` = `dong_hoc::ma_tran_da` của tư thế (lật cần phần xoay
/// trộn theo da); `dinh_moi` = lưới đã gắn da cùng tư thế. Bộ đo chỉ điền các trường của mình, còn lại mặc định.
pub trait DoDa {
    fn ten(&self) -> &'static str;
    fn do_da(&self, nv: &NhanVat, ma_tran_da: &[Mat4], dinh_moi: &[Vec3], vung: &VungKhop) -> ChiSo;
}
