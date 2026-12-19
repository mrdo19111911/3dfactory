//! Mở file `.npz` (zip chứa các `.npy`): stored, deflate, zip64 (numpy `savez` ghi force_zip64).

use std::io::{Cursor, Read};
use std::path::Path;

use zip::ZipArchive;

use crate::kieu::{LoiNpz, MangNd};
use crate::npy::doc_npy;

/// Một file npz đã nạp vào bộ nhớ.
pub struct Npz {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    /// Tên khoá (đã bỏ đuôi `.npy`) theo thứ tự trong zip.
    khoa: Vec<String>,
    /// Tên mục trong zip tương ứng từng khoá.
    muc: Vec<String>,
}

impl Npz {
    /// Đọc cả file vào bộ nhớ rồi mở zip.
    pub fn mo(p: &Path) -> Result<Self, LoiNpz> {
        let b = std::fs::read(p).map_err(|e| LoiNpz::Io(p.display().to_string(), e))?;
        Self::tu_bytes(b)
    }

    /// Mở npz từ byte có sẵn.
    pub fn tu_bytes(v: Vec<u8>) -> Result<Self, LoiNpz> {
        let zip = ZipArchive::new(Cursor::new(v)).map_err(|e| LoiNpz::Zip(e.to_string()))?;
        let mut muc = Vec::with_capacity(zip.len());
        for ten in zip.file_names() {
            muc.push(ten.map_err(|e| LoiNpz::Zip(e.to_string()))?.into_owned());
        }
        let khoa = muc.iter().map(|m| m.strip_suffix(".npy").unwrap_or(m).to_string()).collect();
        Ok(Npz { zip, khoa, muc })
    }

    /// Danh sách khoá (bỏ đuôi `.npy`), theo thứ tự trong zip.
    pub fn khoa(&self) -> Vec<String> {
        self.khoa.clone()
    }

    /// Có khoá `k` không (nhận cả dạng có đuôi `.npy`).
    pub fn co(&self, k: &str) -> bool {
        self.vi_tri(k).is_some()
    }

    fn vi_tri(&self, k: &str) -> Option<usize> {
        let k = k.strip_suffix(".npy").unwrap_or(k);
        self.khoa.iter().position(|x| x == k)
    }

    /// Đọc và giải mã một khoá; lỗi kèm tên khoá.
    pub fn doc(&mut self, k: &str) -> Result<MangNd, LoiNpz> {
        let i = self.vi_tri(k).ok_or_else(|| LoiNpz::KhongCoKhoa(k.to_string(), self.khoa.clone()))?;
        let boc = |e: LoiNpz| LoiNpz::TaiKhoa(self.khoa[i].clone(), Box::new(e));
        let b = {
            let mut f = self.zip.by_name(&self.muc[i]).map_err(|e| boc(LoiNpz::Zip(e.to_string())))?;
            let mut b = Vec::with_capacity(f.size().min(1 << 32) as usize);
            f.read_to_end(&mut b)
                .map_err(|e| boc(LoiNpz::Zip(format!("giải nén mục '{}' lỗi: {e}", self.muc[i]))))?;
            b
        };
        doc_npy(&b).map_err(boc)
    }
}
