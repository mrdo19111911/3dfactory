//! GD-9.1/9.2 — Xuất KHÔNG cửa sổ cho dòng lệnh (`xuong xuat`) và plugin `khung_rs.nguoi`: dùng CHUNG đường ghép của
//! app (`NguonGhep` → `UngDungXuong` tầng thật → `ghep::xuat`), không chép logic.
//!
//! Luồng: nguồn (`NguonCli`: giả hoặc tệp npz newcharmorph) + `DuAn` → [`dung_nguoi`] (app chạy các tầng ở thợ nền,
//! chờ xong) → [`xuat_byte`] (bộ xuất glb/vrm/web) → ghi tệp mới (không bao giờ ghi đè).
//! Nguồn giả (`NguonCli::Gia`) = người VRM giả `xuong_vrm::gia::nhan_vat_a` + 7 động tác thật của DONG: TẦNG GIẢ
//! (không có da/mặt thật), chỉ để chạy được luồng khi chưa có dữ liệu nhân vật.
use crate::ghep::{self, dong_clip::KhoClipDong, xuat};
use crate::gia_ghep::MayNguoiCoDinh;
use crate::kieu::{DuAn, TangId};
use crate::kieu_ghep::NguonGhep;
use crate::{tep, ung_dung::UngDungXuong};
use std::path::{Path, PathBuf};
use std::time::Duration;
use crate::kieu_ghep::KhoClip;
use xuong_kieu::kieu::{ChuyenDong, NhanVat, TuyChonDung};
pub use crate::xuat_cli_kieu::*;
use xuong_xuat::kieu::{KetQuaXuat, ThemVrm};

/// Chọn nguồn: `--nguon` thắng; không có thì `mac_dinh` (biến `XUONG_NGUON_MAC_DINH`); không có nữa thì chỉ chấp nhận khi
/// `cho_gia`, còn không → lỗi (không âm thầm dùng người giả).
pub fn chon_nguon(nguon: Option<&Path>, mac_dinh: Option<&Path>, cho_gia: bool) -> Result<NguonCli, LoiXuatCli> {
    if let Some(p) = nguon.or(mac_dinh) {
        return Ok(NguonCli::Tep(p.to_path_buf()));
    }
    if cho_gia {
        return Ok(NguonCli::Gia);
    }
    Err(LoiXuatCli::DauVaoSai("không có nguồn nhân vật: truyền --nguon <tệp.npz> hoặc --gia (người giả, tầng giả)".into()))
}

/// Nguồn giả: người VRM giả + 7 động tác thật của DONG (xem đầu tệp).
pub fn nguon_gia() -> NguonGhep {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let khung = nv.khung.clone();
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), "giả: người VRM nguoi_gia_a (tầng giả)");
    n.clip = Box::new(KhoClipDong::moi(Some(&khung)));
    n
}

/// `NguonCli` → `NguonGhep` (có đặt `tuy_chon` nếu cho).
pub fn nguon_ghep(nguon: &NguonCli, tuy_chon: Option<TuyChonDung>) -> Result<NguonGhep, LoiXuatCli> {
    let mut n = match nguon {
        NguonCli::Gia => nguon_gia(),
        NguonCli::Tep(p) if !p.is_file() => return Err(LoiXuatCli::KhongThay(format!("tệp nguồn: {}", p.display()))),
        NguonCli::Tep(p) => ghep::nguon_tu_tep(p).map_err(LoiXuatCli::Nap)?,
    };
    if let Some(t) = tuy_chon {
        n.tuy_chon = t;
    }
    Ok(n)
}

/// Dựng người bằng đúng các tầng của app (không cửa sổ): chạy `du_an` trên nguồn `n`, chờ xong.
pub fn dung_nguoi(n: NguonGhep, du_an: DuAn) -> Result<NguoiDung, LoiXuatCli> {
    let mo_ta = n.mo_ta.clone();
    let mut u = UngDungXuong::moi_ghep(n, None);
    let cu = std::mem::replace(&mut u.du_an, du_an);
    u.danh_dau_khac(&cu);
    u.gui_tho();
    if !u.cho_tinh_xong(Duration::from_secs(HAN_TINH_GIAY)) {
        return Err(LoiXuatCli::Tinh(format!("quá {HAN_TINH_GIAY} giây chưa tính xong")));
    }
    if let Some(t) = [TangId::Than, TangId::Xuong, TangId::Dong].into_iter().find(|t| u.bi_loi.contains(t)) {
        let chi_tiet = u.nhat_ky.xem().loi.iter().rev().find(|d| d.tang == Some(t)).map(|d| d.noi_dung.clone());
        return Err(LoiXuatCli::Tinh(format!("tầng {t:?}: {}", chi_tiet.unwrap_or_else(|| "lỗi (không rõ)".into()))));
    }
    // nhân vật đã gộp tóc/áo của dự án (nếu có); lưu ý (lưới thiếu da…) in ra stderr, không làm hỏng xuất
    let (nhan_vat, _, luu_y) = u.du_lieu_xuat_kem().map_err(LoiXuatCli::Tinh)?;
    luu_y.iter().for_each(|l| eprintln!("lưu ý: {l}"));
    let nhan_vat = std::sync::Arc::unwrap_or_clone(nhan_vat);
    let chuyen_dong = u.kho.get(&TangId::Dong).and_then(|k| k.du_lieu.chuyen_dong.as_deref().cloned());
    Ok(NguoiDung { nhan_vat, chuyen_dong, nguon: mo_ta })
}

/// Sinh lại chuyển động của động tác `clip` trên khung của `nv` (cần khi khung đổi sau khi dựng, vd thêm xương phụ làm đổi
/// số xương: chuyển động cũ không còn khớp khung mới).
pub fn sinh_chuyen_dong(nv: &NhanVat, clip: &str) -> Result<ChuyenDong, LoiXuatCli> {
    let mut kho = KhoClipDong::moi(None);
    kho.chuyen_dong(clip, nv).map(|c| (*c).clone()).map_err(LoiXuatCli::Tinh)
}

/// Xuất `nguoi` ra byte bằng bộ `dang` (cùng bộ xuất của nút giao diện).
pub fn xuat_byte(dang: DangCli, nguoi: &NguoiDung, k: u8, them: Option<&ThemVrm>) -> Result<KetQuaXuat, LoiXuatCli> {
    let cd: Vec<ChuyenDong> = nguoi.chuyen_dong.iter().cloned().collect();
    xuat::xuat_byte_voi(dang.ten(), &nguoi.nhan_vat, &cd, them, k).map_err(LoiXuatCli::Xuat)
}

/// Đọc `vao` thành (nguồn cần dùng, dự án): xem `YeuCauXuat::vao`.
fn doc_vao(yc: &YeuCauXuat) -> Result<(NguonCli, DuAn), LoiXuatCli> {
    let mac_dinh = std::env::var_os("XUONG_NGUON_MAC_DINH").filter(|s| !s.is_empty()).map(PathBuf::from);
    let duoi = yc.vao.to_ascii_lowercase();
    if yc.vao == "gia" {
        return Ok((NguonCli::Gia, DuAn::default()));
    }
    let p = Path::new(&yc.vao);
    if !p.is_file() {
        return Err(LoiXuatCli::KhongThay(format!("tệp vào: {}", p.display())));
    }
    if duoi.ends_with(".npz") {
        if yc.nguon.is_some() {
            return Err(LoiXuatCli::DauVaoSai("vào đã là tệp .npz: bỏ --nguon".into()));
        }
        return Ok((NguonCli::Tep(p.to_path_buf()), DuAn::default()));
    }
    if duoi.ends_with(".json") {
        let du_an = tep::mo(p).map_err(|e| LoiXuatCli::Nap(e.to_string()))?;
        return Ok((chon_nguon(yc.nguon.as_deref(), mac_dinh.as_deref(), yc.gia)?, du_an));
    }
    Err(LoiXuatCli::DauVaoSai(format!("vào \"{}\": cần `gia`, tệp .npz (nguồn) hoặc tệp dự án .xuong.json", yc.vao)))
}

/// `xuong xuat`: đọc vào, dựng người, xuất, ghi tệp MỚI (đích có sẵn → `DaCoTep`, không đổi gì).
pub fn xuat(yc: &YeuCauXuat) -> Result<KetQuaXuatCli, LoiXuatCli> {
    if xuat::la_ten_thiet_bi(&yc.ra) {
        return Err(LoiXuatCli::DauVaoSai(format!("đích `{}` trùng tên thiết bị của Windows (CON/PRN/AUX/NUL/COMn/LPTn)", yc.ra.display())));
    }
    if let Some(xau) = xuat::ten_co_ky_tu_cam(&yc.ra) {
        return Err(LoiXuatCli::DauVaoSai(format!("đích `{}`: tên có ký tự cấm của Windows ở \"{xau}\" (: * ? \" < > | hoặc ký tự điều khiển)", yc.ra.display())));
    }
    if yc.ra.exists() {
        return Err(LoiXuatCli::DaCoTep(yc.ra.clone()));
    }
    let (nguon, mut du_an) = doc_vao(yc)?;
    if let Some(c) = &yc.clip {
        du_an.clip = Some(c.clone());
    }
    let nguoi = dung_nguoi(nguon_ghep(&nguon, None)?, du_an)?;
    let kq = xuat_byte(yc.dang, &nguoi, yc.k, None)?;
    xuat::ghi_tep(&yc.ra, &kq.byte, false).map_err(|e| {
        if yc.ra.exists() { LoiXuatCli::DaCoTep(yc.ra.clone()) } else { LoiXuatCli::Ghi(e) }
    })?;
    Ok(KetQuaXuatCli { ra: yc.ra.clone(), so_byte: kq.byte.len(), dang: yc.dang, nguon: nguoi.nguon, canh_bao: kq.canh_bao })
}
