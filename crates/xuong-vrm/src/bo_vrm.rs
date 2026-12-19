//! XUAT-3.8 — bộ xuất "vrm": dựng lại chữ T, ráp các phần mở rộng, ghi GLB qua tầng "glb" + `extensions`.

use crate::bieu_cam::bieu_cam_json;
use crate::cat_xuong::{canh_bao_cat_vrm, cat_da_vrm, kiem_xuong_phu, K_VRM};
use crate::humanoid::humanoid;
use crate::kieu::{
    BoKhung, BoXuat, GoiXuat, KetQuaXuat, LoiXuat, MoRongVrm, ThemVrm, TuyChonXuat, Value, PHIEN_BAN_DAC_TA,
    TEN_MO_RONG_LO_XO, TEN_MO_RONG_VRM,
};
use crate::lo_xo::lo_xo_json_khung;
use crate::meta::{canh_bao_meta, meta_json};
use crate::nhin::{nguoi_dau_json, nhin_json, nhin_mac_dinh};
use crate::tu_the_t::ve_chu_t_lay;
use serde_json::{json, Map};
use std::time::Instant;
use xuong_kieu::kieu::{Da, NhanVat};
use xuong_xuat::bo_glb::BoXuatGlb;
use xuong_xuat::cat_da::dong_goi;
use xuong_xuat::kieu::CachGhiHinh;

#[path = "bo_vrm_gan.rs"]
mod gan;

/// Bộ xuất "vrm" (VRM 1.0). Dùng qua `Box<dyn BoXuat>` / `KhoBoXuat`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoXuatVrm;

impl BoXuat for BoXuatVrm {
    fn ten(&self) -> &'static str {
        "vrm"
    }

    fn duoi(&self) -> &'static str {
        "vrm"
    }

    /// Cần `goi.vrm` = Some (None → `LoiXuat::DauVaoSai`). Thứ tự: `tu_the_t::ve_chu_t` → GLB như bộ "glb" →
    /// `mo_rong_vrm` → gắn `extensionsUsed` + `extensions`. Cảnh báo khi `MetaVrm::con_giu_cho()`.
    /// LUÔN ghi da 4 xương/đỉnh (cắt theo luật miền DA, Σw = 1; k > 4 của người gọi bị bỏ qua + cảnh báo).
    ///
    /// Phụ thuộc XUAT-2.11 (`BoXuatGlb`): khi bộ đó còn là thân giả, lỗi `ChuaLam("XUAT-2.11")` được trả nguyên.
    ///
    /// Lỗi chặn: `ThieuGhiXuongPhu` (có xương phụ, thiếu `ghi_chu["xuong_phu"]`), `GhiXuongPhuHong` (ghi hỏng/không khớp).
    ///
    /// **XUAT-3.8 — pass:** kiem-vrm 0 lỗi trên người thật + 3 ca giả; khứ hồi GLB đạt; ghi ≤400 ms.
    fn xuat(&self, goi: &GoiXuat, tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat> {
        let bat_dau = Instant::now();
        let them = goi.vrm.ok_or_else(|| LoiXuat::DauVaoSai("bộ vrm cần GoiXuat::vrm = Some".into()))?;
        let nv = goi.nhan_vat;
        kiem_xuong_phu(nv)?; // có xương phụ mà thiếu/hỏng ghi luật → lỗi có kiểu, chặn xuất
        // Ép 4 xương/đỉnh: cắt da theo luật miền DA trên khung GỐC (ve_chu_t giữ nguyên da) rồi đóng gói K = 4 như tầng
        // "glb" (`cat_da::dong_goi`) → một bộ JOINTS_0/WEIGHTS_0. Phép cắt nặng (đa luồng) chạy SONG SONG với dựng chữ T +
        // ghi GLB: GLB ghi bằng da TẠM rỗng cùng số đỉnh (cùng bố cục JOINTS_0/WEIGHTS_0, không min/max, không phần cắt),
        // rồi vá đúng các byte đó bằng da đã cắt → trùng byte với ghi thẳng da đã cắt.
        std::thread::scope(|s| {
            let cat = nv.da.as_ref().map(|da| {
                s.spawn(move || {
                    let (da4, tk) = cat_da_vrm(da, &nv.khung);
                    (dong_goi(&da4, K_VRM as u8, nv.khung.so_xuong()), tk)
                })
            });
            let (nv_t, cd_t) = ve_chu_t_lay(sao_da_tam(nv), goi.chuyen_dong)?;
            let goi_t = GoiXuat { nhan_vat: &nv_t, chuyen_dong: &cd_t, ..*goi };
            let tc4 = TuyChonXuat { so_xuong_moi_dinh: K_VRM as u8, ..*tc };
            let mut kq = BoXuatGlb.xuat(&goi_t, &tc4)?;
            let ten_hinh: Vec<String> = if tc.hinh == CachGhiHinh::Bo {
                Vec::new()
            } else {
                nv_t.hinh.iter().map(|h| h.ten.clone()).collect()
            };
            let g = gan::mo(&kq.byte)?;
            let mr = mo_rong_vrm(&nv_t.khung, them, &ten_hinh, g.nut_luoi)?;
            let tk = match cat {
                Some(h) => {
                    let (dak, tk) = h.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
                    let dak = dak?;
                    gan::va_da(&mut kq.byte, &g, &dak)?;
                    kq.thong_ke.trong_so_cat_lon_nhat = dak.cat_lon_nhat;
                    tk
                }
                None => Default::default(),
            };
            kq.byte = gan::dong(std::mem::take(&mut kq.byte), g, &mr)?;
            kq.thong_ke.co_tep = kq.byte.len() as u64;
            kq.thong_ke.bo_qua.extend(mr.bo_qua);
            kq.canh_bao.extend(mr.canh_bao);
            kq.canh_bao.extend(canh_bao_cat_vrm(&tk, tc.so_xuong_moi_dinh));
            kq.thong_ke.mili_giay = bat_dau.elapsed().as_secs_f64() * 1000.0;
            Ok(kq)
        })
    }
}

/// Bản sao nhân vật cho tầng "glb" với da TẠM: cùng số đỉnh, mọi hàng rỗng (đóng gói thành bảng N×4 cùng cỡ với da
/// thật, không phần cắt); da thật được vá vào sau (`gan::va_da`). Không sao chép da gốc.
fn sao_da_tam(nv: &NhanVat) -> NhanVat {
    NhanVat {
        ten: nv.ten.clone(),
        dinh: nv.dinh.clone(),
        tam: nv.tam.clone(),
        uv: nv.uv.clone(),
        phap: nv.phap.clone(),
        nhom: nv.nhom.clone(),
        khung: nv.khung.clone(),
        da: nv.da.as_ref().map(|d| Da { con_tro: vec![0; d.con_tro.len()], xuong: Vec::new(), trong_so: Vec::new() }),
        hinh: nv.hinh.clone(),
        ghi_chu: nv.ghi_chu.clone(),
    }
}

/// Ráp `VRMC_vrm` (specVersion, meta, humanoid, expressions, lookAt, firstPerson) và `VRMC_springBone` (khi có
/// chuỗi lò xo) từ các module 3.2–3.6. `ten_hinh`/`nut_luoi` như `bieu_cam::bieu_cam_json`.
///
/// firstPerson lấy `them.nguoi_dau` (chỉ số nút glTF do người gọi chỉ định); rỗng → KHÔNG ghi `firstPerson`
/// (trường tuỳ chọn của VRM 1.0). lookAt lấy `them.nhin`, None → `nhin::nhin_mac_dinh`.
/// Cảnh báo phân cấp humanoid và cảnh báo meta vào `MoRongVrm::canh_bao` (KHÔNG vào `bo_qua`).
///
/// **XUAT-3.8** (phần ráp JSON, thử được không cần GLB).
pub fn mo_rong_vrm(khung: &BoKhung, them: &ThemVrm, ten_hinh: &[String], nut_luoi: u32) -> Result<MoRongVrm, LoiXuat> {
    let (hum, mut canh_bao) = humanoid(khung)?;
    canh_bao.extend(canh_bao_meta(&them.meta));
    let nhin = them.nhin.unwrap_or_else(|| nhin_mac_dinh(khung));
    let mut vrm = Map::new();
    vrm.insert("specVersion".into(), json!(PHIEN_BAN_DAC_TA));
    vrm.insert("meta".into(), meta_json(&them.meta)?);
    vrm.insert("humanoid".into(), hum);
    vrm.insert("expressions".into(), bieu_cam_json(&them.bieu_cam, ten_hinh, nut_luoi)?);
    vrm.insert("lookAt".into(), nhin_json(&nhin, khung)?);
    if !them.nguoi_dau.is_empty() {
        vrm.insert("firstPerson".into(), nguoi_dau_json(&them.nguoi_dau)?);
    }
    let lo_xo = match lo_xo_json_khung(&them.lo_xo, &them.va_cham, khung)? {
        Value::Null => None,
        v => Some(v),
    };
    Ok(MoRongVrm { vrmc_vrm: Value::Object(vrm), lo_xo, bo_qua: Vec::new(), canh_bao })
}

/// Tên hai phần mở rộng ghi vào `extensionsUsed` (theo thứ tự), tuỳ có lò xo hay không.
pub fn ten_mo_rong_dung(mr: &MoRongVrm) -> Vec<&'static str> {
    let mut v = vec![TEN_MO_RONG_VRM];
    if mr.lo_xo.is_some() {
        v.push(TEN_MO_RONG_LO_XO);
    }
    v
}

/// (THÊM, XUAT-3.8) Chỉ số nút lưới (nút đầu tiên có `mesh`) của GLB do bộ "glb" ghi — dùng làm `nut_luoi`.
pub fn tim_nut_luoi(byte_glb: &[u8]) -> Result<u32, LoiXuat> {
    gan::tach_glb(byte_glb).map(|(_, n)| n)
}

/// (THÊM, XUAT-3.8) Gắn `extensionsUsed` + `extensions` vào byte GLB, trả GLB mới. Không phụ thuộc XUAT-2.11.
pub fn gan_vao_glb(byte_glb: &[u8], mr: &MoRongVrm) -> Result<Vec<u8>, LoiXuat> {
    let (glb, _) = gan::tach_glb(byte_glb)?;
    gan::gan_mo_rong(glb, mr)
}
