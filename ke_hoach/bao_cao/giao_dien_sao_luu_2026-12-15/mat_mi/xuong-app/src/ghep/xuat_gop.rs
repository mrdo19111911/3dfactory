//! Xuất kèm tóc/áo/biểu cảm (G6): lưới Toc/Vai (tư thế nghỉ + da `du_lieu.da_luoi`) → `xuong_xuat::kieu::LuoiPhu` →
//! `xuong_xuat::phu::gop_phu` (thân giữ chỉ số đỉnh 0..N, mỗi lưới phụ một primitive chung skin, màu phẳng theo loại);
//! biểu cảm VRM từ `xuong_vrm::bieu_cam_arkit::tu_arkit` (preset + custom theo các hình ARKit có trong lưới).
use crate::kieu::LuoiVe;
use xuong_kieu::kieu::{Da, LoaiBe, MoTaVatLieu, NhanVat};
use xuong_xuat::kieu::{BieuCamVrm, LuoiPhu};

/// Vật liệu màu phẳng của một loại lưới (da thân = vật liệu mặc định của bộ xuất).
fn vat_lieu_loai(loai: LoaiBe) -> MoTaVatLieu {
    let (ten, mau) = match loai {
        LoaiBe::Toc => ("toc", [0.08, 0.05, 0.03, 1.0]),
        LoaiBe::Vai => ("vai", [0.25, 0.35, 0.60, 1.0]),
        _ => return xuong_xuat::vat_lieu::mac_dinh(),
    };
    MoTaVatLieu { ten: ten.into(), loai, mau_goc: mau, nham: 0.8, hai_mat: true, ..Default::default() }
}

/// Gộp thân + lưới phụ (loại Toc/Vai, lưới, da theo khung thân). Trả (nhân vật đã gộp, vật liệu cho `GoiXuat::vat_lieu`).
/// `phu` rỗng → nguyên thân + vật liệu rỗng (byte xuất như cũ).
pub fn gop_xuat(nv: &NhanVat, phu: &[(LoaiBe, &LuoiVe, &Da)]) -> Result<(NhanVat, Vec<MoTaVatLieu>), String> {
    let ds: Vec<LuoiPhu> = phu
        .iter()
        .enumerate()
        .map(|(i, (loai, l, da))| LuoiPhu {
            ten: format!("{}_{i}", if matches!(loai, LoaiBe::Toc) { "toc" } else { "ao" }),
            dinh: l.vi_tri.clone(),
            tam: l.tam.clone(),
            uv: l.uv.clone(),
            da: (*da).clone(),
            vat_lieu: vat_lieu_loai(*loai),
        })
        .collect();
    xuong_xuat::phu::gop_phu(nv, &[], &ds).map_err(|e| e.to_string())
}

/// Vật liệu để xuất `nv`: có nhóm Toc/Vai (đã `gop_xuat`) → mỗi chỉ số vật liệu một màu phẳng theo loại của nhóm (như
/// `gop_xuat` trả); không có → rỗng (bộ xuất dùng mặc định, byte như cũ).
pub fn vat_lieu_cho(nv: &NhanVat) -> Vec<MoTaVatLieu> {
    if !nv.nhom.iter().any(|g| matches!(g.loai, LoaiBe::Toc | LoaiBe::Vai)) {
        return Vec::new();
    }
    let n = nv.nhom.iter().map(|g| g.vat_lieu as usize + 1).max().unwrap_or(0);
    let mut vl = vec![xuong_xuat::vat_lieu::mac_dinh(); n];
    for g in &nv.nhom {
        vl[g.vat_lieu as usize] = vat_lieu_loai(g.loai);
    }
    vl
}

/// Biểu cảm VRM cho `nv` (chỉ bind tới hình có trong `nv.hinh`).
pub fn bieu_cam_vrm(nv: &NhanVat) -> Vec<BieuCamVrm> {
    xuong_vrm::bieu_cam_arkit::tu_arkit(&nv.hinh)
}
