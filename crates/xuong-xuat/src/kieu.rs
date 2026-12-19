//! Interface công khai của `xuong-xuat` (07 mục 3). Miền khác chỉ cần `use xuong_xuat::kieu::*;`.
//!
//! - Dữ liệu vào đã ở hệ glTF (mét, y lên, mặt +z) → bộ xuất KHÔNG đổi trục (khác `_glb_dem.doi_truc` của Python).
//! - Kiểu lõi (`NhanVat`, `ChuyenDong`, `MoTaVatLieu`, `Anh`, `BieuCamXuong`…) lấy từ `xuong_kieu::kieu`.
//! - Kiểu thuần dữ liệu của VRM ở `kieu_vrm` (đặt ở đây để `xuong-vrm` dùng mà không vòng phụ thuộc).
//! - Kiểu trung gian giữa các module (cây nút, da K, hoạt ảnh…) ở `kieu_phan`.

use std::fmt;
use xuong_kieu::kieu::{Anh, BieuCamXuong, ChuyenDong, Da, LoiKieu, MoTaVatLieu, NhanVat, Vec2, Vec3};

pub use crate::kieu_phan::*;
pub use crate::kieu_vrm::*;

/// Mọi thứ một lần xuất cần. Bộ "glb" bỏ qua `vrm`/`bieu_cam`; "vrm" và "web" dùng chúng.
#[derive(Clone, Copy)]
pub struct GoiXuat<'a> {
    /// Tên nút lưới / mesh (như tham số `ten` của `ghi_glb`).
    pub ten: &'a str,
    pub nhan_vat: &'a NhanVat,
    /// Mỗi chuyển động thành một animation glTF (rỗng = chỉ tư thế nghỉ).
    pub chuyen_dong: &'a [ChuyenDong],
    /// Rỗng = một vật liệu mặc định "da" (0.80, 0.62, 0.52, 1) — `vat_lieu::mac_dinh`.
    pub vat_lieu: &'a [MoTaVatLieu],
    /// Ảnh mà `MoTaVatLieu::anh_*` trỏ tới (byte PNG/JPEG sẵn hoặc RGBA8 thô).
    pub anh: &'a [Anh],
    pub vrm: Option<&'a ThemVrm>,
    pub bieu_cam: Option<&'a dyn BieuCamXuong>,
}

/// Một lưới phụ (áo hoặc tóc) ở tư thế NGHỈ của thân, hệ glTF; da theo xương của KHUNG THÂN.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiPhu {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    /// Chỉ số CỤC BỘ (0..dinh.len()), ngược chiều kim đồng hồ nhìn từ ngoài.
    pub tam: Vec<[u32; 3]>,
    pub uv: Option<Vec<Vec2>>,
    /// CSR, số đỉnh = dinh.len(), chỉ số xương < nv.khung.so_xuong(), mỗi hàng Σw = 1 (hàng rỗng = LỖI).
    pub da: Da,
    /// Vật liệu riêng của lưới này; anh_* (nếu có) trỏ vào GoiXuat::anh.
    pub vat_lieu: MoTaVatLieu,
}

/// Cách ghi nút gạt hình dáng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CachGhiHinh {
    /// Accessor sparse (mặc định, nhỏ).
    #[default]
    Thua,
    /// Mảng đặc N×3 như Python (Python `doc_glb` đọc được).
    Dac,
    /// Bỏ nút gạt và kênh weights (= `hinh=False` của Python).
    Bo,
}

/// Bảng tên xương ghi vào nút.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BangTen {
    /// Giữ tên xương của bộ khung.
    #[default]
    Vrm,
    /// Xương có tên VRM đổi sang tên Unity Humanoid (`doi_ten`).
    Unity,
}

/// Tuỳ chọn xuất. `Default` = K đủ dùng, nút gạt thưa, tên VRM, ảnh ≤ 4096 cạnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TuyChonXuat {
    /// Số xương mỗi đỉnh: 0 = đủ dùng (không cắt), còn lại bội 4 trong 4..64.
    pub so_xuong_moi_dinh: u8,
    pub hinh: CachGhiHinh,
    pub bang_ten: BangTen,
    /// Cạnh ảnh lớn nhất (điểm ảnh); ảnh lớn hơn bị thu nhỏ.
    pub anh_canh_toi_da: u32,
}

impl Default for TuyChonXuat {
    fn default() -> Self {
        TuyChonXuat { so_xuong_moi_dinh: 0, hinh: CachGhiHinh::Thua, bang_ten: BangTen::Vrm, anh_canh_toi_da: 4096 }
    }
}

/// Kiểu thành phần của JOINTS_n: > 255 xương → U16 ("ushort"), còn lại U8 ("ubyte").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KieuKhop {
    #[default]
    U8,
    U16,
}

/// Thống kê một animation — như dict `hoat_anh[i]` của Python.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThongKeHoatAnh {
    pub ten: String,
    pub so_khung: u32,
    pub kenh_xoay: u32,
    pub kenh_tinh_tien: u32,
    /// 0 hoặc 1 (một kênh weights cho cả lưới).
    pub kenh_hinh: u32,
    /// Tên nút gạt trong chuyển động mà lưới không có.
    pub hinh_bo_qua: Vec<String>,
}

/// Thống kê một lần xuất — như dict trả về của `ghi_glb` (bỏ_qua = `vrm_bo_qua`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThongKeXuat {
    pub so_nut: u32,
    pub so_xuong: u32,
    pub so_dinh: u32,
    pub so_tam: u32,
    pub so_hinh: u32,
    pub so_hoat_anh: u32,
    /// Tổng số khung mọi animation.
    pub so_khung: u32,
    pub hoat_anh: Vec<ThongKeHoatAnh>,
    /// Cỡ tệp (byte).
    pub co_tep: u64,
    /// Phần trọng số bị cắt lớn nhất trên một đỉnh (0..1).
    pub trong_so_cat_lon_nhat: f32,
    pub kieu_khop: KieuKhop,
    pub bo_qua: Vec<String>,
    pub mili_giay: f64,
}

/// Kết quả: byte tệp (người gọi tự ghi đĩa), thống kê, cảnh báo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaXuat {
    pub byte: Vec<u8>,
    pub thong_ke: ThongKeXuat,
    pub canh_bao: Vec<String>,
}

/// Lỗi xuất.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiXuat {
    DauVaoSai(String),
    /// Thiếu các xương VRM bắt buộc (tên VRM).
    ThieuXuongVrm(Vec<String>),
    QuaGioiHan(String),
    /// Lỗi từ tầng ghi/đọc GLB (`xuong-glb`).
    Glb(String),
    /// Thân hàm chưa viết; mang mã mục checklist.
    ChuaLam(&'static str),
    /// Nhân vật CÓ xương phụ nhưng thiếu ghi luật xương phụ (`ghi_chu["xuong_phu"]`): xuất VRM sẽ gãy bậc vai/khuỷu.
    ThieuGhiXuongPhu { so: usize, mau: Vec<String> },
    /// Ghi luật xương phụ có nhưng hỏng / không khớp khung (thông báo của `xuong_phu`).
    GhiXuongPhuHong(String),
}

impl fmt::Display for LoiXuat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiXuat::DauVaoSai(s) => write!(f, "đầu vào sai: {s}"),
            LoiXuat::ThieuXuongVrm(v) => write!(f, "thiếu xương VRM bắt buộc: {}", v.join(", ")),
            LoiXuat::QuaGioiHan(s) => write!(f, "vượt giới hạn: {s}"),
            LoiXuat::Glb(s) => write!(f, "lỗi GLB: {s}"),
            LoiXuat::ChuaLam(id) => write!(f, "chưa làm (mục {id})"),
            LoiXuat::ThieuGhiXuongPhu { so, mau } => write!(
                f,
                "nhân vật có {so} xương phụ (vd {}) nhưng thiếu ghi luật xương phụ ghi_chu[\"xuong_phu\"]: xuất VRM sẽ dời cứng \
                 xương phụ theo tổ tiên và gãy bậc thang ở vai/khuỷu (~52 mm). Cách khắc phục: truyền ghi luật xương phụ \
                 (ghi_chu[\"xuong_phu\"] do xuong_phu::chuoi::them_chuoi tạo) vào NhanVat của gói xuất",
                mau.join(", ")
            ),
            LoiXuat::GhiXuongPhuHong(s) => write!(
                f,
                "ghi luật xương phụ ghi_chu[\"xuong_phu\"] hỏng hoặc không khớp khung (không được dời cứng thay thế): {s}"
            ),
        }
    }
}

impl std::error::Error for LoiXuat {}

impl From<LoiKieu> for LoiXuat {
    fn from(e: LoiKieu) -> Self {
        LoiXuat::DauVaoSai(e.to_string())
    }
}

/// Một định dạng xuất. Hàm thuần: không ghi đĩa; người gọi tự ghi `KetQuaXuat::byte`. Object-safe.
pub trait BoXuat: Send + Sync {
    /// "glb" | "vrm" | "web" — duy nhất trong `KhoBoXuat`.
    fn ten(&self) -> &'static str;
    /// Đuôi tệp không dấu chấm: "glb" | "vrm".
    fn duoi(&self) -> &'static str;
    fn xuat(&self, goi: &GoiXuat, tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat>;
}
