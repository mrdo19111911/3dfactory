//! Kho tóc thật: tóc đọc từ tệp + tóc sinh bằng code (tham số từ gói `toc/`, danh sách dùng chung với kho gói của app:
//! `KhoToc::goi`, ghi ở `goi/toc.rs`).
//! 2 nguồn đã chốt `NGUON_TOC_DA_CHOT` (zHairezt, CC-BY-4.0; chỉ đọc dưới `goc/models`). Đọc LƯỜI: lần `dung` đầu
//! của mỗi id mới đọc GLB (nhớ lưới thô + ảnh), mỗi lần `dung` căn lại vào đầu nhân vật (`can_vao_than`, như test
//! TOC-3.6). Kiểu sinh mọc thẳng trên đầu nhân vật nên không cần căn.
//! Kiểu của danh mục tóc tệp (`toc_tep`, G-3''): đi đúng đường kiểu tệp cũ; kho tự đọc danh mục (`toc_tep::duong`) LƯỜI,
//! chỉ khi được hỏi một id không phải 2 kiểu cũ / gói (bảng Tóc do app dựng: `goi/toc.rs`, `danh_muc_tu`).
//! Giới hạn: tóc KHÔNG theo tư thế (chỉ tư thế nghỉ). Màu không nằm ở đây (chỉ là vật liệu, xem `anh`).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::{doc_ds, DsGoi, KhoToc};
use std::collections::HashMap;
use super::toc_tep::{self, BangTocTep};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xuong_bang::kieu::KieuTocXem;
use xuong_kieu::kieu::{phap_tuyen, Mat4, NhanVat, TenVrm, Vec3};
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::do_can::day_va_do;
use xuong_toc::kieu::{LuoiToc, NguonToc, NGUON_TOC_DA_CHOT};
use xuong_toc::nguon_toc::{can_vao_than, the_tu_nhom};
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::goi::GoiToc;
use xuong_toc::sinh_kieu::sinh;
use xuong_toc::toc_the_kieu::{anh_tu_tep, phap_khoi, AnhToc, TocThe};
use xuong_va_cham::kc_hop::KcHop;

macro_rules! anh_nho {
    ($($id:literal,)*) => { &[$(($id, include_bytes!(concat!("../../anh_toc/", $id, ".png")))),*] };
}
/// Ảnh nhỏ của từng kiểu (cắt từ ảnh chụp ẩn của `tests/chup_toc.rs`); kiểu sinh tra theo mã gói.
const ANH_NHO: &[(&str, &[u8])] = anh_nho![
    "sinh_bui_cao",
    "sinh_dai_song",
    "sinh_dai_thang",
    "sinh_mai_ngang",
    "sinh_ngang_cam",
    "voluminous_long_ponytail_with_bones",
    "white_hair_arraged_to_one_side_with_bones",
];

/// Id = tên tệp bỏ đuôi.
pub(crate) fn id_cua(n: &NguonToc) -> &str {
    let t = n.tep.rsplit('/').next().unwrap_or(n.tep);
    t.strip_suffix(".glb").unwrap_or(t)
}

fn anh_nho(id: &str) -> Option<xuong_kieu::kieu::AnhRgba8> {
    xuong_anh::png::doc_png(ANH_NHO.iter().find(|a| a.0 == id)?.1).ok()
}

/// Dòng ghi công tác giả của kiểu tóc từ tệp (CC-BY); None = kiểu sinh bằng code.
pub fn ghi_cong(id: &str) -> Option<String> {
    NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id).map(NguonToc::ghi_cong)
}

/// Hộp đầu (Head ≥ 0,5) qua `xuong_toc::hop_dau_than::hop_dau`; hàm đó panic khi thiếu da/Head nên kiểm trước.
pub fn hop_dau(nv: &NhanVat) -> Result<(Vec3, Vec3), String> {
    nv.da.as_ref().ok_or("nhân vật này không có xương.")?;
    nv.khung.vrm_xuong(TenVrm::Head).ok_or("nhân vật không có xương Head")?;
    let (lo, hi) = xuong_toc::hop_dau_than::hop_dau(nv);
    if lo == hi {
        return Err("không có đỉnh đầu (Head ≥ 0,5)".into());
    }
    Ok((lo, hi))
}

/// Ảnh nhỏ của kiểu danh mục (`goc` = gốc dự án); hỏng → một dòng nhật ký, không ảnh.
fn anh_tep(id: &str, p: &Path) -> Option<xuong_kieu::kieu::AnhRgba8> {
    let kq = std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| xuong_anh::png::doc_png(&b).map_err(|e| format!("{e:?}")));
    kq.map_err(|e| xuong_nhat_ky::buoc!("toc", "ảnh nhỏ kiểu tóc \"{id}\" {}: {e}", p.display())).ok()
}

/// Danh mục kiểu tóc: 2 kiểu từ tệp, rồi kiểu của danh mục `tep`, rồi kiểu sinh theo thứ tự của `goi`; mã trong `tep.an`
/// không lên. Ảnh nhỏ: kiểu cũ / gói tra theo mã (kiểu chỉ có trên đĩa: không ảnh), kiểu danh mục đọc `goc/anh`.
pub fn danh_muc_tu(goi: &[(String, GoiToc)], tep: &BangTocTep, goc: &Path) -> Vec<KieuTocXem> {
    let cu = NGUON_TOC_DA_CHOT.iter().map(|n| (id_cua(n).to_string(), format!("{} — {}", n.ten, n.ghi_cong())));
    let code = goi.iter().filter(|(m, _)| !tep.an(m)).map(|(m, g)| (m.clone(), g.ten.clone()));
    let cu = cu.map(|(id, ten)| KieuTocXem { anh_nho: anh_nho(&id), id, ten });
    let ds = tep.toc.iter().filter(|t| !tep.an(&t.id));
    let ds = ds.map(|t| KieuTocXem { anh_nho: t.anh.as_ref().and_then(|a| anh_tep(&t.id, &goc.join(a))), id: t.id.clone(), ten: t.ten.clone() });
    cu.chain(ds).chain(code.map(|(id, ten)| KieuTocXem { anh_nho: anh_nho(&id), id, ten })).collect()
}

/// Tóc thô (chưa căn) + ảnh sợi của nó (None = tệp không kèm ảnh → thẻ đặc).
type Tho = (TocThe, Option<Arc<AnhToc>>);

pub struct KhoTocThat {
    goc: PathBuf,
    /// Theo id. Kiểu từ tệp: nhớ mãi; kiểu sinh: của lần `dung` gần nhất (phụ thuộc đầu nhân vật).
    tho: HashMap<String, Tho>,
    /// (id, lưới) của lần `dung` gần nhất.
    da_dat: Option<(String, Arc<LuoiToc>)>,
    /// Kiểu sinh theo gói (mã, gói), đã xếp; mặc định 5 gói nhúng.
    goi: DsGoi<GoiToc>,
    /// Danh mục tóc tệp, đọc lười ở id lạ đầu tiên (`None` = chưa đọc).
    tep: Option<BangTocTep>,
}

impl KhoTocThat {
    /// `goc` = gốc dự án. Không đọc tệp ở đây.
    pub fn moi(goc: PathBuf) -> Self {
        Self { goc, tho: HashMap::new(), da_dat: None, goi: crate::goi::toc::ds_nhung(), tep: None }
    }

    /// Đọc một tệp tóc: lưới, uv, pháp tuyến và ảnh màu (ảnh hỏng → báo lỗi, không vẽ mảng đặc im lặng).
    fn doc(&self, tep: &str) -> Result<Tho, String> {
        let p = self.goc.join(tep);
        let kq = xuong_glb::kieu::doc_tep(&p).map_err(|e| format!("đọc {}: {e:?}", p.display()))?;
        let anh = match kq.vat_lieu.iter().find_map(|v| v.anh_mau).and_then(|i| kq.anh.get(i as usize)) {
            Some(a) => Some(Arc::new(anh_tu_tep(xuong_anh::png::ra_rgba8(a).map_err(|e| format!("ảnh tóc {}: {e:?}", p.display()))?))),
            None => None,
        };
        Ok((the_tu_nhom(&kq.nhan_vat, |_| true), anh))
    }

    /// Tệp GLB của kiểu danh mục `id` (đọc danh mục ở lần hỏi đầu; danh mục lỗi đã ghi nhật ký lúc app mở).
    fn tep_cua(&mut self, id: &str) -> Option<String> {
        let goc = &self.goc;
        let b = self.tep.get_or_insert_with(|| toc_tep::duong(goc).map(|p| toc_tep::doc_tep(&p).0).unwrap_or_default());
        b.tim(id).map(|t| t.tep.clone())
    }
}

impl KhoToc for KhoTocThat {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        danh_muc_tu(&doc_ds(&self.goi), &BangTocTep::default(), &self.goc)
    }

    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let t0 = std::time::Instant::now();
        let k = doc_ds(&self.goi).iter().find(|(m, _)| m == id).map(|(_, g)| g.kieu);
        // (tệp, của danh mục?): 2 kiểu cũ, rồi gói, rồi danh mục
        let n = NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id).map(|n| (n.tep.to_string(), false));
        let n = if n.is_none() && k.is_none() { self.tep_cua(id).map(|t| (t, true)) } else { n };
        let (n, k) = (n.as_ref(), k.as_ref());
        if n.is_none() && k.is_none() {
            return Err(format!("không có kiểu tóc \"{id}\""));
        }
        let hop = hop_dau(nv)?;
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        match (n, k) {
            (_, Some(k)) => {
                // ảnh giữ nguyên Arc giữa các lần dựng để cảnh không tải lại lên GPU (trừ khi gói đổi màu gốc)
                let cu = self.tho.remove(id).and_then(|t| t.1).filter(|a| a.mau_goc == k.mau);
                let anh = cu.unwrap_or_else(|| Arc::new(AnhToc { mau_goc: k.mau, ..anh_soi().clone() }));
                self.tho.insert(id.into(), (sinh(k, hop, &kc), Some(anh)));
            }
            (Some((p, dm)), _) if !self.tho.contains_key(id) => {
                let t = self.doc(p).map_err(|e| if *dm { format!("kiểu tóc \"{id}\": {e}") } else { e })?;
                self.tho.insert(id.into(), t);
            }
            _ => {}
        }
        let tho = &self.tho.get(id).ok_or("lỗi nội bộ: thiếu lưới tóc đã nhớ")?.0;
        let (toc, m) = if k.is_some() {
            // kiểu sinh mọc ngay trên đầu này: không căn lại, chỉ đẩy phần chạm da ra như tóc từ tệp
            let mut t = LuoiToc::clone(&tho.luoi);
            day_va_do(&mut t.dinh, &kc, 1e-3);
            (t, Mat4::IDENTITY)
        } else {
            let (t, m, ..) = can_vao_than(&tho.luoi, hop, &kc, 1e-3, &ThamSoCan::default());
            (t, m)
        };
        if toc.dinh.is_empty() || toc.tam.is_empty() || toc.dinh.iter().any(|p| !p.is_finite()) {
            return Err(format!("tóc \"{id}\" rỗng hoặc có đỉnh không hữu hạn sau khi căn"));
        }
        let mut phap = tho.phap_sau(&m);
        if phap.len() != toc.dinh.len() {
            phap_tuyen(&toc.dinh, &toc.tam, &mut phap);
        }
        if k.is_none() {
            phap_khoi(&toc.dinh, &mut phap);
        }
        let uv = (tho.uv.len() == toc.dinh.len()).then(|| tho.uv.clone());
        let l = LuoiVe { vi_tri: toc.dinh.clone(), phap, uv, tam: toc.tam.clone(), dong: false };
        self.da_dat = Some((id.into(), Arc::new(toc)));
        if let Some((p, true)) = n {
            xuong_nhat_ky::buoc!("toc", "dựng tóc danh mục \"{id}\" ({p}): {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
        }
        Ok(vec![l])
    }

    fn da_dat(&self, id: &str) -> Option<Arc<LuoiToc>> {
        self.da_dat.as_ref().filter(|(i, _)| i == id).map(|(_, l)| l.clone())
    }

    fn anh(&self, id: &str) -> Option<Arc<AnhToc>> {
        self.tho.get(id)?.1.clone()
    }

    fn goi(&self) -> Option<DsGoi<GoiToc>> {
        Some(self.goi.clone())
    }
}
