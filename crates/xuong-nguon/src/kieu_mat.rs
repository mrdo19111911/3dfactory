//! Kiểu dữ liệu mặt/mốc NGUỒN cấp cho MẶT (NGUON-7.1, 7.2; `ke_hoach/yeu_cau/mat_gui_nguon.md`).
//!
//! `NhomTrongSo`, `KhopRigify` nay ở LÕI (`xuong_kieu::nhom_dinh`), chỉ xuất lại ở đây. Mọi toạ độ ĐÃ ở hệ glTF.

use std::path::PathBuf;
use xuong_kieu::kieu::{Hinh, KhopDinh, NhomLuoi};
pub use xuong_kieu::kieu::{KhopRigify, NhomTrongSo};

/// Một mốc có tên (mốc mặt hoặc mốc thân): vị trí = `khop.vi_tri(lưới)` nên đi theo thanh trượt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MocCoTen {
    pub ten: String,
    pub khop: KhopDinh,
}

/// Các tệp nguồn của dữ liệu mặt (golden `KHOA_MAT.md`). Khớp mặt lấy từ `NcmNhanVat.xuong` (antonia_e).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NguonMat {
    /// Thư mục CharMorph gốc `…/characters/Antonia` (morphs/L3.npz, weights/rigify.npz, faces.npy).
    pub thu_muc_cm: PathBuf,
    /// `thu_vien_net/ra/truot1/mau.npz` (moc_ten, moc_chi_so, meta.dinh_goc).
    pub tep_moc: PathBuf,
}

/// Dữ liệu mặt (NGUON-7.1), đã đổi trục sang glTF.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuLieuMat {
    /// 33 hình L3 (tên giữ nguyên: `UprLidDnLeft`, `SmileLeft`…, gồm cả ToeCurl/ToeSpread), delta hệ glTF,
    /// giữ mọi ô kể cả delta 0, thứ tự tệp.
    pub l3: Vec<Hinh>,
    /// 93 nhóm trọng số vùng đầu, KHÔNG gộp vào `head`, thứ tự tệp, giữ ô trọng số 0.
    pub nhom: NhomTrongSo,
    /// 128 khớp mặt `joint_<xương>_head/_tail` (từ antonia_e), trọng số f32, lech hệ glTF.
    pub khop: KhopRigify,
    /// Hoán vị tam giác: tam giác mới thứ k = `nv.tam[thu_tu_tam[k]]`, để mỗi vật liệu là một khoảng liền.
    pub thu_tu_tam: Vec<u32>,
    /// Nhóm lưới theo mảnh (khoảng trên thứ tự `thu_tu_tam`, nhóm rỗng vẫn có); mỗi tam giác thuộc đúng 1 nhóm.
    pub nhom_luoi: Vec<NhomLuoi>,
    /// Ô vật liệu nguồn (16 ô `materials` của config.yaml), chỉ số = `NhomLuoi::vat_lieu`.
    pub ten_vat_lieu: Vec<String>,
    /// true = vật liệu SUY RA (thành phần liên thông + trọng số răng/lưỡi), chưa phải material_index thật.
    pub vat_lieu_suy: bool,
    /// 48 mốc mặt (KhopDinh 1 đỉnh, w = 1, lech 0).
    pub moc: Vec<MocCoTen>,
    /// 8 mốc ƯỚC LƯỢNG (mày, má) — ngoài 48.
    pub moc_uoc: Vec<MocCoTen>,
    pub canh_bao: Vec<String>,
}
