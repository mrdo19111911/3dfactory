//! Gói bộ đồ `do/<mã>/goi.toml` (module tên `bo_do` vì `do` là từ khoá Rust). Mã gói = id bộ đồ.
//!
//! Dạng tệp (khoá lạ là lỗi):
//! ```toml
//! ten = "Đồ chiến"   # tên trong danh sách, 1–40 ký tự
//! thu_tu = 1         # thứ tự trong danh sách (không ghi → xếp sau)
//! ```
//! Danh sách bộ đồ = mọi gói `do/` đọc được (không xét tệp `.gan`/`.glb`, K8). Kho đồ thật (`ghep/vai_that.rs`) chạy
//! ở luồng thợ và đọc danh sách (mã, tên) qua một `DsGoi` dùng chung; app nối bản đó vào `ds` lúc dựng nguồn. Kho gói
//! đổi → `chep`: ghi danh sách mới vào `ds` + danh sách đồ của bảng. Tập bộ đang mặc có mặt trong danh sách đổi (xoá /
//! thêm lại gói) → tầng Vai bẩn (mất → lỗi sẵn có "không có món đồ …"); đổi tên / thứ tự / gói khác: không bẩn.
use super::{doc_toml, kiem_ten, nhip_kho};
use crate::kieu::TangId;
use crate::kieu_ghep::DsGoi;
use crate::ung_dung::UngDungXuong;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError, RwLock};
use xuong_goi::Kho;

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "do";
/// Hai gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/do/`.
pub const MAC_DINH: [(&str, &str); 2] = [
    ("do_chien", include_str!("../../goi_mac_dinh/do/do_chien/goi.toml")),
    ("bo_cong_so", include_str!("../../goi_mac_dinh/do/bo_cong_so/goi.toml")),
];

/// Một gói bộ đồ đã đọc.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoiDo {
    pub ten: String,
    #[serde(default)]
    pub thu_tu: Option<i32>,
}

/// Hàm đọc gói bộ đồ; lỗi là một dòng nêu tên khoá.
pub fn doc(_ma: &str, noi_dung: &str) -> Result<GoiDo, String> {
    let g: GoiDo = doc_toml(noi_dung)?;
    kiem_ten(&g.ten)?;
    Ok(g)
}

/// Thứ tự trong danh sách bộ đồ (cho `Kho::ds_xep`).
pub fn thu_tu(g: &GoiDo) -> Option<i32> {
    g.thu_tu
}

/// Trạng thái gói bộ đồ của app.
pub struct TrangThai {
    pub kho: Kho<GoiDo>,
    /// Danh sách (mã, tên) dùng chung với kho đồ của nguồn đang chạy; `None` = nguồn không theo gói.
    pub ds: Option<DsGoi<String>>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc), ds: None }
    }
}

/// (mã, tên) của `kho` theo thứ tự hiện.
fn ds_cua(kho: &Kho<GoiDo>) -> Vec<(String, String)> {
    kho.ds_xep(thu_tu).into_iter().map(|(m, g)| (m.to_string(), g.ten.clone())).collect()
}

/// (mã, tên) của 2 gói nhúng.
pub fn nhung() -> Vec<(String, String)> {
    ds_cua(&Kho::tu_noi_dung(&MAC_DINH, doc))
}

/// Danh sách của 2 gói nhúng (kho đồ mới dựng dùng tới khi app nối).
pub fn ds_nhung() -> DsGoi<String> {
    Arc::new(RwLock::new(nhung()))
}

/// Một nhịp của kho bộ đồ (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.bo_do.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap_nhip(u);
    }
}

/// Chép kho vào `ds` và danh sách đồ của bảng (cờ đang mặc, món lạ do `dong_bo_du_an` tính lại mỗi khung). Trả true khi
/// tập bộ đang mặc CÓ MẶT trong danh sách đổi (xoá / thêm lại gói của bộ đang mặc).
pub(crate) fn chep(u: &mut UngDungXuong) -> bool {
    let Some(ds) = u.goi.bo_do.ds.clone() else { return false };
    let moi = ds_cua(&u.goi.bo_do.kho);
    let mac = |v: &[(String, String)]| u.du_an.do_mac.iter().filter(|id| v.iter().any(|b| &b.0 == *id)).cloned().collect::<BTreeSet<_>>();
    let mut cu = ds.write().unwrap_or_else(PoisonError::into_inner);
    let doi = mac(&cu) != mac(&moi);
    *cu = moi;
    u.xem.chon_do.mon = crate::ghep::vai_that::danh_muc_tu(&cu);
    doi
}

/// Lúc nối nguồn (`noi_goi`): chỉ chép, không đánh dấu bẩn / gửi thợ (thợ của nguồn mới chưa sẵn; `doi_nguon` tự đánh dấu).
pub(crate) fn ap(u: &mut UngDungXuong) {
    chep(u);
}

/// Áp kho bộ đồ sau khi kho đổi: chép, rồi bộ đang mặc xuất hiện / mất thì đánh dấu tầng Vai bẩn và gửi thợ
/// (mất → lỗi sẵn có "không có món đồ …"; thêm lại → mặc lại).
fn ap_nhip(u: &mut UngDungXuong) {
    if chep(u) {
        crate::nhat_ky_app::ly_do(|| "kho bộ đồ đổi".into());
        u.do_thi.danh_dau_tang(TangId::Vai);
        u.gui_tho();
    }
}
