//! Kho đồ cho test thật: mở `quan_ao/` qua `nap_kho::KhoThuMuc` (bộ loại cứng KHÔNG xuất hiện), nạp bộ theo
//! tên, tên file GLB đã dùng, cao người mặc gốc. Tên bộ CHỈ lấy từ `liet_ke()`.

use crate::chung_vua::{cao_nguon, glb::DocGlbTho, thu_muc_kho};
use std::path::PathBuf;
use xuong_vai::kieu::{BoDo, KhoDo};
use xuong_vai::nap_kho::KhoThuMuc;

/// Kho đã mở + nội dung `_ket_qua.json` (để đọc `cao_nguoi_m`).
pub struct KhoThat {
    pub kho: KhoThuMuc,
    pub goc: PathBuf,
    pub json: String,
}

impl KhoThat {
    pub fn mo() -> KhoThat {
        let goc = thu_muc_kho();
        let kho = KhoThuMuc::mo(&goc, Box::new(DocGlbTho)).expect("mở kho");
        let json = std::fs::read_to_string(goc.join("_ket_qua.json")).expect("đọc _ket_qua.json");
        KhoThat { kho, goc, json }
    }

    /// Tên các bộ còn lại sau loại cứng, theo thứ tự kho.
    pub fn ten(&self) -> Vec<String> {
        self.kho.liet_ke()
    }

    /// Tên file GLB của bộ.
    pub fn glb(&self, ten: &str) -> String {
        self.kho
            .muc
            .iter()
            .find(|m| m.ten == ten)
            .map(|m| self.kho.duong_glb(m).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())
            .unwrap_or_default()
    }

    /// Nạp bộ + cao người mặc gốc (None nếu json không ghi).
    pub fn nap(&self, ten: &str) -> Result<(BoDo, Option<f32>), String> {
        let bo = self.kho.nap(ten)?;
        let cao = cao_nguon(&self.json, &[ten.to_string()]).first().copied().flatten();
        Ok((bo, cao))
    }
}

/// Tìm bộ trong danh sách (tên bộ đã qua `liet_ke`, tên TỆP GLB của nó): tên nhân vật nằm ở tên tệp
/// (`<nhan_vat>__<bo>.glb`), tên bộ không chứa nó → so trên chuỗi "tệp + tên bộ" (chữ thường): chứa mọi từ của
/// `can` và ít nhất một từ của `them` (nếu `them` không rỗng); không có thì lấy bộ đầu chứa mọi từ của `can`.
pub fn tim_bo(ds: &[(String, String)], can: &[&str], them: &[&str]) -> Option<String> {
    let khoa = |d: &(String, String)| format!("{} {}", d.1, d.0).to_lowercase();
    let co = |t: &str, ks: &[&str]| ks.iter().all(|k| t.contains(k));
    let mot = |t: &str| them.is_empty() || them.iter().any(|k| t.contains(k));
    ds.iter()
        .find(|d| co(&khoa(d), can) && mot(&khoa(d)))
        .or_else(|| ds.iter().find(|d| co(&khoa(d), can)))
        .map(|d| d.0.clone())
}
