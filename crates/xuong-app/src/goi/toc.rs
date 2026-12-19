//! Gói kiểu tóc `toc/<mã>/goi.toml`: hàm đọc và 5 gói nhúng nằm ở `xuong_toc::goi`; tệp này giữ kho phía app.
//!
//! Kho tóc thật (`ghep/toc_that.rs`) chạy ở luồng thợ và đọc danh sách kiểu sinh qua một `DsGoi` dùng chung; app nối
//! bản đó vào `ds` lúc dựng nguồn (`moi_ghep`, `noi_goi`). Kho gói đổi → `ap`: ghi danh sách mới vào `ds`, dựng lại danh
//! sách kiểu tóc của bảng; kiểu đang đội đổi số liệu (hoặc mất) → tầng tóc bẩn, sinh lại ở luồng thợ (mất → lỗi sẵn có
//! "không có kiểu tóc …"). Nguồn không theo gói (`ds` = `None`, vd kho giả): không làm gì.
//! Danh mục tóc tệp (`tep`, G-3''): chỉ app thật đặt (`dat_tep`); bảng = 2 kiểu cũ → kiểu danh mục → gói, mã trong `an` không lên.
//! `chep` bỏ khối danh mục trùng mã gói (gói thắng, một dòng lỗi) rồi ghi danh mục sang kho tóc qua `kenh_tep`.
use super::nhip_kho;
use super::tham_so::{cua_goi, ghi_de};
use crate::kieu::{LoiApp, TangId};
use crate::ghep::toc_tep::BangTocTep;
use crate::kieu_ghep::{DsGoi, KenhTocTep};
use crate::ung_dung::UngDungXuong;
use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock};
use xuong_bang::kieu::KieuTocXem;
use xuong_goi::Kho;
pub use xuong_toc::goi::{doc, GoiToc, MAC_DINH};

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "toc";

/// Trạng thái gói tóc của app.
pub struct TrangThai {
    pub kho: Kho<GoiToc>,
    /// Danh sách dùng chung với kho tóc của nguồn đang chạy; `None` = nguồn không theo gói.
    pub ds: Option<DsGoi<GoiToc>>,
    /// Lần `chep` trước, theo mã gói có ghi đè: (ghi đè đã dùng, bản đã ghi đè; `None` = ghi đè lỗi). Ghi đè của gói
    /// không đổi ⇒ dùng lại, không gọi `lay_voi`. Xoá khi kho đổi (`nhip`).
    da_ghi_de: BTreeMap<String, (BTreeMap<String, f32>, Option<GoiToc>)>,
    /// Danh mục tóc tệp (rỗng trừ app thật: `ung_dung_chay::dung_app` → `dat_tep`).
    pub tep: BangTocTep,
    /// Danh mục dùng chung với kho tóc của nguồn đang chạy (`KhoToc::tep`); `None` = kho không có kiểu danh mục.
    pub kenh_tep: Option<KenhTocTep>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc), ds: None, da_ghi_de: BTreeMap::new(), tep: BangTocTep::default(), kenh_tep: None }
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
        g.toc.da_ghi_de.clear();
        ap(u);
    }
}

/// Đặt danh mục tóc tệp rồi áp (dựng lại bảng Tóc). Chỉ app thật gọi.
pub fn dat_tep(u: &mut UngDungXuong, b: BangTocTep) {
    u.goi.toc.tep = b;
    ap(u);
}

/// Bỏ khối danh mục có id trùng mã gói trong `goi` (gói thắng; một dòng lỗi mỗi khối, khối đã bỏ không báo lại) rồi ghi
/// danh mục sang kho tóc.
fn gui_tep(u: &mut UngDungXuong, goi: &[(String, GoiToc)]) {
    let t = &mut u.goi.toc;
    let (trung, giu): (Vec<_>, _) = std::mem::take(&mut t.tep.toc).into_iter().partition(|k| goi.iter().any(|(m, _)| *m == k.id));
    t.tep.toc = giu;
    for k in trung {
        let noi_dung = format!("kiểu tóc \"{}\" của danh mục trùng mã một gói tóc: bỏ khối danh mục, dùng gói", k.id);
        u.nhat_ky.ghi(&LoiApp::Tep { duong: k.tep, noi_dung });
    }
    if let Some(k) = &t.kenh_tep {
        k.write().unwrap_or_else(PoisonError::into_inner).clone_from(&t.tep);
    }
}

/// Bảng Tóc `x` khớp (2 kiểu cũ, kiểu danh mục, gói `goi`; bỏ mã trong `an`) chưa; lệch → dựng lại (giải mã ảnh nhỏ chỉ lúc này).
fn dong_bo_xem(x: &mut Vec<KieuTocXem>, goi: &[(String, GoiToc)], tep: &BangTocTep) {
    let n = xuong_toc::kieu::NGUON_TOC_DA_CHOT.len(); // kiểu từ tệp đứng đầu danh mục (`danh_muc_tu`)
    let dm = tep.toc.iter().filter(|t| !tep.an(&t.id)).map(|t| (&t.id, &t.ten));
    let hien = dm.chain(goi.iter().filter(|(m, _)| !tep.an(m)).map(|(m, g)| (m, &g.ten)));
    if x.len() < n || !x[n..].iter().map(|k| (&k.id, &k.ten)).eq(hien) {
        *x = crate::ghep::toc_that::danh_muc_tu(goi, tep, &crate::ghep::goc_du_an());
    }
}

/// Chép kho vào `ds` và danh sách kiểu tóc của bảng. Trả true khi số liệu kiểu đang đội đổi (kể cả xuất hiện / mất).
pub(crate) fn chep(u: &mut UngDungXuong) -> bool {
    let Some(ds) = u.goi.toc.ds.clone() else { return false };
    let (t, goc) = (&mut u.goi.toc, u.goi.goc.as_deref());
    let mut moi = ds_cua(&t.kho);
    let mut nho = BTreeMap::new();
    for (ma, g) in &mut moi {
        // gói có giá trị chỉnh trong dự án (tham số tự vẽ): bản đã ghi đè; không có → giữ bản `lay` (trùng từng bit)
        let rieng = cua_goi(&u.du_an.tham_so, LOAI, ma);
        if rieng.is_empty() {
            continue;
        }
        let ban = match t.da_ghi_de.remove(ma.as_str()) {
            Some((cu, ban)) if cu == rieng => ban,
            _ => ghi_de(&t.kho, &rieng, LOAI, ma, goc, &mut u.nhat_ky),
        };
        if let Some(b) = &ban {
            g.clone_from(b);
        }
        nho.insert(ma.clone(), (rieng, ban));
    }
    t.da_ghi_de = nho;
    let kieu = |v: &[(String, GoiToc)], id: &str| v.iter().find(|(m, _)| m == id).map(|(_, g)| g.kieu);
    let doi = u.du_an.toc.as_deref().is_some_and(|id| kieu(&ds.read().unwrap_or_else(PoisonError::into_inner), id) != kieu(&moi, id));
    gui_tep(u, &moi);
    // danh mục (giải mã ảnh nhỏ) chỉ dựng lại khi danh sách (mã, tên) đổi
    dong_bo_xem(&mut u.xem.chon_toc.kieu, &moi, &u.goi.toc.tep);
    let cu = std::mem::replace(&mut *ds.write().unwrap_or_else(PoisonError::into_inner), moi); // khoá ghi: một phép gán
    drop(cu);
    doi
}

/// Áp kho tóc lên app sau khi kho (hoặc tham số chỉnh) đổi: đổ bảng tham số, chép, rồi kiểu đang đội đổi thì đánh dấu
/// tầng tóc bẩn và gửi thợ.
pub(super) fn ap(u: &mut UngDungXuong) {
    super::tham_so::do_xem_toc(u);
    if chep(u) {
        crate::nhat_ky_app::ly_do(|| "kho tóc / tham số tóc đổi".into());
        u.do_thi.danh_dau_tang(TangId::Toc);
        u.gui_tho();
    }
}
