//! NGUON-2.2 — đọc npz newcharmorph (định dạng `newcharmorph.nhan_vat` v1) → `NcmNhanVat`.
//!
//! Đáp án Python: `newcharmorph/kho_tep.py` (`nap_nhan_vat_npz`), kiểu: `newcharmorph/kieu.py`.
//! Nguồn MẶC ĐỊNH của app và golden `dung`/`khung`/`mat_khop`: `newcharmorph/du_lieu/antonia_e.npz`
//! (`bo_xuong.ghep.nap_nguon`); golden `trong_so`/`luoi_nghi`/`tu_the`/`npz_tom_tat` dùng `antonia_d.npz`.
//! Khoá: "dinh_dang" (= DINH_DANG), "phien_ban" (= 1), "co_xuong" (bool), rồi "<trường>" của NhanVat
//! (ten, tam, kieu_ten, nen, kieu_mac_dinh, bat, canh_bao) và "<bảng>.<trường>" của kho / thanh / meta / xuong
//! (xuong.* chỉ khi co_xuong). list[str] = mảng `<U`; int/str = mảng 0 chiều; ndarray giữ dtype.
//! Sai dinh_dang → `LoiNguon::DinhDang`; sai/thiếu phien_ban → `PhienBan`; thiếu khoá → `ThieuKhoa`.
//! Ép: con trỏ i64 → usize; chỉ số i32 → u32 (cha/khop_dau/khop_duoi giữ i32, −1 = không có);
//! nen (L,N,3) f32 → `Vec<Vec<[f32;3]>>`; k_lech (J,3) f64 → `Vec<DVec3>`.
//! Mọi ép kiểu dùng `try_from` (ngoài miền → lỗi), mảng bộ ba phải chia hết cho 3, `L·N` dùng `checked_mul`;
//! cuối `doc_truong` kiểm nhất quán (độ dài bảng, CSR, chỉ số < số đỉnh/thanh/xương/khớp) — `doc_ncm_kiem.rs`.
//! `doc_truong` đọc với TIỀN TỐ khoá và chịu kiểu lỏng (golden `trong_so.npz` ca gia lưu ở "vao.gia.nv.":
//! `thanh.loai` int32, `kieu_mac_dinh`/`kho.n_dinh` shape (1,), `ten` shape (); không có dinh_dang/co_xuong —
//! có khoá "xuong.ten" thì coi như có xương). Dùng `MangNd::i64()/f64()/mot_so()/mot_chuoi()`.
//! Kiểm: antonia_d 385 thanh/385 morph/36 030 đỉnh/71 980 tam/54 xương/250 khớp; antonia_e 709 thanh; ≤ 300 ms.

use crate::kieu::{BangMeta, BangThanh, BoXuongNguon, KhoMorph, LoiNguon, NcmNhanVat};
use doc::Doc;
use std::path::{Path, PathBuf};
use xuong_npz::npz::Npz;

#[path = "doc_ncm_doc.rs"]
mod doc;
#[path = "doc_ncm_kiem.rs"]
mod kiem;

/// Giá trị khoá "dinh_dang".
pub const DINH_DANG: &str = "newcharmorph.nhan_vat";
/// Phiên bản đọc được.
pub const PHIEN_BAN: i64 = 1;
/// Nhân vật mặc định, tính từ gốc dự án (`SP4_GOC`).
pub const TEP_MAC_DINH: &str = "newcharmorph/du_lieu/antonia_e.npz";

/// Đường dẫn nhân vật mặc định dưới gốc dự án.
pub fn tep_mac_dinh(goc_du_an: &Path) -> PathBuf {
    TEP_MAC_DINH.split('/').fold(goc_du_an.to_path_buf(), |p, c| p.join(c))
}

/// Đọc file npz của `kho_tep.luu_nhan_vat` (kiểm dinh_dang, phien_ban).
pub fn nap(p: &Path) -> Result<NcmNhanVat, LoiNguon> {
    let mut z = Npz::mo(p)?;
    tu_npz(&mut z, &p.display().to_string())
}

/// Đọc từ npz đã mở: kiểm dinh_dang/phien_ban rồi `doc_truong(z, "", tep)`. `tep` chỉ để báo lỗi.
pub fn tu_npz(z: &mut Npz, tep: &str) -> Result<NcmNhanVat, LoiNguon> {
    let dd = if z.co("dinh_dang") { z.doc("dinh_dang")?.mot_chuoi().unwrap_or_default() } else { String::new() };
    if dd != DINH_DANG {
        return Err(LoiNguon::DinhDang { tep: tep.into(), co: dd });
    }
    let pb = if z.co("phien_ban") { z.doc("phien_ban")?.i64().ok().filter(|v| v.len() == 1).map(|v| v[0]) } else { None };
    if pb != Some(PHIEN_BAN) {
        return Err(LoiNguon::PhienBan { tep: tep.into(), co: pb, can: PHIEN_BAN });
    }
    doc_truong(z, "", tep)
}

/// Đọc mọi trường với khoá "<tien_to><trường>" (không kiểm dinh_dang), rồi kiểm tính nhất quán (`doc_ncm_kiem`).
pub fn doc_truong(z: &mut Npz, tien_to: &str, tep: &str) -> Result<NcmNhanVat, LoiNguon> {
    let mut d = Doc { z, tt: tien_to, tep };
    let co_xuong = if d.co("co_xuong") { d.mot::<i64>("co_xuong")? != 0 } else { d.co("xuong.ten") };
    let kho = KhoMorph {
        ten: d.chuoi("kho.ten")?,
        n_dinh: d.mot("kho.n_dinh")?,
        con_tro: d.nguyen("kho.con_tro")?,
        chi_so: d.u32("kho.chi_so")?,
        delta: d.bo_ba_f32("kho.delta")?,
    };
    let thanh = BangThanh {
        ten: d.chuoi("thanh.ten")?,
        nho_nhat: d.f64("thanh.nho_nhat")?,
        lon_nhat: d.f64("thanh.lon_nhat")?,
        mac_dinh: d.f64("thanh.mac_dinh")?,
        nguon: d.chuoi("thanh.nguon")?,
        loai: d.nguyen("thanh.loai")?,
        tr_con_tro: d.nguyen("thanh.tr_con_tro")?,
        tr_thanh: d.u32("thanh.tr_thanh")?,
        tr_dau: d.f64("thanh.tr_dau")?,
    };
    let meta = BangMeta {
        ten: d.chuoi("meta.ten")?,
        con_tro: d.nguyen("meta.con_tro")?,
        thanh: d.u32("meta.thanh")?,
        c0: d.f64("meta.c0")?,
        c1: d.f64("meta.c1")?,
    };
    let xuong = if co_xuong { Some(doc_xuong(&mut d)?) } else { None };
    let n = kho.n_dinh;
    let kieu_ten = d.chuoi("kieu_ten")?;
    let l = kieu_ten.len();
    let nen = tach_hang(d.bo_ba_f32("nen")?, l, n, "nen (L·N)", &d)?;
    let bat_phang: Vec<bool> = d.i64("bat")?.into_iter().map(|x| x != 0).collect();
    let bat = tach_hang(bat_phang, l, kho.ten.len(), "bat (L·M)", &d)?;
    let nv = NcmNhanVat {
        ten: d.mot_chuoi("ten")?,
        tam: d.tam("tam")?,
        kieu_ten,
        nen,
        kieu_mac_dinh: d.mot("kieu_mac_dinh")?,
        bat,
        kho,
        thanh,
        meta,
        xuong,
        canh_bao: d.chuoi("canh_bao")?,
    };
    kiem::kiem(&nv, &format!("{tep} [{tien_to}]"))?;
    Ok(nv)
}

/// Mảng phẳng L·C phần tử → L hàng C phần tử; `l·c` tràn hoặc sai số phần tử → lỗi.
fn tach_hang<T: Clone>(v: Vec<T>, l: usize, c: usize, vat: &str, d: &Doc) -> Result<Vec<Vec<T>>, LoiNguon> {
    let vat = format!("{}: {}{vat}", d.tep, d.tt);
    let can = l.checked_mul(c).ok_or_else(|| LoiNguon::KhongHoTro(format!("{vat}: {l}·{c} tràn")))?;
    if v.len() != can {
        return Err(LoiNguon::SaiCo { vat, can, co: v.len() });
    }
    Ok(if c == 0 { vec![Vec::new(); l] } else { v.chunks(c).map(<[_]>::to_vec).collect() })
}

fn doc_xuong(d: &mut Doc) -> Result<BoXuongNguon, LoiNguon> {
    Ok(BoXuongNguon {
        ten: d.chuoi("xuong.ten")?,
        cha: d.nguyen("xuong.cha")?,
        khop_dau: d.nguyen("xuong.khop_dau")?,
        khop_duoi: d.nguyen("xuong.khop_duoi")?,
        khop_ten: d.chuoi("xuong.khop_ten")?,
        k_con_tro: d.nguyen("xuong.k_con_tro")?,
        k_chi_so: d.u32("xuong.k_chi_so")?,
        k_trong_so: d.f64("xuong.k_trong_so")?,
        k_lech: d.ba_f64("xuong.k_lech")?,
        d_con_tro: d.nguyen("xuong.d_con_tro")?,
        d_xuong: d.u32("xuong.d_xuong")?,
        d_trong_so: d.f64("xuong.d_trong_so")?,
    })
}

#[cfg(test)]
#[path = "doc_ncm_thu.rs"]
mod thu;
