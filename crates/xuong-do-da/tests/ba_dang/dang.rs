//! DA-5.1: ba dáng người cho cổng — mặc định (Antonia, golden `xuong/vang/da/lbs_antonia`) + 2 cực trị thanh trượt
//! do miền NGUON cấp (golden `xuong/vang/da/dang_<ma>.npz`, mô tả ở `xuong/vang/da/KHOA_DANG.md`; dựng giống
//! `lbs_antonia`: tay hạ 50°, da gốc k = 0, cùng topology 36 030 đỉnh / 71 980 tam giác / 54 xương).
//! Không tự dựng dáng (không có quyền tự chọn thanh trượt, `xuong-do-da` không phụ thuộc `xuong-nguon`).

use super::chung_cong::{antonia, nap_nv};
use xuong_kieu::kieu::*;

/// Một dáng: mã ngắn (cột bảng), mô tả, tên golden trong `xuong/vang/da/`.
#[derive(Clone, Copy, Debug)]
pub struct Dang {
    pub ma: &'static str,
    pub mo_ta: &'static str,
    pub golden: &'static str,
}

pub const MAC_DINH: Dang = Dang { ma: "mac_dinh", mo_ta: "Antonia mặc định (thanh trượt = 0)", golden: "lbs_antonia" };
/// Cực trị 1: cao, to, đầy đặn (2,071 m). Cực trị 2: thấp, mảnh, người lớn (1,486 m). Bộ thanh do NGUON chọn.
pub const CUC_TRI_1: Dang = Dang { ma: "cuc_tri_1", mo_ta: "cực trị 1 — cao, to (NGUON)", golden: "dang_cuc_tri_1" };
pub const CUC_TRI_2: Dang = Dang { ma: "cuc_tri_2", mo_ta: "cực trị 2 — thấp, mảnh (NGUON)", golden: "dang_cuc_tri_2" };

/// Thông báo panic khi không đọc được golden một dáng.
pub const LY_DO_THIEU: &str = "không đọc được golden xuong/vang/da/dang_cuc_tri_{1,2}.npz (xem xuong/vang/da/KHOA_DANG.md)";

/// Nhân vật của dáng `d`; `None` khi golden chưa có. Mặc định dùng đúng bộ nạp của `tests/chung_cong`.
pub fn nap(d: &Dang) -> Option<NhanVat> {
    if d.golden == MAC_DINH.golden {
        return Some(antonia());
    }
    // Luật nạp dùng chung `chung_cong::nap_nv` (khoá `ra.*` bỏ qua); lỗi đọc = thiếu.
    let nv = nap_nv(d.golden, d.ma).ok().flatten()?;
    nv.kiem().expect("nhân vật cực trị hợp lệ");
    Some(nv)
}
