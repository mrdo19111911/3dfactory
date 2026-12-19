//! Đọc GLB thành BoDo (quần áo) cho kho vải: cài `xuong_vai::kieu::DocGlb` bằng `xuong_glb::kieu::doc_bo_tep`.
//! Như bộ đọc của test VAI (`DocGlbTho`): mảnh giữ tên/đỉnh/tam giác/UV/vật liệu, KHÔNG lấy da của GLB
//! (`loai`/`lop`/`da` mặc định — phân loại và vừa dáng là việc của VAI).
use std::path::Path;
use xuong_vai::kieu::{BoDo, DocGlb, Manh};

/// `DocGlb` dùng `xuong-glb`.
pub struct DocGlbApp;

impl DocGlb for DocGlbApp {
    fn doc(&self, duong: &Path) -> Result<BoDo, String> {
        let b = xuong_glb::kieu::doc_bo_tep(duong).map_err(|e| e.to_string())?;
        let manh = b
            .manh
            .into_iter()
            .map(|m| Manh { ten: m.ten, dinh: m.dinh, tam: m.tam, uv: m.uv, vat_lieu: m.vat_lieu, ..Default::default() })
            .collect();
        Ok(BoDo { ten: String::new(), nguon: duong.display().to_string(), manh, vat_lieu: b.vat_lieu, anh: b.anh.into() })
    }
}
