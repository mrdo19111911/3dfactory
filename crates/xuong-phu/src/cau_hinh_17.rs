//! Ứng viên DA-5.2 đợt 13 "vai 150°" (TUỲ CHỌN, mặc định TẮT): `CauHinhPhu17` = `CauHinhPhu16` + hai cờ khớp cầu.
//! - `hinh_cau = Some([α, β, γ])`: HÌNH DỜI của mọi ghi khớp cầu — múi dời d_k·r·K(φ, ψ)·(β + α·c⁺ + γ·c⁻)
//!   (`ban_le_tinh::NghiSua::khung`; c⁺ = phía căng/nách, c⁻ = phía NẾP). Mặc định cũ `HINH_DAY` = [0, 1, 0]. Đặt hình
//!   rồi giải LẠI bảng K (thước của #16: đoạn chi nếu `k_doan_chi`, toàn thân nếu không).
//! - `rong_cau = Some(x)`: nửa dải gập khớp cầu h = x·r (thay `co_so.co_so.rong_cau`), dải rộng hơn → góc gập trải
//!   trên nhiều da hơn (bớt bẹp phía nếp).
//! Chẩn đoán + số đo: `xuong-do-da/tests/vai150_cd.rs`, `SO_SANH_PHU.md` mục "Vai 150° (đợt 13)". KẾT LUẬN ĐO: KHÔNG
//! biến thể nào đạt yêu cầu (mức N 67/67, 0 ô trượt mới, không chỉ số tệ hơn > 5 %) — `DE_XUAT_17` chỉ để TÁI HIỆN số,
//! KHÔNG khuyên bật.
//! Luật chung theo loại khớp ("khop_cau"), không theo tên xương/model; đường tính theo tư thế (`chuoi`) không đổi.
//! `CauHinhPhu17::tat(co_so)` → `them_theo_17` = `them_theo_16(co_so)` từng bit.

use xuong_kieu::kieu::NhanVat;

use crate::can::{can_bang_voi, CachCan};
use crate::cau_hinh_16::{them_theo_16, CauHinhPhu16, DE_XUAT_16};
use crate::kieu::{GhiPhu, LoiPhu};

/// `co_so` (#16) + hình dời khớp cầu + dải khớp cầu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhPhu17 {
    pub co_so: CauHinhPhu16,
    /// Hình dời [α phía căng, β phồng đều, γ phía nếp] cho mọi ghi khớp cầu; None = như `co_so`.
    pub hinh_cau: Option<[f64; 3]>,
    /// Nửa dải gập khớp cầu (bội r); None = như `co_so`.
    pub rong_cau: Option<f64>,
}

impl CauHinhPhu17 {
    /// Tắt: đúng `co_so`.
    pub fn tat(co_so: CauHinhPhu16) -> Self {
        CauHinhPhu17 { co_so, hinh_cau: None, rong_cau: None }
    }
    pub fn la_tat(&self) -> bool {
        self.hinh_cau.is_none() && self.rong_cau.is_none()
    }
}

impl Default for CauHinhPhu17 {
    /// MẶC ĐỊNH = TẮT (= `CauHinhPhu16::default()` = `CauHinhPhu::default()`).
    fn default() -> Self {
        Self::tat(CauHinhPhu16::default())
    }
}

/// Biến thể tốt nhất cho vai 150° đo được ở đợt 13 (#16 + dải khớp cầu 3,0): P 26/67 như #16, vai 150° bẹp L/R
/// 111/102 → 55/45, cạnh max L 4,72 → 4,08, nhưng VẪN trượt (V, bẹp, cạnh) và mức N 64 → 59/67 (háng r_min, lồi vai) —
/// KHÔNG ĐẠT, chỉ để tái hiện số (xem `SO_SANH_PHU.md`).
pub const DE_XUAT_17: CauHinhPhu17 = CauHinhPhu17 { co_so: DE_XUAT_16, hinh_cau: None, rong_cau: Some(3.0) };

/// Cả chuỗi: `them_theo_16` (dải khớp cầu thay nếu có) → (đặt hình khớp cầu + giải lại K). Tắt → `them_theo_16`.
pub fn them_theo_17(nv: &NhanVat, ch: &CauHinhPhu17) -> Result<NhanVat, LoiPhu> {
    let mut c16 = ch.co_so;
    if let Some(r) = ch.rong_cau {
        c16.co_so.rong_cau = r;
    }
    let xong = them_theo_16(nv, &c16)?;
    match ch.hinh_cau {
        None => Ok(xong),
        Some(h) => {
            let cach = if c16.k_doan_chi { CachCan::DoanChi } else { CachCan::ToanThan };
            dat_hinh_cau(&xong, h, c16.co_so.k_tran, cach)
        }
    }
}

/// Đặt `hinh` = `h` cho mọi ghi khớp cầu rồi đo lại bảng K của chúng theo `cach` (xương, trọng số giữ nguyên).
pub fn dat_hinh_cau(nv: &NhanVat, h: [f64; 3], k_tran: f64, cach: CachCan) -> Result<NhanVat, LoiPhu> {
    let mut ghi = GhiPhu::doc_tu(nv)?;
    let mut ds = Vec::new();
    for g in ghi.iter_mut().filter(|g| g.loai == "khop_cau") {
        g.hinh = Some(h);
        ds.extend(g.duoi.clone());
    }
    can_bang_voi(nv, &mut ghi, Some(&ds), k_tran, cach)?;
    let mut ra = nv.clone();
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
