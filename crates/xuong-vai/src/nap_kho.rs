//! Kho đồ trên đĩa (VAI-2.1): đọc `quan_ao/_ket_qua.json` (serde_json) + GLB từng bộ qua trait `DocGlb`.
//! Phần đọc GLB chờ `xuong-glb` (XUAT-8.1): crate này KHÔNG phụ thuộc nó; ứng dụng cài `DocGlb` và đưa vào.
//!
//! Luật: bỏ mục có `ok` = false hoặc `file` nằm trong `_bo_di/`; giữ thứ tự xuất hiện trong json.
//! LOẠI CỨNG: mục mà tên bộ, `file` hoặc `nguon` khớp `tu_khoa_manh::bo_loai_tru` (học sinh / vị thành niên,
//! `huyen*`, `japanese_school_uniform*`) bị lọc NGAY khi đọc json: không trả ra, không nạp, chỉ ĐẾM số bộ.
//! Trường bắt buộc mỗi mục: `bo`, `file` (chuỗi), `manh` (mảng chuỗi), `tri` (số nguyên ≥ 0, ≤ u32);
//! `ok` (bool, thiếu = true) và `nguon` (chuỗi, thiếu = "") là tuỳ chọn; trường khác bỏ qua.
//! Tên bộ trùng → lỗi (vì `nap` tìm theo tên).
//! `nap(ten)`: GLB = `goc/<file>`; BoDo.ten = ten, BoDo.nguon = đường dẫn GLB; mọi mảnh `loai`/`lop` mặc định
//! (phân loại là việc của `phan_loai_manh`); số mảnh và tổng tam giác phải khớp json, không thì lỗi.

use crate::kieu::{BoDo, DocGlb, KhoDo, MucKho};
use crate::tu_khoa_manh::bo_loai_tru;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Thư mục chứa bộ đã bỏ — mục có `file` nằm trong đây bị loại.
pub const THU_MUC_BO_DI: &str = "_bo_di";

/// Mục thuộc diện loại cứng: tên bộ, file hoặc nguồn khớp `bo_loai_tru`.
pub fn muc_loai_tru(m: &MucKho) -> bool {
    bo_loai_tru(&m.ten) || bo_loai_tru(&m.file) || bo_loai_tru(&m.nguon)
}

/// Phân tích nội dung `_ket_qua.json` → các mục hợp lệ (đã bỏ `_bo_di`, `ok = false`, diện loại cứng).
pub fn doc_ket_qua(json: &str) -> Result<Vec<MucKho>, String> {
    doc_ket_qua_dem(json).map(|(m, _)| m)
}

/// Như `doc_ket_qua`, kèm số bộ bị LOẠI CỨNG (chỉ đếm; nội dung các bộ đó không giữ lại).
pub fn doc_ket_qua_dem(json: &str) -> Result<(Vec<MucKho>, u32), String> {
    let goc: Value = serde_json::from_str(json).map_err(|e| format!("_ket_qua.json: {e}"))?;
    let ds = goc
        .get("bo")
        .and_then(Value::as_array)
        .ok_or("_ket_qua.json: thiếu mảng `bo`")?;
    let mut muc = Vec::with_capacity(ds.len());
    let mut da_co = BTreeSet::new();
    let mut so_loai = 0u32;
    for (i, v) in ds.iter().enumerate() {
        let o = v.as_object().ok_or_else(|| format!("bo[{i}]: không phải object"))?;
        let ok = match o.get("ok") {
            None => true,
            Some(x) => x.as_bool().ok_or_else(|| format!("bo[{i}].ok: không phải bool"))?,
        };
        let m = doc_muc(i, o)?;
        if !ok || trong_bo_di(&m.file) {
            continue;
        }
        if muc_loai_tru(&m) {
            so_loai += 1;
            continue;
        }
        if !da_co.insert(m.ten.clone()) {
            return Err(format!("bo[{i}]: tên bộ trùng `{}`", m.ten));
        }
        muc.push(m);
    }
    Ok((muc, so_loai))
}

/// Đọc một mục `bo[i]` (không xét `ok`).
fn doc_muc(i: usize, o: &Map<String, Value>) -> Result<MucKho, String> {
    let chuoi = |k: &str| -> Result<String, String> {
        o.get(k)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("bo[{i}].{k}: thiếu hoặc không phải chuỗi"))
    };
    let ten = chuoi("bo")?;
    let file = chuoi("file")?;
    let nguon = match o.get("nguon") {
        None | Some(Value::Null) => String::new(),
        Some(_) => chuoi("nguon")?,
    };
    let manh = o
        .get("manh")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("bo[{i}].manh: thiếu hoặc không phải mảng"))?
        .iter()
        .enumerate()
        .map(|(j, x)| {
            x.as_str().map(str::to_owned).ok_or_else(|| format!("bo[{i}].manh[{j}]: không phải chuỗi"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let so_tam = o
        .get("tri")
        .and_then(Value::as_u64)
        .and_then(|t| u32::try_from(t).ok())
        .ok_or_else(|| format!("bo[{i}].tri: thiếu hoặc không phải số nguyên u32"))?;
    if ten.is_empty() || file.is_empty() {
        return Err(format!("bo[{i}]: `bo` hoặc `file` rỗng"));
    }
    Ok(MucKho { ten, file, nguon, manh, so_tam })
}

/// `file` có thành phần đường dẫn `_bo_di` (chấp nhận cả `/` lẫn `\`).
pub fn trong_bo_di(file: &str) -> bool {
    file.split(['/', '\\']).any(|p| p == THU_MUC_BO_DI)
}

/// So `BoDo` đọc từ GLB với mục json: số mảnh và tổng số tam giác phải khớp.
pub fn kiem_khop(m: &MucKho, bo: &BoDo) -> Result<(), String> {
    if bo.manh.len() != m.manh.len() {
        return Err(format!("bộ {}: GLB có {} mảnh, json ghi {}", m.ten, bo.manh.len(), m.manh.len()));
    }
    let tong: u64 = bo.manh.iter().map(|x| x.tam.len() as u64).sum();
    if tong != u64::from(m.so_tam) {
        return Err(format!("bộ {}: GLB có {tong} tam giác, json ghi {}", m.ten, m.so_tam));
    }
    Ok(())
}

/// Kho trên thư mục `goc` (thường `D:\single-person-v4\quan_ao`).
pub struct KhoThuMuc {
    pub goc: PathBuf,
    /// Mục đã lọc (không chứa bộ loại cứng khi dựng bằng `mo`).
    pub muc: Vec<MucKho>,
    pub doc: Box<dyn DocGlb>,
    /// Số bộ bị loại cứng khi đọc json (chỉ số đếm).
    pub so_bo_loai: u32,
}

impl KhoThuMuc {
    /// Đọc `goc/_ket_qua.json` bằng `doc_ket_qua`.
    pub fn mo(goc: &Path, doc: Box<dyn DocGlb>) -> Result<KhoThuMuc, String> {
        let duong = goc.join("_ket_qua.json");
        let s = std::fs::read_to_string(&duong).map_err(|e| format!("{}: {e}", duong.display()))?;
        let (muc, so_bo_loai) = doc_ket_qua_dem(&s)?;
        Ok(KhoThuMuc { goc: goc.to_path_buf(), muc, doc, so_bo_loai })
    }

    /// Đường dẫn GLB của một mục.
    pub fn duong_glb(&self, m: &MucKho) -> PathBuf {
        self.goc.join(&m.file)
    }

    /// Các mục có file GLB không tồn tại trên đĩa (theo thứ tự kho).
    pub fn file_thieu(&self) -> Vec<&MucKho> {
        self.muc.iter().filter(|m| !self.duong_glb(m).is_file()).collect()
    }
}

impl KhoDo for KhoThuMuc {
    fn liet_ke(&self) -> Vec<String> {
        // Phòng khi `muc` dựng tay: vẫn không trả bộ loại cứng.
        self.muc.iter().filter(|m| !muc_loai_tru(m)).map(|m| m.ten.clone()).collect()
    }

    fn nap(&self, ten: &str) -> Result<BoDo, String> {
        let m = self.muc.iter().find(|m| m.ten == ten).ok_or_else(|| format!("không có bộ {ten}"))?;
        if muc_loai_tru(m) {
            return Err(format!("bộ {ten} thuộc diện loại cứng, không nạp"));
        }
        let duong = self.duong_glb(m);
        let mut bo = self.doc.doc(&duong)?;
        kiem_khop(m, &bo)?;
        bo.ten = m.ten.clone();
        bo.nguon = duong.display().to_string();
        for x in &mut bo.manh {
            x.loai = Default::default();
            x.lop = Default::default();
        }
        Ok(bo)
    }
}
