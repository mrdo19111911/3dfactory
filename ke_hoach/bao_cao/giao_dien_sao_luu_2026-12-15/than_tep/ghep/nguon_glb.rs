//! Nguồn từ tệp GLB/VRM có sẵn (G1): `doc_tep` → `MayNguoiCoDinh(nv)` + tóc/vải thật + clip theo khung của tệp.
//! Mức hỗ trợ: xem + xuất lại; đi bộ/áo/tóc chỉ khi khung xương tên VRM và có da (không thì bảng lỗi báo thiếu xương).
use crate::ghep::{do_lot_glb, dong_clip::KhoClipDong, nhan_ten, phan_glb::PhanTep, toc_that::KhoTocThat, vai_that::KhoVaiThat, vat_lieu_tep};
use crate::gia_ghep::MayNguoiCoDinh;
use crate::kieu_ghep::NguonGhep;
use std::path::Path;
use std::sync::Arc;

/// Tên tệp bị chặn (an toàn): chứa `huyen` hoặc `japanese_school_uniform` (không phân biệt hoa thường).
pub fn ten_bi_chan(tep: &Path) -> bool {
    let ten = tep.file_name().map(|t| t.to_string_lossy().to_lowercase()).unwrap_or_default();
    ten.contains("huyen") || ten.contains("japanese_school_uniform")
}

/// Nguồn ghép từ `tep` (.glb/.vrm); `goc` = thư mục gốc dự án (`ghep::goc_du_an()`) cho kho tóc/vải.
pub fn nguon_tu_glb(tep: &Path, goc: &Path) -> Result<NguonGhep, String> {
    if ten_bi_chan(tep) {
        return Err(format!("Không mở tệp này ({}): tên tệp nằm trong danh sách bị chặn.", tep.display()));
    }
    let kq = xuong_glb::kieu::doc_tep(tep).map_err(|e| format!("Không đọc được tệp GLB {}: {e}", tep.display()))?;
    let mut nv = kq.nhan_vat;
    nhan_ten::bo_sung(&mut nv.khung);
    vat_lieu_tep::gui(&mut nv, &kq.vat_lieu, &kq.anh);
    let lot = do_lot_glb::tach(&mut nv, &kq.vat_lieu);
    if nv.dinh.is_empty() || nv.tam.is_empty() {
        return Err(format!("Tệp {} không có lưới người để xem.", tep.display()));
    }
    let khung = nv.khung.clone();
    let phan = PhanTep::moi(&nv, &kq.vat_lieu, kq.anh);
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), &format!("GLB: {}", tep.display()));
    n.phan_tep = Some(Arc::new(phan));
    n.toc = Box::new(KhoTocThat::moi(goc.to_path_buf()));
    n.vai = Box::new(KhoVaiThat::tu_tep(goc.to_path_buf()));
    if let Some(l) = lot {
        n.vai = Box::new(do_lot_glb::KhoLotGlb::moi(n.vai, l));
    }
    n.clip = Box::new(KhoClipDong::moi(Some(&khung)));
    Ok(n)
}
