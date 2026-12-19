//! Cửa vào DUY NHẤT của nền chuyển động: `use xuong_dong::kieu::*;`
//!
//! - Hệ glTF: mét, y lên, mặt +z, +x = trái nhân vật, sàn y = 0 (`huong::{TRUOC, TRAI, LEN, SAN}`).
//! - Tính toán NỘI BỘ DONG bằng f64 (`V3`, `M3`, `M4`, `Q` = glam DVec3/DMat3/DMat4/DQuat). Kiểu lõi
//!   (`BoKhung`, `ChuyenDong`, `TuThe`) là f32 — đổi ở biên bằng `huong::{sang_d, sang_f, q_sang_d, q_sang_f, m4_sang_d}`.
//! - Mọi động tác KHÔNG dựa vào roll của xương: viết xoay theo hướng thế giới rồi đổi về cục bộ (`xoay_tg`).
//! - Xương được tra qua `TenVrm` (`tra_xuong::chi_so`), không ghi cứng tên xương nguồn.

use std::collections::BTreeMap;
use std::fmt;

pub use xuong_kieu::kieu::{Ben, BoKhung, ChuyenDong, TenVrm, Trs, TuThe};

/// Véc-tơ 3 chiều f64 (nội bộ DONG).
pub type V3 = glam::DVec3;
/// Ma trận xoay 3×3 f64 (nội bộ DONG).
pub type M3 = glam::DMat3;
/// Ma trận 4×4 f64 (nội bộ DONG).
pub type M4 = glam::DMat4;
/// Quaternion f64 (x, y, z, w); `a * b` = xoay b trước rồi a.
pub type Q = glam::DQuat;

/// Mô tả một tham số động tác (GD sinh thanh trượt từ đây).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoTaThamSo {
    pub ten: &'static str,
    pub nho: f64,
    pub lon: f64,
    pub mac_dinh: f64,
    pub don_vi: &'static str,
}

/// Giá trị tham số truyền cho `BoSinhDongTac::sinh`; thiếu khoá → dùng mặc định trong `MoTaThamSo`.
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSo {
    pub fps: f64,
    pub gia_tri: BTreeMap<&'static str, f64>,
}

impl ThamSo {
    /// Tham số rỗng (mọi giá trị lấy mặc định) với `fps` cho trước.
    pub fn moi(fps: f64) -> Self {
        ThamSo { fps, gia_tri: BTreeMap::new() }
    }

    /// Đặt một giá trị (kiểu builder).
    pub fn dat(mut self, ten: &'static str, gia_tri: f64) -> Self {
        self.gia_tri.insert(ten, gia_tri);
        self
    }

    /// Giá trị của tham số `m`: có khoá thì lấy, không thì `m.mac_dinh`.
    pub fn lay(&self, m: &MoTaThamSo) -> f64 {
        self.gia_tri.get(m.ten).copied().unwrap_or(m.mac_dinh)
    }

    /// Giá trị theo tên trong danh sách mô tả `ds`; tên không có trong `ds` → `ThamSoSai`.
    pub fn lay_ten(&self, ds: &[MoTaThamSo], ten: &str) -> Result<f64, LoiDong> {
        ds.iter()
            .find(|m| m.ten == ten)
            .map(|m| self.lay(m))
            .ok_or_else(|| LoiDong::ThamSoSai(format!("không có tham số '{ten}'")))
    }

    /// Kiểm: fps > 0, mọi khoá có trong `ds`, mọi giá trị hữu hạn và nằm trong [nho, lon].
    pub fn kiem(&self, ds: &[MoTaThamSo]) -> Result<(), LoiDong> {
        if !(self.fps.is_finite() && self.fps > 0.0) {
            return Err(LoiDong::ThamSoSai(format!("fps = {} phải dương", self.fps)));
        }
        for (ten, v) in &self.gia_tri {
            let m = ds
                .iter()
                .find(|m| m.ten == *ten)
                .ok_or_else(|| LoiDong::ThamSoSai(format!("tham số lạ '{ten}'")))?;
            if !v.is_finite() || *v < m.nho || *v > m.lon {
                return Err(LoiDong::ThamSoSai(format!("{ten} = {v} ngoài [{}, {}]", m.nho, m.lon)));
            }
        }
        Ok(())
    }
}

/// Tên điểm tì của đế chân dùng trong `KhoangCham::diem`.
pub const DIEM_GOT: &str = "got";
pub const DIEM_DE: &str = "de";
pub const DIEM_DAU_NGON: &str = "dau_ngon";

/// Khoảng khung [tu, den] (tính cả hai đầu) mà điểm tì `diem` của chân `ben` chạm sàn.
#[derive(Clone, Debug, PartialEq)]
pub struct KhoangCham {
    pub ben: Ben,
    /// `DIEM_GOT` | `DIEM_DE` | `DIEM_DAU_NGON`.
    pub diem: &'static str,
    pub tu: usize,
    pub den: usize,
}

/// Kết quả của một bộ sinh động tác.
#[derive(Clone, Debug, PartialEq)]
pub struct DongTacRa {
    pub cd: ChuyenDong,
    pub cham: Vec<KhoangCham>,
    /// Mốc thời gian có tên (tên, giây), ví dụ ("cham_ghe", 1.2).
    pub moc: Vec<(String, f64)>,
}

/// Một điểm tì của đế chân lúc nghỉ: xương mang điểm + toạ độ thế giới (nằm trên sàn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiemDe {
    pub xuong: usize,
    pub vi_tri: V3,
}

/// Các điểm tì của một bàn chân (như `diem_de` Python): gót, đế (dưới khớp ngón), đầu ngón (chỉ khi có Toes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoDiemDe {
    pub got: DiemDe,
    pub de: DiemDe,
    pub dau_ngon: Option<DiemDe>,
}

/// Giới hạn giải phẫu của một xương (ĐỘ), đo trên độ lệch cục bộ tách swing–twist theo trục suy từ khung:
/// `xoan` quanh trục dọc xương, `gap` quanh trục bản lề/gập, `dang` quanh trục còn lại.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GioiHanKhop {
    pub ten: TenVrm,
    pub xoan: (f64, f64),
    pub gap: (f64, f64),
    pub dang: (f64, f64),
}

/// Một lần vượt giới hạn: xương, khung, số độ vượt (> 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VuotGioiHan {
    pub xuong: usize,
    pub khung: usize,
    pub do_vuot: f64,
}

/// Lỗi của miền chuyển động.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiDong {
    /// Bộ khung thiếu các xương VRM bắt buộc này.
    ThieuXuong(Vec<TenVrm>),
    ThamSoSai(String),
    NgoaiTam(String),
    /// BVH hỏng ở dòng `dong` (đếm từ 1).
    BvhHong { dong: usize, ly_do: String },
}

impl fmt::Display for LoiDong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiDong::ThieuXuong(ds) => {
                let ten: Vec<&str> = ds.iter().map(|t| t.ten()).collect();
                write!(f, "bộ khung thiếu xương VRM: {}", ten.join(", "))
            }
            LoiDong::ThamSoSai(s) => write!(f, "tham số sai: {s}"),
            LoiDong::NgoaiTam(s) => write!(f, "ngoài tầm: {s}"),
            LoiDong::BvhHong { dong, ly_do } => write!(f, "BVH hỏng ở dòng {dong}: {ly_do}"),
        }
    }
}

impl std::error::Error for LoiDong {}

/// Bộ sinh một động tác thủ tục.
pub trait BoSinhDongTac: Send + Sync {
    fn ten(&self) -> &'static str;
    /// Mô tả tham số (GD sinh thanh trượt từ đây).
    fn tham_so(&self) -> &'static [MoTaThamSo];
    /// Xương VRM bắt buộc; thiếu → `LoiDong::ThieuXuong`.
    fn xuong_can(&self) -> &'static [TenVrm];
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong>;
}

pub use crate::de_chan::{diem_de, mui_nghi, TI_LE_GOT, TI_LE_NGON};
pub use crate::gioi_han::{
    kep_chuyen_dong, kep_xuong, kiem_chuyen_dong, kiem_xuong, tach_swing_twist, thu_kep_xuong, thu_kiem_xuong, truc_xoan,
};
pub use crate::gioi_han_bang::{bang_gioi_han, tra_gioi_han};
pub use crate::huong::{
    dau_nghi, don_vi, huong, m4_sang_d, q_sang_d, q_sang_f, q_truc, sang_d, sang_f, truc_gap, xoay_nghi, LEN, SAN, TRAI,
    TRUOC,
};
pub use crate::khop::{
    goc_gap_nghi, phan_ra, phan_ra_diem, q_gap, q_gap_diem, q_gap_phan_ra, q_xoan_ve, quay_toi_goc, truc_ban_le, PhanRa,
};
pub use crate::tay::{co_ngon, dau_ben, nam_tay, q_giua, q_ha_tay};
pub use crate::tra_xuong::{bat, can, chi_so, theo_ben, tuy};
pub use crate::xoay_tg::{dat_delta, dat_tinh_tien_tg, delta, delta_cha, the_gioi_d, xoay_the_gioi};
pub use crate::xuong_don::{dat_canh_tay, goc_don};
