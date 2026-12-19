//! Đọc GLB → `KetQuaDoc` (chuyển từ `xuong-xem/src/doc`, ra kiểu lõi `xuong_kieu`).
//!   mod      — mở byte/tệp bằng crate gltf, ghép kết quả      kiem  — kiểm bộ đệm/accessor/thưa/kiểu trước khi đọc
//!   xuong    — khung xương (cha trước con), ten — tên + VRM  luoi  — gộp primitive (+ da.rs, hinh.rs)
//!   hoat     — hoạt ảnh lấy mẫu đều (+ hoat_kenh.rs)         vat_lieu + anh — vật liệu PBR, ảnh nhúng (XUAT-8.2)
//!   chi_so   — kiểm chỉ số JSON thô (chặn panic của gltf)
//!   manh     — từng primitive thành `ManhDoc` (không gộp), duyệt scene, ma trận thế giới (XUAT-8.2)
//! Giới hạn: chỉ skin ĐẦU TIÊN làm khung; lưới gắn skin khác đổi chỉ số qua nút; gộp mọi nút có lưới, không
//! xét scene. Mọi file hỏng/cắt cụt → `Err`, không panic, không cấp phát theo số đọc từ JSON mà chưa kiểm.
mod anh;
mod chi_so;
mod da;
mod hinh;
mod hoat;
mod hoat_kenh;
mod kiem;
mod luoi;
mod manh;
mod ten;
mod vat_lieu;
mod xuong;

use crate::kieu::{BoDoc, KetQuaDoc, LoiGlb, MoTaVatLieu, NhanVat, Value};
use std::path::Path;

/// Tệp đã mở: tài liệu glTF, các bộ đệm nhị phân, JSON thô (lấy `extras.targetNames`, VRM).
pub(crate) struct Tep {
    pub tai_lieu: gltf::Document,
    pub bo_dem: Vec<gltf::buffer::Data>,
    pub json: Value,
}

/// Mở byte GLB/glTF (bộ đệm ngoài theo uri không hỗ trợ khi đọc từ byte) rồi kiểm toàn bộ accessor.
/// Thứ tự: chỉ số trên JSON thô (chặn panic của gltf) → mở không validate → validate (bỏ qua accessor không view).
fn mo(byte: &[u8]) -> Result<Tep, LoiGlb> {
    let json = if byte.starts_with(b"glTF") {
        crate::tach::tach(byte)?.json
    } else {
        serde_json::from_slice(byte).map_err(|e| LoiGlb::JsonHong(e.to_string()))?
    };
    chi_so::kiem_chi_so(&json)?;
    let gltf::Gltf { document, blob } = gltf::Gltf::from_slice_without_validation(byte).map_err(|e| LoiGlb::Doc(e.to_string()))?;
    chi_so::kiem_gltf(&document)?;
    let bo_dem = gltf::import_buffers(&document, None, blob).map_err(|e| LoiGlb::Doc(e.to_string()))?;
    let t = Tep { tai_lieu: document, bo_dem, json };
    kiem::kiem_tep(&t).map_err(|e| LoiGlb::DauVaoSai(format!("tệp hỏng: {e}")))?;
    Ok(t)
}

pub(crate) fn doc(byte: &[u8]) -> Result<KetQuaDoc, LoiGlb> {
    let t = mo(byte)?;
    let mut canh_bao = Vec::new();
    let k = xuong::doc_khung(&t, &mut canh_bao)?;
    let l = luoi::doc_luoi(&t, &k, &mut canh_bao)?;
    let hoat_anh = hoat::doc_hoat_anh(&t, &k, &l, &mut canh_bao)?;
    let (mut vat_lieu, anh) = vat_lieu::doc_vat_lieu(&t, &mut canh_bao)?;
    let mut l = l;
    // Primitive không có vật liệu → vật liệu mặc định thêm CUỐI danh sách (không trỏ nhầm vật liệu 0).
    if l.nhom.iter().any(|g| g.vat_lieu == luoi::MAC_DINH) {
        let so = vat_lieu.len() as u32;
        vat_lieu.push(MoTaVatLieu { ten: "mac_dinh".into(), ..Default::default() });
        l.nhom.iter_mut().filter(|g| g.vat_lieu == luoi::MAC_DINH).for_each(|g| g.vat_lieu = so);
    }
    let nhan_vat = NhanVat {
        dinh: l.dinh,
        tam: l.tam,
        uv: l.uv,
        phap: l.phap,
        nhom: l.nhom,
        khung: k.khung,
        da: l.da,
        hinh: l.hinh,
        ..Default::default()
    };
    Ok(KetQuaDoc { nhan_vat, hoat_anh, vat_lieu, anh, canh_bao })
}

/// Đọc theo mảnh (xem `kieu::BoDoc`): khung xương + từng primitive + vật liệu + ảnh.
pub(crate) fn doc_bo(byte: &[u8]) -> Result<BoDoc, LoiGlb> {
    let t = mo(byte)?;
    let mut canh_bao = Vec::new();
    let k = xuong::doc_khung(&t, &mut canh_bao)?;
    let manh = manh::doc_manh(&t, &k, &mut canh_bao)?;
    let (vat_lieu, anh) = vat_lieu::doc_vat_lieu(&t, &mut canh_bao)?;
    Ok(BoDoc { manh, vat_lieu, anh, khung: k.khung, canh_bao })
}

pub(crate) fn doc_tep(duong: &Path) -> Result<KetQuaDoc, LoiGlb> {
    let byte = std::fs::read(duong).map_err(|e| LoiGlb::Doc(format!("không mở được {}: {e}", duong.display())))?;
    let mut kq = doc(&byte)?;
    kq.nhan_vat.ten = duong.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(kq)
}
