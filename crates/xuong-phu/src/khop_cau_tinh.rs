//! Tính khớp cầu theo tư thế — bản Rust của `bo_xuong/_phu_nuong.py` (lac + nhánh "kieu" = "cau" của `nuong`):
//! chi có xương xoắn vặn ngược thì vòng chỉ theo phần LẮC (q = lắc ∘ vặn, bỏ vặn), rồi dùng chung
//! `ban_le_tinh` (cùng luật xoay D^f + dời theo bảng K).

use std::collections::HashSet;

use glam::DQuat;
use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, Quat, TuThe};

use crate::kieu::{GhiPhu, LoiPhu};

/// Khoá `GhiPhu::bo_sung` ghi chế độ chỉ-lắc ("1"/"0") — `them_khop_cau` ghi lúc thêm; không có thì đoán từ khung.
pub const KHOA_CHI_LAC: &str = "chi_lac";

/// Phần LẮC của xoay cục bộ q (vặn quanh Y của xương bị bỏ). Lắc đúng 180° → giữ nguyên q.
pub fn lac(q: Quat) -> Quat {
    lac64(q.as_dquat()).as_quat()
}

/// `lac` ở f64: q = lắc ∘ vặn, vặn = (0, y, 0, w) chuẩn hoá.
pub fn lac64(q: DQuat) -> DQuat {
    let dai = (q.y * q.y + q.w * q.w).sqrt();
    let van = if dai < 1e-9 { DQuat::IDENTITY } else { DQuat::from_xyzw(0.0, q.y / dai, 0.0, q.w / dai) };
    q * van.conjugate()
}

/// Tập `tren` của các xoắn VẶN NGƯỢC (`duoi = None`, tức Python `nguon == tren`) đã ghi trong `nv` — dùng lúc THÊM
/// khớp cầu để ghi cờ `KHOA_CHI_LAC` (cùng điều kiện với `chuoi::nuong_chuoi` / Python `_phu_nuong.nuong`).
/// None = không biết chắc (khung có xương lớp Xoan nhưng `ghi_chu` không có ghi xoắn) → không ghi cờ.
pub fn van_nguoc_da_ghi(nv: &NhanVat) -> Option<HashSet<String>> {
    let ghi = GhiPhu::doc_tu(nv).ok()?;
    let xoan: Vec<&GhiPhu> = ghi.iter().filter(|g| g.loai == "xoan").collect();
    if xoan.is_empty() && nv.khung.xuong.iter().any(|x| x.lop == LopXuong::Xoan) {
        return None;
    }
    Some(xoan.iter().filter(|g| g.duoi.is_none()).map(|g| g.tren.clone()).collect())
}

/// Ghi cờ chỉ-lắc thật vào `ghi.bo_sung` theo tập vặn ngược (`van_nguoc_da_ghi`); None → để `tinh_khop` đoán.
pub fn ghi_co_chi_lac(ghi: &mut GhiPhu, van_nguoc: Option<&HashSet<String>>) {
    if let (Some(vn), Some(d)) = (van_nguoc, ghi.duoi.as_deref()) {
        let co = if vn.contains(d) { "1" } else { "0" };
        ghi.bo_sung.insert(KHOA_CHI_LAC.into(), co.into());
    }
}

/// Chỉ-lắc của một ghi khớp cầu: đọc cờ `KHOA_CHI_LAC` (ghi lúc thêm). Ghi cũ không có cờ thì ĐOÁN: `duoi` có
/// xương xoắn (lớp Xoan, con trực tiếp) → chỉ-lắc — đúng với luật mặc định (xoắn ở UpperArm/UpperLeg là vặn ngược,
/// `_phu_luat.XOAN_VRM`), SAI với luật xoắn tuỳ chỉnh có `duoi = Some` (biên bản DA-2.6, điểm (d)).
pub fn chi_lac_mac_dinh(ghi: &GhiPhu, khung: &BoKhung) -> bool {
    if let Some(v) = ghi.bo_sung.get(KHOA_CHI_LAC) {
        return v == "1";
    }
    let Some(i) = ghi.duoi.as_deref().and_then(|d| khung.vi_tri(d)) else { return false };
    khung.con(i).any(|j| khung.xuong[j].lop == LopXuong::Xoan)
}

/// Ghi xoay/dời các múi khớp cầu của `ghi` vào `tt` (1 khung).
pub fn tinh_khop(ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
    crate::ban_le_tinh::tinh_sua(ghi, khung, tt, chi_lac_mac_dinh(ghi, khung))
}
