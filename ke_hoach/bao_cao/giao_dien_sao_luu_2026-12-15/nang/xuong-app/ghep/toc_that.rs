//! Kho tóc thật (nạp tóc từ tệp thật thay cho kho giả).
//! 2 nguồn đã chốt `NGUON_TOC_DA_CHOT` (zHairezt, CC-BY-4.0; chỉ đọc dưới `goc/models`). Đọc LƯỜI: lần `dung` đầu
//! của mỗi id mới đọc GLB (nhớ lưới thô); mỗi lần `dung` căn lại vào đầu nhân vật (`can_vao_than`, như test TOC-3.6).
//! Giới hạn: tóc KHÔNG theo tư thế (chỉ tư thế nghỉ), không màu/texture (`LuoiVe.uv = None`).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::KhoToc;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_bang::kieu::KieuTocXem;
use xuong_kieu::kieu::{phap_tuyen, NhanVat, TenVrm, Vec3};
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::kieu::{LuoiToc, NguonToc, NGUON_TOC_DA_CHOT};
use xuong_toc::nguon_toc::{can_vao_than, tu_nhom};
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

pub struct KhoTocThat {
    goc: PathBuf,
    tho: HashMap<&'static str, Arc<LuoiToc>>,
}

impl KhoTocThat {
    /// `goc` = gốc dự án. Không đọc tệp ở đây.
    pub fn moi(goc: PathBuf) -> Self {
        Self { goc, tho: HashMap::new() }
    }
}

impl KhoToc for KhoTocThat {
    fn danh_muc(&self) -> Vec<KieuTocXem> {
        NGUON_TOC_DA_CHOT
            .iter()
            .map(|n| KieuTocXem { id: id_cua(n).into(), ten: format!("{} — {}", n.ten, n.ghi_cong()), anh_nho: None })
            .collect()
    }

    fn dung(&mut self, id: &str, nv: &NhanVat) -> Result<Vec<LuoiVe>, String> {
        let n = NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id).ok_or_else(|| format!("không có kiểu tóc \"{id}\""))?;
        let hop = hop_dau(nv)?;
        if !self.tho.contains_key(n.tep) {
            let p = self.goc.join(n.tep);
            let kq = xuong_glb::kieu::doc_tep(&p).map_err(|e| format!("đọc {}: {e:?}", p.display()))?;
            self.tho.insert(n.tep, Arc::new(tu_nhom(&kq.nhan_vat, |_| true)));
        }
        let tho = self.tho.get(n.tep).ok_or("lỗi nội bộ: thiếu lưới tóc đã nhớ")?;
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        let toc = can_vao_than(tho, hop, &kc, 1e-3, &ThamSoCan::default()).0;
        if toc.dinh.is_empty() || toc.tam.is_empty() || toc.dinh.iter().any(|p| !p.is_finite()) {
            return Err(format!("tóc \"{id}\" rỗng hoặc có đỉnh không hữu hạn sau khi căn"));
        }
        let mut phap = Vec::new();
        phap_tuyen(&toc.dinh, &toc.tam, &mut phap);
        Ok(vec![LuoiVe { vi_tri: toc.dinh, phap, uv: None, tam: toc.tam, dong: false }])
    }

    fn tho(&self, id: &str) -> Option<Arc<LuoiToc>> {
        let n = NGUON_TOC_DA_CHOT.iter().find(|n| id_cua(n) == id)?;
        self.tho.get(n.tep).cloned()
    }
}
