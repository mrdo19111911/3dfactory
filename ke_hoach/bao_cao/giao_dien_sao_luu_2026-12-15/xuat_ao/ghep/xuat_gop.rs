//! Xuất kèm tóc/áo/biểu cảm (G6): lưới Toc/Vai (tư thế nghỉ + da `du_lieu.da_luoi`) → `xuong_xuat::kieu::LuoiPhu` →
//! `xuong_xuat::phu::gop_phu` (thân giữ chỉ số đỉnh 0..N, mỗi lưới phụ một primitive chung skin, màu phẳng theo loại);
//! biểu cảm VRM từ `xuong_vrm::bieu_cam_arkit::tu_arkit` (preset + custom theo các hình ARKit có trong lưới).
use crate::kieu::{LuoiVe, TangId};
use crate::ngoai_hinh::NgoaiHinh;
use xuong_kieu::kieu::{Anh, CheDoAlpha, Da, LoaiBe, MoTaVatLieu, NhanVat, NhomLuoi};
use xuong_toc::toc_the_kieu::AnhToc;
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

const ANH_TOC: &str = "anh_toc";
const GHI_CONG: &str = "ghi_cong_toc";
const DO_LOT: &str = "mau_do_lot";

/// Gửi ảnh sợi (đã nhuộm đúng màu đang hiện) và ghi công của kiểu tóc theo nhân vật, như màu của `xuat_mat::chia`.
/// `ghi_chu` là chuỗi nên mỗi byte PNG thành một ký tự U+0000..U+00FF.
pub fn kem_toc(nv: &mut NhanVat, anh: &AnhToc, n: &NgoaiHinh, ghi_cong: Option<String>) -> Result<(), String> {
    let v = crate::canh::vl_toc(Some((0, anh)), n);
    let png = xuong_anh::png::ghi_png(&anh.nhuom(v.mau, v.soi)).map_err(|e| format!("{e:?}"))?;
    nv.ghi_chu.insert(ANH_TOC.into(), png.into_iter().map(char::from).collect());
    nv.ghi_chu.extend(ghi_cong.map(|g| (GHI_CONG.to_owned(), g)));
    Ok(())
}

/// Gửi màu đồ lót (lưới áo đầu tiên của `nv` đã gộp) theo nhân vật.
pub fn kem_do_lot(nv: &mut NhanVat, mau: [f32; 3]) {
    nv.ghi_chu.insert(DO_LOT.into(), serde_json::json!(mau).to_string());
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
    let (mut vl, mut anh) = mau.as_ref().map(super::xuat_mat::vat_lieu).unwrap_or_default();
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
        if let (LoaiBe::Toc, Some(png)) = (g.loai, nv.ghi_chu.get(ANH_TOC)) {
            v.anh_mau = Some(anh.len() as u32);
            (v.mau_goc, v.alpha) = ([1.0; 4], CheDoAlpha::Cat(0.4));
            anh.push(Anh::Ma { byte: png.chars().map(|c| c as u8).collect(), mime: "image/png".into() });
        }
        if let (LoaiBe::Toc, Some(g)) = (g.loai, nv.ghi_chu.get(GHI_CONG)) {
            v.ten = format!("toc — {g}");
        }
    }
    let lot = nv.ghi_chu.get(DO_LOT).and_then(|s| serde_json::from_str::<[f32; 3]>(s).ok());
    if let (Some([r, g, b]), Some(n)) = (lot, nv.nhom.iter().find(|g| matches!(g.loai, LoaiBe::Vai))) {
        vl[n.vat_lieu as usize].mau_goc = [r, g, b, 1.0];
    }
    (vl, anh)
}

/// Biểu cảm VRM cho `nv` (chỉ bind tới hình có trong `nv.hinh`).
pub fn bieu_cam_vrm(nv: &NhanVat) -> Vec<BieuCamVrm> {
    xuong_vrm::bieu_cam_arkit::tu_arkit(&nv.hinh)
}
