//! Nguồn từ tệp GLB/VRM có sẵn (G1): `doc_tep` → `MayNguoiCoDinh(nv)` + tóc/vải thật + clip theo khung của tệp.
//! Mức hỗ trợ: xem + xuất lại; đi bộ/áo/tóc chỉ khi khung xương tên VRM và có da (không thì bảng lỗi báo thiếu xương).
//! Tệp do app xuất đã mặc sẵn bộ của app: gỡ bộ, mặc lại qua dự án (`mac_san_glb`); không thì đồ lót của tệp tách riêng.
use crate::ghep::{do_lot, do_lot_glb, dong_clip::KhoClipDong, mac_san_glb, nhan_ten, phan_glb::PhanTep, toc_that::KhoTocThat, tu_the_gan, vai_that::KhoVaiThat, vat_lieu_tep};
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
    nguon_tu_kq(kq, tep, goc)
}

/// Phần còn lại của `nguon_tu_glb` khi đã có kết quả `doc_tep` của `tep` (cho phép sửa vật liệu trước khi dựng nguồn).
pub fn nguon_tu_kq(mut kq: xuong_glb::kieu::KetQuaDoc, tep: &Path, goc: &Path) -> Result<NguonGhep, String> {
    nhan_ten::bo_sung(&mut kq.nhan_vat.khung);
    tu_the_gan::ve_tu_the_gan(&mut kq.nhan_vat.khung);
    let san = mac_san_glb::nhan_bo(&mut kq, goc);
    let lot = if san.is_none() { do_lot_glb::tach(&mut kq) } else { None };
    let mut nv = kq.nhan_vat;
    vat_lieu_tep::gui(&mut nv, &kq.vat_lieu, &kq.anh);
    if nv.dinh.is_empty() || nv.tam.is_empty() {
        return Err(format!("Tệp {} không có lưới người để xem.", tep.display()));
    }
    let khung = nv.khung.clone();
    let phan = PhanTep::moi(&nv, &kq.vat_lieu, kq.anh);
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), &format!("GLB: {}", tep.display()));
    n.phan_tep = Some(Arc::new(phan));
    n.toc = Box::new(KhoTocThat::moi(goc.to_path_buf()));
    let mut kho = KhoVaiThat::tu_tep(goc.to_path_buf());
    n.vai = match (san, lot) {
        (Some(s), _) => {
            kho.than_goc = Some(s.antonia).into();
            n.du_an.do_mac = s.do_mac;
            n.du_an.do_lot.mac = s.mau_lot.is_some();
            n.du_an.do_lot.mau = s.mau_lot.unwrap_or(n.du_an.do_lot.mau);
            do_lot::boc(Box::new(kho), goc.to_path_buf(), s.k)
        }
        (None, Some(l)) => Box::new(do_lot_glb::KhoLotGlb::moi(Box::new(kho), l)),
        (None, None) => Box::new(kho),
    };
    n.clip = Box::new(KhoClipDong::moi(Some(&khung)));
    Ok(n)
}
