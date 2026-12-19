//! Xuất kèm tóc/áo/biểu cảm (G6): lưới Toc/Vai (tư thế nghỉ + da `du_lieu.da_luoi`) → `xuong_xuat::kieu::LuoiPhu` →
//! `xuong_xuat::phu::gop_phu` (thân giữ chỉ số đỉnh 0..N, mỗi lưới phụ một primitive chung skin, màu phẳng theo loại);
//! biểu cảm VRM từ `xuong_vrm::bieu_cam_arkit::tu_arkit` (preset + custom theo các hình ARKit có trong lưới).
use crate::kieu::{LuoiVe, TangId};
use xuong_kieu::kieu::{Anh, Da, LoaiBe, MoTaVatLieu, NhanVat, NhomLuoi};
use xuong_ve::kieu::VatLieu;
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
    xuong_xuat::phu::gop_phu(nv, &vat_lieu_cho(nv).0, &ds).map_err(|e| e.to_string())
}

/// Vật liệu để xuất `nv`: có nhóm Toc/Vai (đã `gop_xuat`) → mỗi chỉ số vật liệu một màu phẳng theo loại của nhóm (như
/// `gop_xuat` trả); không có → rỗng (bộ xuất dùng mặc định, byte như cũ). Nhân vật đã `xuat_mat::chia` → màu và ảnh
/// các bộ phận đứng trước, tóc lấy đúng màu đang hiện.
pub fn vat_lieu_cho(nv: &NhanVat) -> (Vec<MoTaVatLieu>, Vec<Anh>) {
    let mau = super::xuat_mat::ngoai_hinh_cua(nv);
    let (mut vl, anh) = mau.as_ref().map(super::xuat_mat::vat_lieu).unwrap_or_default();
    let phu = |g: &&NhomLuoi| matches!(g.loai, LoaiBe::Toc | LoaiBe::Vai);
    if !nv.nhom.iter().any(|g| phu(&g)) {
        return (vl, anh);
    }
    let n = nv.nhom.iter().map(|g| g.vat_lieu as usize + 1).max().unwrap_or(0);
    vl.resize(n, xuong_xuat::vat_lieu::mac_dinh());
    for (i, g) in nv.nhom.iter().filter(phu).enumerate() {
        let v = &mut vl[g.vat_lieu as usize];
        *v = vat_lieu_loai(g.loai);
        // lưới tóc đứng trước áo nên i = số thứ tự lưới tóc của tầng Toc
        if let (LoaiBe::Toc, Some(n)) = (g.loai, &mau) {
            if let Some(VatLieu::Toc(t)) = crate::canh::vat_lieu_cua(TangId::Toc, i, n, None) {
                v.mau_goc = [t.mau[0], t.mau[1], t.mau[2], 1.0];
            }
        }
    }
    (vl, anh)
}

/// Biểu cảm VRM cho `nv` (chỉ bind tới hình có trong `nv.hinh`).
pub fn bieu_cam_vrm(nv: &NhanVat) -> Vec<BieuCamVrm> {
    xuong_vrm::bieu_cam_arkit::tu_arkit(&nv.hinh)
}
