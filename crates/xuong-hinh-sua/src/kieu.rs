//! Interface công khai của hình sửa theo tư thế.
//!
//! Luồng: `dich` (chọn hình đích ở mỗi tư thế mẫu) → `sinh::sinh` (độ dời hệ nghỉ + RBF mỗi khớp) → `BoHinhSua`
//! → áp khi gắn da (`ap::GanHinhSua`, LBS + phụ + hình) hoặc nướng ra `ChuyenDong.hinh` (`nuong`).
//! Áp hình: `x = LBS(nghỉ + Σ w_i·δ_i)` — hình cộng vào lưới nghỉ TRƯỚC khi gắn da, như nút gạt glTF.

pub use xuong_kieu::kieu::{Da, GanDa, Mat4, NhanVat, Vec3};

/// Số hình (mẫu có độ dời khác 0) tối đa mỗi khớp (02_da.md DA-4.2).
pub const TOI_DA_HINH_MOI_KHOP: usize = 8;
/// Số tâm RBF tối đa mỗi nhóm (gồm tâm nghỉ); giới hạn để tính trọng số không cấp phát.
pub const TOI_DA_TAM: usize = 32;
/// |kích| (rad) nhỏ hơn mức này coi như khớp đứng nghỉ ở tư thế mẫu (không thành mẫu của nhóm).
pub const KICH_NHO: f64 = 1e-3;
/// Hai mẫu cùng nhóm gần nhau hơn mức này (rad) coi là trùng.
pub const KICH_TRUNG: f64 = 1e-3;

/// Khớp lái: xương chính `xuong` (có cha `cha`), trục xương lúc nghỉ trong hệ thế giới `truc` (đơn vị).
#[derive(Clone, Debug, PartialEq)]
pub struct KhopLai {
    pub xuong: usize,
    pub cha: usize,
    pub truc: Vec3,
}

/// Nội suy RBF Gauss φ(r) = exp(−(r/σ)²) qua `tam` (tâm 0 là tư thế nghỉ, mọi hình = 0 ở đó).
/// `he_so[k * so_hinh + i]`: hệ số của tâm k cho hình i; w_i(x) = Σ_k he_so[k,i]·φ(|x − tam_k|).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rbf {
    pub tam: Vec<[f64; 3]>,
    pub sigma: f64,
    pub so_hinh: usize,
    pub he_so: Vec<f64>,
    /// Hệ số hàm cơ sở của tâm NGHỈ (w_nghỉ(x) = Σ_k he_so_nghi[k]·φ_k): dùng để chuẩn hoá trọng số áp.
    pub he_so_nghi: Vec<f64>,
}

/// Một mẫu của nhóm: tên tư thế mẫu, kích ở mẫu, độ dời hệ nghỉ THƯA (rỗng = mẫu "giữ nguyên").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MauHinh {
    pub ten: String,
    pub kich: [f64; 3],
    pub chi_so: Vec<u32>,
    pub delta: Vec<Vec3>,
}

impl MauHinh {
    /// Mẫu có độ dời (là một "hình" thật).
    pub fn co_hinh(&self) -> bool {
        !self.chi_so.is_empty()
    }
}

/// Nhóm hình của một khớp lái: mẫu i ↔ cột i của RBF (tâm i + 1).
#[derive(Clone, Debug, PartialEq)]
pub struct NhomHinh {
    pub khop: KhopLai,
    pub mau: Vec<MauHinh>,
    pub rbf: Rbf,
}

/// Bộ hình sửa của một nhân vật (đúng khung + số đỉnh lúc sinh).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoHinhSua {
    pub so_dinh: usize,
    pub so_xuong: usize,
    pub nhom: Vec<NhomHinh>,
}

impl BoHinhSua {
    /// Tổng số hình (mẫu có độ dời).
    pub fn so_hinh(&self) -> usize {
        self.nhom.iter().map(|n| n.mau.iter().filter(|m| m.co_hinh()).count()).sum()
    }
    /// Số hình lớn nhất trên một khớp.
    pub fn hinh_moi_khop_max(&self) -> usize {
        self.nhom.iter().map(|n| n.mau.iter().filter(|m| m.co_hinh()).count()).max().unwrap_or(0)
    }
}

/// Đầu vào của `sinh`: một tư thế mẫu. `ma_tran_da` = ma trận da (đã tính xương phụ) của tư thế; `sua` = (xương lái,
/// đỉnh, độ dời Ở TƯ THẾ = đích − (LBS + phụ)). Khớp có kích ≠ 0 mà không có trong `sua` → mẫu giữ nguyên.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MauSua {
    pub ten: String,
    pub ma_tran_da: Vec<Mat4>,
    pub sua: Vec<(usize, Vec<u32>, Vec<Vec3>)>,
}

/// Lỗi của crate (không panic).
#[derive(Clone, Debug, PartialEq)]
pub enum LoiHinhSua {
    /// Ma trận RBF không xác định dương (tâm trùng / σ quá lớn).
    KhongXacDinhDuong { hang: usize },
    QuaNhieuTam { khop: usize, so: usize },
    QuaNhieuHinh { khop: usize, so: usize },
    /// Hai mẫu trùng kích nhưng độ dời khác.
    MauTrung { khop: usize, a: String, b: String },
    KhongCoDa,
    KichThuoc(String),
}

impl std::fmt::Display for LoiHinhSua {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for LoiHinhSua {}
