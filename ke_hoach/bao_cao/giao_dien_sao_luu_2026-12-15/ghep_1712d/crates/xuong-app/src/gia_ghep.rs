//! Nguồn GIẢ cho phần ghép miền (GD-7.1, 7.3–7.6) — chạy + test từng tầng độc lập, KHÔNG nạp người thật.
//! - Thân: `xuong_kieu::gia::MayNguoiGia` (ống "cánh tay" 4 xương của lõi, 2 thanh) hoặc `MayNguoiCoDinh(nv)`
//!   bọc một nhân vật cố định (vd người giả VRM của `xuong_vrm::gia`).
//! - TẦNG GIẢ tóc (`KhoTocGia`): chỏm cầu đặt ở đầu xương "head" (không có thì ở đầu mút lưới theo +x).
//! - TẦNG GIẢ vải (`KhoVaiGia`): "áo" = vùng thân dời ra theo pháp tuyến 5 mm (mô phỏng bật: 10 mm, coi như vải
//!   phồng) — cùng tam giác với thân nên không xuyên theo cách dựng; đo bằng VAI-2.8 trong test.
//! - Clip giả (`KhoClipGia`): "gap_khuyu" = `xuong_kieu::gia::chuyen_dong_gia` (gập khuỷu 0→90°→0, 31 khung).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::{KhoClip, KhoToc, KhoVai, NguonGhep};
use std::sync::Arc;
use xuong_bang::kieu::{ClipXem, KieuTocXem, MonDoXem};
use xuong_kieu::kieu::gia::{chuyen_dong_gia, nhan_vat_gia, MayNguoiGia};
use xuong_kieu::kieu::{
    phap_tuyen, sang_hoat_anh, ChuyenDong, LoiKieu, MayHinhNguoi, NhanVat, TenVrm, ThanhTruot, TuyChonDung, Vec3,
};

/// Máy người không thanh trượt: luôn trả nhân vật `0`.
pub struct MayNguoiCoDinh(pub NhanVat);

impl MayHinhNguoi for MayNguoiCoDinh {
    fn thanh(&self) -> &[ThanhTruot] {
        &[]
    }
    fn gia_tri(&self, _k: usize) -> f32 {
        0.0
    }
    fn dat_thanh(&mut self, _k: usize, _x: f32) {}
    fn thanh_doi_xuong(&self, _k: usize) -> bool {
        false
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.0.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        ra.clear();
        ra.extend_from_slice(&self.0.dinh);
    }
    fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        Ok(self.0.clone())
    }
}

/// Tóc giả: 3 kiểu chỏm cầu khác bán kính.
#[derive(Default)]
pub struct KhoTocGia;

/// (id, tên, bán kính m) của 3 kiểu tóc giả.
const TOC: [(&str, &str, f32); 3] = [("toc_gia_ngan", "Ngắn (giả)", 0.06), ("toc_gia_vua", "Vừa (giả)", 0.08), ("toc_gia_dai", "Dài (giả)", 0.11)];

/// Tâm đặt tóc: đầu xương "head" (VRM) nếu có, không thì đỉnh có x lớn nhất.
fn tam_toc(nv: &NhanVat) -> Vec3 {
    if let Some(b) = nv.khung.vrm_xuong(TenVrm::Head) {
        return nv.khung.duoi(b);
    }
    nv.dinh.iter().copied().fold(None, |m: Option<Vec3>, p| Some(m.map_or(p, |m| if p.x > m.x { p } else { m }))).unwrap_or(Vec3::ZERO)
}

/// Chỏm cầu nửa trên (`vong` × `tang`), tâm `c`, bán kính `r`.
pub fn chom_cau(c: Vec3, r: f32, vong: u32, tang: u32) -> LuoiVe {
    let (mut vi_tri, mut phap, mut tam) = (Vec::new(), Vec::new(), Vec::new());
    for t in 0..=tang {
        let phi = t as f32 / tang as f32 * std::f32::consts::FRAC_PI_2;
        for v in 0..vong {
            let g = v as f32 / vong as f32 * std::f32::consts::TAU;
            let n = Vec3::new(phi.cos() * g.cos(), phi.sin(), phi.cos() * g.sin());
            vi_tri.push(c + n * r);
            phap.push(n);
        }
    }
    for t in 0..tang {
        for v in 0..vong {
            let (a, b) = (t * vong + v, t * vong + (v + 1) % vong);
            tam.push([a, b + vong, b]);
            tam.push([a, a + vong, b + vong]);
        }
    }
    LuoiVe { vi_tri, phap, uv: None, tam, dong: false }
}

impl KhoToc for KhoTocGia {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        TOC.iter().map(|(id, ten, _)| KieuTocXem { id: (*id).into(), ten: (*ten).into(), anh_nho: None }).collect()
    }
    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let (_, _, r) = TOC.iter().find(|t| t.0 == id).ok_or_else(|| format!("không có kiểu tóc \"{id}\""))?;
        Ok(vec![chom_cau(tam_toc(nv), *r, 16, 6)])
    }
}

/// Vải giả: (id, tên, lớp, vùng x [từ, tới) của thân).
const VAI: [(&str, &str, &str, f32, f32); 2] =
    [("tay_ao_gia", "Tay áo (giả)", "ngoai", f32::NEG_INFINITY, 0.42), ("gang_tay_gia", "Găng tay (giả)", "phu_kien", 0.55, f32::INFINITY)];
/// Độ dời áo ra khỏi thân (m) khi tắt / bật mô phỏng.
pub const DOI_VAI: (f32, f32) = (0.005, 0.010);

#[derive(Default)]
pub struct KhoVaiGia;

impl KhoVai for KhoVaiGia {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        VAI.iter().map(|v| MonDoXem { id: v.0.into(), ten: v.1.into(), lop: v.2.into(), dang_mac: false }).collect()
    }
    fn mac(&mut self, id: &str, nv: &NhanVat, dinh: &[Vec3], mo_phong: bool) -> Result<LuoiVe, String> {
        let v = VAI.iter().find(|v| v.0 == id).ok_or_else(|| format!("không có món đồ \"{id}\""))?;
        if dinh.len() != nv.dinh.len() {
            return Err(format!("thân {} đỉnh ≠ nhân vật {} đỉnh", dinh.len(), nv.dinh.len()));
        }
        let mut phap = Vec::new();
        phap_tuyen(dinh, &nv.tam, &mut phap);
        let doi = if mo_phong { DOI_VAI.1 } else { DOI_VAI.0 };
        let trong = |i: u32| (v.3..v.4).contains(&nv.dinh[i as usize].x);
        let mut moi = vec![u32::MAX; dinh.len()];
        let mut l = LuoiVe { vi_tri: Vec::new(), phap: Vec::new(), uv: None, tam: Vec::new(), dong: false };
        for t in nv.tam.iter().filter(|t| t.iter().all(|&i| trong(i))) {
            let t = t.map(|i| {
                if moi[i as usize] == u32::MAX {
                    moi[i as usize] = l.vi_tri.len() as u32;
                    l.vi_tri.push(dinh[i as usize] + phap[i as usize] * doi);
                    l.phap.push(phap[i as usize]);
                }
                moi[i as usize]
            });
            l.tam.push(t);
        }
        Ok(l)
    }
}

/// Clip giả của lõi trên nhân vật bất kỳ có xương "cang_tay"/"ban_tay" (thiếu thì là tư thế nghỉ).
pub struct KhoClipGia {
    dai: f32,
}

/// Tên clip giả.
pub const CLIP_GIA: &str = "gap_khuyu";
/// Số khung clip giả.
pub const SO_KHUNG_CLIP_GIA: usize = 31;

impl Default for KhoClipGia {
    fn default() -> Self {
        let nv = nhan_vat_gia(12, 25);
        KhoClipGia { dai: sang_hoat_anh(&nv, &chuyen_dong_gia(&nv, SO_KHUNG_CLIP_GIA)).dai_giay() }
    }
}

impl KhoClip for KhoClipGia {
    fn danh_muc(&self) -> Vec<ClipXem> {
        vec![ClipXem { ten: CLIP_GIA.into(), dai: self.dai }]
    }
    fn chuyen_dong(&mut self, ten: &str, nv: &NhanVat) -> Result<Arc<ChuyenDong>, String> {
        if ten != CLIP_GIA {
            return Err(format!("không có clip \"{ten}\""));
        }
        Ok(Arc::new(chuyen_dong_gia(nv, SO_KHUNG_CLIP_GIA)))
    }
}

impl NguonGhep {
    /// Toàn bộ nguồn giả: thân = `MayNguoiGia` của lõi (trait thật, dữ liệu giả) + tóc/vải/clip giả.
    pub fn gia() -> Self {
        Self::gia_voi(Box::new(MayNguoiGia::moi()), "giả: ống cánh tay của lõi (MayNguoiGia)")
    }

    /// Nguồn giả với máy người tuỳ ý (vd `MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())`).
    pub fn gia_voi(may: Box<dyn MayHinhNguoi + Send>, mo_ta: &str) -> Self {
        NguonGhep {
            mo_ta: mo_ta.into(),
            may_nguoi: may,
            tuy_chon: TuyChonDung::default(),
            toc: Box::new(KhoTocGia),
            vai: Box::new(KhoVaiGia),
            clip: Box::new(KhoClipGia::default()),
            phan_mat: None,
            phan_tep: None,
            du_an: Default::default(),
        }
    }
}
