//! Toàn bộ interface công khai của bộ vẽ: `use xuong_ve::kieu::*;`
//!
//! Bộ vẽ KHÔNG biết nhân vật là gì — chỉ biết lưới, vật liệu, đèn, nền, máy quay, đoạn thẳng.
//! Hệ trục glTF: đơn vị MÉT, **y lên**, vật nhìn về **+z**. Màu là RGB TUYẾN TÍNH 0..1 (trừ ảnh sRGB).
//! Kiểu vật liệu/đèn/nền ở `vat_lieu.rs` (cho file gọn); thân các hàm cấp crate nằm ở module riêng
//! (`cua_so`, `ngoai_man`, `chon`, `tiep_tuyen`, `gizmo`, `may_quay`) — ở đây chỉ `pub use`.

pub use xuong_kieu::kieu::{AnhRgba8, Mat4, Quat, Vec2, Vec3};

pub use crate::vat_lieu::{ANH_SOI, Den, Nen, VatLieu, VatVe, VlDa, VlMat, VlToc, VlVai};

pub use crate::chon::{doan_gan_nhat, tia, tia_tam_giac};
pub use crate::cua_so::chay;
pub use crate::gizmo::keo_vong;
pub use crate::may_quay::MayQuay;
pub use crate::ngoai_man::ve_ngoai;
pub use crate::shader_nong::{nguon_nhung, NguonShader, SHADER_NONG};
pub use crate::tiep_tuyen::tiep_tuyen;

/// Mã lưới do `BoVe::tai_luoi` cấp (bắt đầu từ 1; 0 = chưa có).
pub type IdLuoi = u32;
/// Mã ảnh do `BoVe::tai_anh` cấp (bắt đầu từ 1; 0 = chưa có).
pub type IdAnh = u32;

/// Một lưới tam giác để vẽ. Bất biến: `phap.len() == vi_tri.len()`; `uv` (nếu có) cùng độ dài;
/// mọi chỉ số trong `tam` < `vi_tri.len()`; pháp tuyến đơn vị; tam giác ngược chiều kim đồng hồ nhìn từ phía pháp tuyến.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiVe {
    /// Vị trí đỉnh (m).
    pub vi_tri: Vec<Vec3>,
    /// Pháp tuyến đỉnh, đơn vị, hướng ra ngoài.
    pub phap: Vec<Vec3>,
    /// Toạ độ ảnh (glTF: gốc trên trái, v đi xuống). None = không có ảnh / không tính tiếp tuyến.
    pub uv: Option<Vec<Vec2>>,
    pub tam: Vec<[u32; 3]>,
    /// true = đỉnh đổi mỗi khung (ứng dụng gọi `BoVe::ghi_dinh`) → bộ vẽ cấp bộ đệm loại ghi thường xuyên.
    pub dong: bool,
}

/// Lệnh đặt máy quay do ứng dụng phát ra (như crate cũ).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LenhCam {
    Truoc,
    Ben,
    Sau,
    VuaKhung,
    /// Nhìn thẳng từ trước, vừa khít phần đầu (ước ~13 % chiều cao hộp, từ đỉnh xuống).
    CanMat,
    /// Như `CanMat` nhưng rộng hơn (~22 %): cả tóc.
    CanDau,
    /// Vừa khung giữ hướng nhìn, CHỈ khi người dùng chưa tự xoay / kéo / cuộn máy (`MayQuay::tu_chinh`); không đổi cờ.
    TuVua,
    /// Chỉ hạ cờ `tu_chinh` (mở dự án / đổi nhân vật); không đổi máy.
    BoTuChinh,
}

/// Một đoạn thẳng vẽ đè lên cảnh (xương, trục…): đầu (m), cuối (m), màu RGB 0..1.
pub type Doan = (Vec3, Vec3, [f32; 3]);

/// Thứ ứng dụng đưa cho bộ vẽ mỗi khung. Mượn dữ liệu của ứng dụng trong MỘT khung.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Canh<'a> {
    pub vat: &'a [VatVe],
    pub den: &'a [Den],
    /// Độ mạnh ánh sáng môi trường (ảnh 360° phòng chụp, `den::SH9`; 1 = độ rọi trung bình 1) thay ánh trời theo nền.
    /// 0 (mặc định) = tắt. > 0 → đi kiểu mới kể cả khi `den` rỗng (cảnh chỉ có ánh môi trường, không đèn, không bóng).
    pub moi_truong: f32,
    pub nen: Nen,
    /// Vẽ sàn ở y = hop.0.y (kèm bóng tiếp xúc).
    pub san: bool,
    pub doan: &'a [Doan],
    /// Ma trận đặt gizmo xoay (cột W = tâm, 3 cột đầu = 3 trục, độ dài = bán kính vòng); None = không vẽ.
    pub gizmo: Option<Mat4>,
    pub khung_day: bool,
    pub lenh_cam: Option<LenhCam>,
    /// Hộp bao (nhỏ nhất, lớn nhất) của cảnh, m — để đặt máy quay, sàn, bản đồ bóng.
    pub hop: (Vec3, Vec3),
    /// Cỡ người k: vẽ như cả cảnh được phóng k lần quanh gốc toạ độ (máy quay và ô sàn chia k). ≤ 0 = chưa đặt = 1.
    pub co_nguoi: f32,
}

impl Canh<'_> {
    pub fn co(&self) -> f32 {
        if self.co_nguoi > 0.0 { self.co_nguoi } else { 1.0 }
    }
}

/// Tia trong thế giới (m). `huong` đơn vị.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tia {
    pub goc: Vec3,
    pub huong: Vec3,
}

/// Nút chuột.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NutChuot {
    Trai,
    Phai,
    Giua,
}

/// Pha của một lần bấm: nhấn xuống, kéo (đang giữ nút), thả.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoaiChuot {
    Nhan,
    Keo,
    Tha,
}

/// Sự kiện chuột trong vùng 3D, kèm máy quay + vùng nhìn để ứng dụng gọi được `doan_gan_nhat`/`keo_vong`.
#[derive(Clone, Debug, PartialEq)]
pub struct SuKienChuot {
    pub loai: LoaiChuot,
    pub nut: NutChuot,
    /// Toạ độ con trỏ (px vật lý, gốc trên trái cửa sổ).
    pub px: Vec2,
    /// Vùng 3D [x, y, rộng, cao] px (đã trừ bảng).
    pub vung: [u32; 4],
    /// Máy quay lúc xảy ra sự kiện.
    pub may: MayQuay,
}

/// Bộ vẽ nhìn từ phía ứng dụng. Cài 2 lần: trong cửa sổ và ngoài màn hình (cùng mã).
/// Id lạ / độ dài sai → bộ vẽ bỏ qua lời gọi (không panic).
pub trait BoVe {
    /// Tải lưới lên GPU, cấp id mới.
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi;
    /// Ghi đè đỉnh [dau, dau + vi_tri.len()) của lưới `id` (chỉ đoạn đổi). Cần `phap.len() == vi_tri.len()`.
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]);
    /// Tải ảnh (kèm mipmap), cấp id mới.
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh;
    /// Như `tai_anh` nhưng các mức mipmap 1.. (`nho`, xem `kho_anh::cac_muc_nho`) đã tính sẵn ở luồng khác, nên
    /// luồng gọi chỉ còn ghi lên card. Mặc định: bỏ `nho`, tính lại.
    fn tai_anh_san(&mut self, a: &AnhRgba8, _nho: &[AnhRgba8]) -> IdAnh {
        self.tai_anh(a)
    }
    /// Đăng ký lưới mà bên ngoài giữ bộ đệm đỉnh trên GPU (gắn da GPU, XEM-8.3): bộ vẽ vẽ thẳng, không chép về CPU.
    /// Mặc định None = bộ vẽ không hỗ trợ.
    fn tai_luoi_gpu(&mut self, _l: &crate::kho_luoi::LuoiGpuNgoai) -> Option<IdLuoi> {
        None
    }
    /// Bỏ lưới, giải phóng bộ đệm.
    fn bo(&mut self, id: IdLuoi);
    /// Bỏ ảnh.
    fn bo_anh(&mut self, id: IdAnh);
    /// Dựng lại mọi ống vẽ bị ảnh hưởng bằng `nguon` (tệp vắng thì dùng bản nhúng). Gọi ở luồng chính.
    /// Ok(true): đã thay ống. Ok(false): lần dựng đầu chưa xong, chưa làm gì, gọi lại sau.
    /// Err(dòng lỗi): nguồn hỏng; GIỮ NGUYÊN toàn bộ ống cũ.
    fn dung_lai_shader(&mut self, _nguon: &NguonShader) -> Result<bool, String> {
        Ok(true)
    }
}

/// Ứng dụng nhìn từ phía bộ vẽ. Mỗi khung bộ vẽ gọi `giao_dien` rồi `khung` rồi vẽ `Canh`.
pub trait UngDung {
    /// Vẽ bảng điều khiển egui.
    fn giao_dien(&mut self, ctx: &egui::Context);
    /// Tiến thời gian `dt` giây, tải/ghi lưới qua `bv`, trả cảnh cần vẽ (mượn dữ liệu của ứng dụng).
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_>;
    fn tieu_de(&self) -> String;
    /// Biểu tượng cửa sổ: (RGBA thô không nhân trước alpha, rộng, cao). Mặc định không có.
    fn bieu_tuong(&self) -> Option<(Vec<u8>, u32, u32)> {
        None
    }
    /// Chuột trong vùng 3D (`t` = tia qua con trỏ). Trả true = ứng dụng đã dùng sự kiện, máy quay bỏ qua.
    fn chuot(&mut self, _t: Tia, _su_kien: SuKienChuot) -> bool {
        false
    }
}
