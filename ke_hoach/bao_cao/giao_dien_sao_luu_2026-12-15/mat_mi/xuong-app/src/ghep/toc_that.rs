//! Kho tóc thật: tóc đọc từ tệp + tóc sinh bằng code (`xuong_toc::sinh_kieu::KIEU_SINH`), cùng một đường căn.
//! 2 nguồn đã chốt `NGUON_TOC_DA_CHOT` (zHairezt, CC-BY-4.0; chỉ đọc dưới `goc/models`). Đọc LƯỜI: lần `dung` đầu
//! của mỗi id mới đọc GLB (nhớ lưới thô + ảnh); kiểu sinh dựng thẳng trên đầu nhân vật. Mỗi lần `dung` căn lại vào đầu nhân vật (`can_vao_than`, như test TOC-3.6).
//! Giới hạn: tóc KHÔNG theo tư thế (chỉ tư thế nghỉ). Màu không nằm ở đây (chỉ là vật liệu, xem `anh`).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::KhoToc;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_bang::kieu::KieuTocXem;
use xuong_kieu::kieu::{phap_tuyen, NhanVat, TenVrm, Vec3};
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::kieu::{LuoiToc, NguonToc, NGUON_TOC_DA_CHOT};
use xuong_toc::nguon_toc::{can_vao_than, the_tu_nhom};
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::sinh_kieu::{kieu, sinh, KIEU_SINH};
use xuong_toc::toc_the_kieu::{anh_tu_tep, AnhToc, TocThe};
use xuong_va_cham::kc_hop::KcHop;

/// Id = tên tệp bỏ đuôi.
fn id_cua(n: &NguonToc) -> &str {
    let t = n.tep.rsplit('/').next().unwrap_or(n.tep);
    t.strip_suffix(".glb").unwrap_or(t)
}

/// Hộp đầu (Head ≥ 0,5) qua `xuong_toc::hop_dau_than::hop_dau`; hàm đó panic khi thiếu da/Head nên kiểm trước.
pub fn hop_dau(nv: &NhanVat) -> Result<(Vec3, Vec3), String> {
    nv.da.as_ref().ok_or("nhân vật không có da")?;
    nv.khung.vrm_xuong(TenVrm::Head).ok_or("nhân vật không có xương Head")?;
    let (lo, hi) = xuong_toc::hop_dau_than::hop_dau(nv);
    if lo == hi {
        return Err("không có đỉnh đầu (Head ≥ 0,5)".into());
    }
    Ok((lo, hi))
}

/// Tóc thô (chưa căn) + ảnh sợi của nó (None = tệp không kèm ảnh → thẻ đặc).
type Tho = (TocThe, Option<Arc<AnhToc>>);

pub struct KhoTocThat {
    goc: PathBuf,
    /// Theo id. Kiểu từ tệp: nhớ mãi; kiểu sinh: của lần `dung` gần nhất (phụ thuộc đầu nhân vật).
    tho: HashMap<String, Tho>,
}

impl KhoTocThat {
    /// `goc` = gốc dự án. Không đọc tệp ở đây.
    pub fn moi(goc: PathBuf) -> Self {
        Self { goc, tho: HashMap::new() }
    }

    /// Đọc một tệp tóc: lưới, uv, pháp tuyến và ảnh màu (ảnh hỏng → báo lỗi, không vẽ mảng đặc im lặng).
    fn doc(&self, n: &NguonToc) -> Result<Tho, String> {
        let p = self.goc.join(n.tep);
        let kq = xuong_glb::kieu::doc_tep(&p).map_err(|e| format!("đọc {}: {e:?}", p.display()))?;
        let anh = match kq.vat_lieu.iter().find_map(|v| v.anh_mau).and_then(|i| kq.anh.get(i as usize)) {
            Some(a) => Some(Arc::new(anh_tu_tep(xuong_anh::png::ra_rgba8(a).map_err(|e| format!("ảnh tóc {}: {e:?}", p.display()))?))),
            None => None,
        };
        Ok((the_tu_nhom(&kq.nhan_vat, |_| true), anh))
    }

    /// Ảnh sợi của kiểu `id` sau `dung`.
    pub fn anh(&self, id: &str) -> Option<Arc<AnhToc>> {
        self.tho.get(id)?.1.clone()
    }
}

impl KhoToc for KhoTocThat {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        let tep = NGUON_TOC_DA_CHOT.iter().map(|n| (id_cua(n), format!("{} — {}", n.ten, n.ghi_cong())));
        let code = KIEU_SINH.iter().map(|k| (k.id, k.ten.to_owned()));
        tep.chain(code).map(|(id, ten)| KieuTocXem { id: id.into(), ten, anh_nho: None }).collect()
    }

    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let (n, k) = (NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id), kieu(id));
        if n.is_none() && k.is_none() {
            return Err(format!("không có kiểu tóc \"{id}\""));
        }
        let hop = hop_dau(nv)?;
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        match (n, k) {
            (_, Some(k)) => {
                let anh = AnhToc { mau_goc: k.mau, ..anh_soi().clone() };
                self.tho.insert(id.into(), (sinh(k, hop, &kc), Some(Arc::new(anh))));
            }
            (Some(n), _) if !self.tho.contains_key(id) => {
                let t = self.doc(n)?;
                self.tho.insert(id.into(), t);
            }
            _ => {}
        }
        let tho = &self.tho.get(id).ok_or("lỗi nội bộ: thiếu lưới tóc đã nhớ")?.0;
        let (toc, m, ..) = can_vao_than(&tho.luoi, hop, &kc, 1e-3, &ThamSoCan::default());
        if toc.dinh.is_empty() || toc.tam.is_empty() || toc.dinh.iter().any(|p| !p.is_finite()) {
            return Err(format!("tóc \"{id}\" rỗng hoặc có đỉnh không hữu hạn sau khi căn"));
        }
        let mut phap = tho.phap_sau(&m);
        if phap.len() != toc.dinh.len() {
            phap_tuyen(&toc.dinh, &toc.tam, &mut phap);
        }
        let uv = (tho.uv.len() == toc.dinh.len()).then(|| tho.uv.clone());
        Ok(vec![LuoiVe { vi_tri: toc.dinh, phap, uv, tam: toc.tam, dong: false }])
    }

    fn tho(&self, id: &str) -> Option<Arc<LuoiToc>> {
        Some(self.tho.get(id)?.0.luoi.clone())
    }
}
