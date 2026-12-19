//! Kho quần áo THẬT (cài `KhoVai`): 3 bộ chuẩn của VAI (`vay_xanh_mu`, `do_chien`, `bo_cong_so`) đọc từ
//! `<gốc>/quan_ao` (`_ket_qua.json` + GLB) rồi mặc lên thân theo ĐÚNG đường đã kiểm của VAI
//! (`xuong_vai::mac_nghi::mac_nghi_co_da` = `mac_nghi` + da từng mảnh; da gộp trả qua `KhoVai::da`).
//! Lười: `moi()` không đọc tệp; GLB nạp lần đầu `mac` rồi nhớ theo id; lưới đã mặc nhớ theo (id, thân).
//! Bộ đã mặc cấp qua `KhoVai::bo_da_mac` cho áo đung đưa của app (`ung_dung_ao_song.rs`).
//! CHƯA: `mo_phong` bỏ qua, không theo tư thế, không màu/vật liệu (chỉ UV), có thể còn xuyên.
use super::vai_glb::DocGlbApp;
use crate::kieu::LuoiVe;
use crate::kieu_ghep::KhoVai;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_bang::kieu::MonDoXem;
use xuong_kieu::kieu::{phap_tuyen, Da, NhanVat, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::{BoDo, KhoDo, ThanMac};
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::nap_kho::{doc_ket_qua, KhoThuMuc};

/// (id, tên hiện) của 3 bộ chuẩn.
const BO: [(&str, &str); 3] = [("vay_xanh_mu", "Váy xanh mũ"), ("do_chien", "Đồ chiến"), ("bo_cong_so", "Bộ công sở")];

/// Kho vải thật trên thư mục gốc dự án.
pub struct KhoVaiThat {
    goc: PathBuf,
    /// Bộ đã đọc từ GLB + cao người mặc gốc, theo id.
    bo: HashMap<String, (BoDo, Option<f32>)>,
    /// Lưới đã mặc theo id, kèm thân đã dùng (thân đổi → mặc lại) và da gộp từ các mảnh (miền cấp).
    da_mac: HashMap<String, (Vec<Vec3>, LuoiVe, Option<Da>, Arc<BoDo>)>,
}

impl KhoVaiThat {
    /// `goc` = thư mục gốc dự án (chứa `quan_ao/`). Không đọc tệp.
    pub fn moi(goc: PathBuf) -> Self {
        KhoVaiThat { goc, bo: HashMap::new(), da_mac: HashMap::new() }
    }

    /// Đọc bộ `id` (chỉ mục của nó trong json) qua `KhoThuMuc::nap` (có `kiem_khop`).
    fn nap(&self, id: &str) -> Result<(BoDo, Option<f32>), String> {
        let thu_muc = self.goc.join("quan_ao");
        let duong = thu_muc.join("_ket_qua.json");
        let s = std::fs::read_to_string(&duong).map_err(|e| format!("{}: {e}", duong.display()))?;
        let muc = doc_ket_qua(&s)?.into_iter().filter(|m| m.ten == id).collect();
        let kho = KhoThuMuc { goc: thu_muc, muc, doc: Box::new(DocGlbApp), so_bo_loai: 0 };
        let bo = kho.nap(id)?;
        let g: Value = serde_json::from_str(&s).map_err(|e| format!("_ket_qua.json: {e}"))?;
        let cao = g["bo"]
            .as_array()
            .and_then(|a| a.iter().find(|o| o["bo"].as_str() == Some(id)))
            .and_then(|o| o["cao_nguoi_m"].as_f64())
            .map(|x| x as f32);
        Ok((bo, cao))
    }
}

/// Gộp da (CSR) các mảnh theo đúng thứ tự `gop`. Mảnh nào thiếu da / sai số đỉnh → `None` (app tự chuyển cả lưới).
fn gop_da(bo: &BoDo) -> Option<Da> {
    let mut d = Da { con_tro: vec![0], ..Default::default() };
    for m in &bo.manh {
        let md = m.da.as_ref().filter(|x| x.con_tro.len() == m.dinh.len() + 1)?;
        let (a, b) = (md.con_tro[0], md.con_tro[m.dinh.len()]);
        let dau = d.xuong.len() as u32;
        d.con_tro.extend(md.con_tro[1..].iter().map(|c| c - a + dau));
        d.xuong.extend_from_slice(&md.xuong[a as usize..b as usize]);
        d.trong_so.extend_from_slice(&md.trong_so[a as usize..b as usize]);
    }
    Some(d)
}

/// Gộp các mảnh thành một lưới; pháp tuyến dựng lại; UV chỉ giữ khi mọi mảnh đủ UV.
fn gop(bo: &BoDo) -> Result<LuoiVe, String> {
    let du_uv = bo.manh.iter().all(|m| m.uv.len() == m.dinh.len());
    let mut l = LuoiVe { uv: du_uv.then(Vec::new), ..Default::default() };
    for m in &bo.manh {
        let n = m.dinh.len() as u32;
        if m.tam.iter().flatten().any(|&i| i >= n) {
            return Err(format!("mảnh {}: chỉ số tam giác vượt số đỉnh", m.ten));
        }
        let dau = l.vi_tri.len() as u32;
        l.vi_tri.extend_from_slice(&m.dinh);
        l.tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
        if let Some(uv) = l.uv.as_mut() {
            uv.extend_from_slice(&m.uv);
        }
    }
    phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
    Ok(l)
}

impl KhoVai for KhoVaiThat {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        BO.iter().map(|(id, ten)| MonDoXem { id: (*id).into(), ten: (*ten).into(), lop: "ngoai".into(), dang_mac: false }).collect()
    }

    fn mac(&mut self, id: &str, nv: &NhanVat, dinh_than: &[Vec3], _mo_phong: bool) -> Result<LuoiVe, String> {
        if !BO.iter().any(|b| b.0 == id) {
            return Err(format!("không có món đồ \"{id}\""));
        }
        if dinh_than.len() != nv.dinh.len() {
            return Err(format!("thân {} đỉnh ≠ nhân vật {} đỉnh", dinh_than.len(), nv.dinh.len()));
        }
        if let Some((d, l, ..)) = self.da_mac.get(id) {
            if d.as_slice() == dinh_than {
                return Ok(l.clone());
            }
        }
        let da = nv.da.as_ref().ok_or("nhân vật chưa có da")?;
        if !self.bo.contains_key(id) {
            let b = self.nap(id)?;
            self.bo.insert(id.into(), b);
        }
        let (goc, cao) = self.bo.get(id).ok_or("mất bộ đã nạp")?;
        let than = ThanMac { dinh: dinh_than, tam: &nv.tam, khung: &nv.khung, da, moc: &[] };
        let kc = KcHop::moi(dinh_than, &nv.tam, 1e-6);
        let (moi, _hong) = mac_nghi_co_da(goc.clone(), &than, &kc, *cao);
        let l = gop(&moi)?;
        self.da_mac.insert(id.into(), (dinh_than.to_vec(), l.clone(), gop_da(&moi), Arc::new(moi)));
        Ok(l)
    }

    fn da(&self, id: &str) -> Option<Da> {
        self.da_mac.get(id)?.2.clone()
    }

    fn bo_da_mac(&self, id: &str) -> Option<Arc<BoDo>> {
        Some(self.da_mac.get(id)?.3.clone())
    }
}
