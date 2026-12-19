//! Gói kiểu tóc `toc/<mã>/goi.toml`: hàm đọc và 5 gói nhúng nằm ở `xuong_toc::goi`; tệp này giữ kho phía app.
//!
//! Kho tóc thật (`ghep/toc_that.rs`) chạy ở luồng thợ và đọc danh sách kiểu sinh qua một `DsGoi` dùng chung; app nối
//! bản đó vào `ds` lúc dựng nguồn (`moi_ghep`, `noi_goi`). Kho gói đổi → `ap`: ghi danh sách mới vào `ds`, dựng lại danh
//! sách kiểu tóc của bảng; kiểu đang đội đổi số liệu (hoặc mất) → tầng tóc bẩn, sinh lại ở luồng thợ (mất → lỗi sẵn có
//! "không có kiểu tóc …"). Nguồn không theo gói (`ds` = `None`, vd kho giả): không làm gì.
use super::nhip_kho;
use super::tham_so::ghi_de;
use crate::kieu::TangId;
use crate::kieu_ghep::DsGoi;
use crate::ung_dung::UngDungXuong;
use std::sync::{Arc, PoisonError, RwLock};
use xuong_goi::Kho;
pub use xuong_toc::goi::{doc, GoiToc, MAC_DINH};

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "toc";

/// Trạng thái gói tóc của app.
pub struct TrangThai {
    pub kho: Kho<GoiToc>,
    /// Danh sách dùng chung với kho tóc của nguồn đang chạy; `None` = nguồn không theo gói.
    pub ds: Option<DsGoi<GoiToc>>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc), ds: None }
    }
}

/// Thứ tự trong danh sách kiểu tóc (cho `Kho::ds_xep`).
pub fn thu_tu(g: &GoiToc) -> Option<i32> {
    g.thu_tu
}

/// (mã, gói) của `kho` theo thứ tự hiện.
fn ds_cua(kho: &Kho<GoiToc>) -> Vec<(String, GoiToc)> {
    kho.ds_xep(thu_tu).into_iter().map(|(m, g)| (m.to_string(), g.clone())).collect()
}

/// Danh sách của 5 gói nhúng (kho tóc mới dựng dùng tới khi app nối).
pub fn ds_nhung() -> DsGoi<GoiToc> {
    Arc::new(RwLock::new(ds_cua(&Kho::tu_noi_dung(&MAC_DINH, doc))))
}

/// Một nhịp của kho tóc (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.toc.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap(u);
    }
}

/// Chép kho vào `ds` và danh sách kiểu tóc của bảng. Trả true khi số liệu kiểu đang đội đổi (kể cả xuất hiện / mất).
pub(crate) fn chep(u: &mut UngDungXuong) -> bool {
    let Some(ds) = u.goi.toc.ds.clone() else { return false };
    let mut moi = ds_cua(&u.goi.toc.kho);
    for (ma, g) in &mut moi {
        // gói có giá trị chỉnh trong dự án (tham số tự vẽ): bản đã ghi đè; không có → giữ bản `lay` (trùng từng bit)
        if let Some(t) = ghi_de(&u.goi.toc.kho, &u.du_an.tham_so, LOAI, ma, u.goi.goc.as_deref(), &mut u.nhat_ky) {
            *g = t;
        }
    }
    let kieu = |v: &[(String, GoiToc)], id: &str| v.iter().find(|(m, _)| m == id).map(|(_, g)| g.kieu);
    let danh_muc = crate::ghep::toc_that::danh_muc_tu(&moi); // giải mã ảnh nhỏ: làm TRƯỚC khi giữ khoá ghi
    let doi = {
        let mut cu = ds.write().unwrap_or_else(PoisonError::into_inner);
        let doi = u.du_an.toc.as_deref().is_some_and(|id| kieu(&cu, id) != kieu(&moi, id));
        *cu = moi;
        doi
    };
    u.xem.chon_toc.kieu = danh_muc;
    doi
}

/// Áp kho tóc lên app sau khi kho (hoặc tham số chỉnh) đổi: đổ bảng tham số, chép, rồi kiểu đang đội đổi thì đánh dấu
/// tầng tóc bẩn và gửi thợ.
pub(super) fn ap(u: &mut UngDungXuong) {
    super::tham_so::do_xem_toc(u);
    if chep(u) {
        u.do_thi.danh_dau_tang(TangId::Toc);
        u.gui_tho();
    }
}
