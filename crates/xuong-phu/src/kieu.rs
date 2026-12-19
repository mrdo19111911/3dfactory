//! Interface công khai của crate `xuong-phu` (02_da.md mục 3, tên kiểu theo lõi: Khung → `BoKhung`,
//! NhanVatKhung → `NhanVat`, DaCsr → `Da`). Hệ glTF (mét, y lên, mặt +z), f32 ở interface.
//!
//! Quy ước như Python (`bo_xuong/phu.py`): `them` trả nhân vật MỚI, không sửa đầu vào, giữ nguyên lưới nghỉ (chỉ
//! chia lại trọng số, Σw mỗi đỉnh vẫn = 1); xương phụ nối vào CUỐI danh sách nên chỉ số xương cũ không đổi.
//! Luật đã áp (`GhiPhu`) được ghi dạng văn bản vào `NhanVat.ghi_chu[KHOA_GHI_CHU]` (xem `ghi_chu.rs`).

use std::collections::BTreeMap;
use std::fmt;

use xuong_kieu::kieu::{BoKhung, ChuyenDong, LoiKieu, Mat4, NhanVat, TuThe};

/// Khoá trong `NhanVat.ghi_chu` chứa danh sách `GhiPhu` (như `khung.meta["phu"]` của Python).
pub const KHOA_GHI_CHU: &str = "xuong_phu";

/// Một loại xương phụ: "xoan" | "ban_le" | "khop_cau" | "ngon".
pub trait XuongPhu {
    /// Tên loại (cũng là `GhiPhu::loai` của các ghi nó sinh ra).
    fn loai(&self) -> &'static str;
    /// Luật mặc định suy từ tên VRM của khung (không dùng tên riêng của model nào).
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu>;
    /// Thêm xương phụ theo `luat`; trả nhân vật mới + ghi của từng luật đã áp.
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu>;
    /// Như `them` nhưng KHÔNG cắt `k_toi_da` — chuỗi dùng cho bước mà Python không cắt (bản lề khi khớp cầu theo
    /// sau: `them_sua_khop(khop_cau=True)` chỉ cắt sau khớp cầu). Mặc định = `them`.
    fn them_khong_cat(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        self.them(nv, luat)
    }
    /// Ghi xoay/dời các xương phụ của `ghi` vào `tt` (1 khung). `tt` là tư thế của bộ xương ĐÃ có xương phụ.
    /// Lỗi khi ghi hỏng: thiếu xương tên `ghi.ten`, `bang_k` sai kích thước… (`LoiPhu::GhiHong` / `KhongCoXuong`).
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu>;
}

/// Luật thêm xương phụ (như `LuatXoan` / `LuatSua` của `_phu_luat.py`).
/// - "xoan": xương xoắn dọc `tren`; `duoi` = xương kế (vd bàn tay) mà góc vặn được rải ngược lên `tren`;
///   `duoi = None` = vặn ngược từ gốc chi (da sát vai/háng không xoay theo).
/// - "ban_le" / "khop_cau" / "ngon": khớp giữa `tren` và `duoi` (bắt buộc có `duoi`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuatPhu {
    pub loai: String,
    pub tren: String,
    pub duoi: Option<String>,
}

/// Luật đã áp của một khớp — đủ để `tinh`/`nuong` chạy mà không cần biết luật gốc. Đối chiếu Python
/// (`khung.meta["phu"]`): mục "xoan" {tren, nguon, ten, he_so}: `nguon` = `duoi` nếu có, không thì `tren`;
/// mục "sua" {tren, duoi, ten, phan, ban_kinh, rong, kieu, hinh, bang_k}: `phan` → `he_so`, `kieu` "cau" →
/// `loai = "khop_cau"` (không có → "ban_le"; đốt ngón → "ngon").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhiPhu {
    pub loai: String,
    pub tren: String,
    pub duoi: Option<String>,
    /// Tên các xương phụ đã thêm (theo thứ tự; sửa khớp: vòng 1 múi 1..4, vòng 2 …).
    pub ten: Vec<String>,
    /// Xoắn: hệ số rải góc h của từng xương. Sửa khớp: phần góc gập f của từng xương (`phan`, vòng k: k/(n+1)).
    pub he_so: Vec<f32>,
    /// Bán kính chi đo trên da quanh khớp (mét) — `ban_kinh`.
    pub ban_kinh: f32,
    /// Nửa bề rộng dải gập h = RONG·r (mét) — `rong`; 0 = không có (xoắn).
    pub rong: f32,
    /// (α mỏm, β phồng đều, γ phía nếp) — `hinh`; None = mặc định theo loại (`ban_le_tinh::HINH_DAY`).
    pub hinh: Option<[f64; 3]>,
    /// Bảng K(φ, ψ) đo trên da lúc thêm xương (`can::can_bang`) — `bang_k`; None = luật cũ (`K_CU`).
    pub bang_k: Option<BangK>,
    /// LỖI THỜI (luật dời cũ trước bảng K, chỉ còn để so sánh / đọc tệp cũ): hệ số đẩy ngoài / trong khi gập.
    /// Ghi mới để 0; dùng `bang_k`.
    pub k_ngoai: f32,
    /// LỖI THỜI, xem `k_ngoai`.
    pub k_trong: f32,
    /// Trường mở rộng dạng chuỗi (khoá/giá trị) cho thứ chưa có kiểu; KHÔNG dùng cho số đã có trường riêng.
    pub bo_sung: BTreeMap<String, String>,
}

/// Bảng K(φ, ψ) phẳng theo hàng: `k[i·so_psi + j]` ứng với φ = `PHI_BANG[i]`, ψ = j·2π/so_psi
/// (`_phu_nuong.PHI_BANG` × `SO_PSI`, chuẩn 7 × 8). Hàng φ = 0 luôn = 0. f64 như Python (đã làm tròn 5 số lẻ).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangK {
    pub so_phi: usize,
    pub so_psi: usize,
    pub k: Vec<f64>,
}

impl BangK {
    /// Dựng bảng, kiểm kích thước (`k.len() == so_phi · so_psi`, so_phi ≥ 2, so_psi ≥ 1).
    pub fn moi(so_phi: usize, so_psi: usize, k: Vec<f64>) -> Result<Self, LoiPhu> {
        let b = BangK { so_phi, so_psi, k };
        b.kiem()?;
        Ok(b)
    }
    /// Bảng toàn 0 cỡ chuẩn (khớp không có vùng trộn — như Python).
    pub fn khong() -> Self {
        let (p, s) = (crate::ban_le_tinh::PHI_BANG_DO.len(), crate::ban_le_tinh::SO_PSI);
        BangK { so_phi: p, so_psi: s, k: vec![0.0; p * s] }
    }
    /// Lỗi `GhiHong` nếu sai kích thước.
    pub fn kiem(&self) -> Result<(), LoiPhu> {
        if self.so_phi < 2 || self.so_psi < 1 || self.k.len() != self.so_phi * self.so_psi {
            return Err(LoiPhu::GhiHong(format!("bang_k {}×{} có {} số", self.so_phi, self.so_psi, self.k.len())));
        }
        Ok(())
    }
    /// Ô (i φ, j ψ).
    pub fn o(&self, i: usize, j: usize) -> f64 {
        self.k[i * self.so_psi + j]
    }
}

/// Lỗi của miền xương phụ; thông báo tiếng Việt.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiPhu {
    /// Không có xương tên này trong khung.
    KhongCoXuong(String),
    /// Xương đã có xương phụ cùng loại (vd đã có xương xoắn).
    DaCoXuongPhu(String),
    /// Hai luật cùng một xương.
    LuatTrung(String),
    /// `duoi` không phải con trực tiếp của `tren`.
    KhongPhaiCon { tren: String, duoi: String },
    /// Nhân vật không có da (không gắn xương).
    ThieuDa,
    /// Chuỗi `GhiPhu` trong `ghi_chu` hỏng (mô tả chỗ hỏng).
    GhiHong(String),
    /// Lỗi từ lõi kiểu (dựng khung…).
    Kieu(LoiKieu),
    Khac(String),
}

impl fmt::Display for LoiPhu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiPhu::KhongCoXuong(t) => write!(f, "không có xương '{t}'"),
            LoiPhu::DaCoXuongPhu(t) => write!(f, "xương '{t}' đã có xương phụ loại này"),
            LoiPhu::LuatTrung(t) => write!(f, "xương '{t}' có hơn một luật"),
            LoiPhu::KhongPhaiCon { tren, duoi } => write!(f, "'{duoi}' không phải con trực tiếp của '{tren}'"),
            LoiPhu::ThieuDa => write!(f, "nhân vật không có da (không gắn xương)"),
            LoiPhu::GhiHong(m) => write!(f, "ghi xương phụ hỏng: {m}"),
            LoiPhu::Kieu(e) => write!(f, "lõi kiểu: {e}"),
            LoiPhu::Khac(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for LoiPhu {}

impl From<LoiKieu> for LoiPhu {
    fn from(e: LoiKieu) -> Self {
        LoiPhu::Kieu(e)
    }
}

/// Da dạng bộ ba (đỉnh, xương, trọng số) — các ô khác 0 của ma trận N × B (như `_phu_da.da_bo_ba`).
/// Tính bằng f64 bên trong; ép f32 khi về `Da`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoBa {
    pub hang: Vec<u32>,
    pub cot: Vec<u32>,
    pub gt: Vec<f64>,
}

/// 4 múi quanh trục xương `duoi` (±X, ±Z của nó) — kết quả `trong_so::mui` (như `_phu_da.mui`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mui {
    /// Ma trận nghỉ 4 múi: gốc ở đầu xương, Y chĩa ra ngoài, Z dọc trục.
    pub nghi: Vec<Mat4>,
    /// Trọng số múi theo đỉnh (N × 4, tổng mỗi hàng = 1), theo cos² góc lệch quanh trục. f64 như Python.
    pub w: Vec<[f64; 4]>,
    /// Khoảng cách đỉnh – trục (N,), mét. f64 như Python.
    pub r: Vec<f64>,
}

/// Thêm lần lượt mọi loại trong `ds` (mỗi loại dùng luật mặc định của nó) — thứ tự nên là
/// xoắn → bản lề → khớp cầu → ngón (`chuoi::THU_TU`). Ghi mọi `GhiPhu` vào `ghi_chu[KHOA_GHI_CHU]`.
pub fn them_tat_ca(nv: &NhanVat, ds: &[Box<dyn XuongPhu>]) -> Result<NhanVat, LoiPhu> {
    crate::chuoi::them_chuoi(nv, ds)
}

/// Nướng xương phụ vào chuyển động: `cd_goc` viết cho bộ xương GỐC (các xương đầu của `nv_phu`) → chuyển động
/// cho `nv_phu` (đủ mọi xương phụ), đúng quy ước `ChuyenDong` (độ lệch cục bộ so với nghỉ).
pub fn nuong(nv_phu: &NhanVat, cd_goc: &ChuyenDong) -> ChuyenDong {
    crate::chuoi::nuong_chuoi(nv_phu, cd_goc)
}
