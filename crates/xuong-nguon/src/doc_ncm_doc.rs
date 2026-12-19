//! Bộ đọc khoá có tiền tố cho `doc_ncm` (file con, gắn bằng `#[path]`): mọi ép kiểu kiểm miền và trả `LoiNguon`
//! (không `as` cắt im lặng), lỗi kèm tên khoá.

use crate::kieu::LoiNguon;
use glam::DVec3;
use xuong_npz::kieu::{DuLieu, LoiNpz, MangNd};
use xuong_npz::npz::Npz;

pub(super) struct Doc<'a> {
    pub(super) z: &'a mut Npz,
    pub(super) tt: &'a str,
    pub(super) tep: &'a str,
}

impl Doc<'_> {
    pub(super) fn co(&self, k: &str) -> bool {
        self.z.co(&format!("{}{k}", self.tt))
    }
    fn mang(&mut self, k: &str) -> Result<MangNd, LoiNguon> {
        let khoa = format!("{}{k}", self.tt);
        if !self.z.co(&khoa) {
            return Err(LoiNguon::ThieuKhoa { tep: self.tep.into(), khoa });
        }
        Ok(self.z.doc(&khoa)?)
    }
    fn boc(&self, k: &str, e: LoiNpz) -> LoiNguon {
        LoiNguon::Npz(LoiNpz::TaiKhoa(format!("{}{k}", self.tt), Box::new(e)))
    }
    fn ngoai(&self, k: &str, i: usize, x: i64, mien: &str) -> LoiNguon {
        LoiNguon::KhongHoTro(format!("{}: {}{k}[{i}] = {x} ngoài miền {mien}", self.tep, self.tt))
    }
    fn chia_ba(&self, k: &str, n: usize) -> Result<(), LoiNguon> {
        if n.is_multiple_of(3) {
            Ok(())
        } else {
            Err(LoiNguon::SaiCo { vat: format!("{}: {}{k} (bội của 3)", self.tep, self.tt), can: n.div_ceil(3) * 3, co: n })
        }
    }
    pub(super) fn chuoi(&mut self, k: &str) -> Result<Vec<String>, LoiNguon> {
        match self.mang(k)?.du_lieu {
            DuLieu::Chuoi(v) => Ok(v),
            khac => Err(self.boc(k, LoiNpz::SaiKieu("chuoi", khac.ten_kieu()))),
        }
    }
    pub(super) fn mot_chuoi(&mut self, k: &str) -> Result<String, LoiNguon> {
        let m = self.mang(k)?;
        m.mot_chuoi().map_err(|e| self.boc(k, e))
    }
    pub(super) fn i64(&mut self, k: &str) -> Result<Vec<i64>, LoiNguon> {
        match self.mang(k)?.du_lieu {
            DuLieu::I64(v) => Ok(v),
            khac => MangNd { hinh: vec![khac.len()], du_lieu: khac }.i64().map_err(|e| self.boc(k, e)),
        }
    }
    /// Mảng nguyên ép sang T (i8, i32, usize…) bằng `try_from`; ngoài miền → lỗi.
    pub(super) fn nguyen<T: TryFrom<i64>>(&mut self, k: &str) -> Result<Vec<T>, LoiNguon> {
        let v = self.i64(k)?;
        let mut ra = Vec::with_capacity(v.len());
        for (i, &x) in v.iter().enumerate() {
            ra.push(T::try_from(x).map_err(|_| self.ngoai(k, i, x, std::any::type_name::<T>()))?);
        }
        Ok(ra)
    }
    /// Đúng một số nguyên (shape () hoặc (1,)) ép sang T.
    pub(super) fn mot<T: TryFrom<i64>>(&mut self, k: &str) -> Result<T, LoiNguon> {
        let v: Vec<i64> = self.i64(k)?;
        match v.as_slice() {
            [x] => T::try_from(*x).map_err(|_| self.ngoai(k, 0, *x, std::any::type_name::<T>())),
            _ => Err(self.boc(k, LoiNpz::KhongPhaiMot(v.len()))),
        }
    }
    /// Chỉ số không âm u32; đường nhanh cho i32 (kho.chi_so của Antonia có 2,2 triệu ô).
    pub(super) fn u32(&mut self, k: &str) -> Result<Vec<u32>, LoiNguon> {
        match self.mang(k)?.du_lieu {
            DuLieu::I32(v) if v.iter().all(|&x| x >= 0) => Ok(v.into_iter().map(|x| x as u32).collect()),
            khac => {
                let v = MangNd { hinh: vec![khac.len()], du_lieu: khac }.i64().map_err(|e| self.boc(k, e))?;
                v.iter().enumerate().map(|(i, &x)| u32::try_from(x).map_err(|_| self.ngoai(k, i, x, "u32"))).collect()
            }
        }
    }
    pub(super) fn tam(&mut self, k: &str) -> Result<Vec<[u32; 3]>, LoiNguon> {
        let v = self.u32(k)?;
        self.chia_ba(k, v.len())?;
        Ok(v.as_chunks::<3>().0.to_vec())
    }
    pub(super) fn f64(&mut self, k: &str) -> Result<Vec<f64>, LoiNguon> {
        match self.mang(k)?.du_lieu {
            DuLieu::F64(v) => Ok(v),
            khac => MangNd { hinh: vec![khac.len()], du_lieu: khac }.f64().map_err(|e| self.boc(k, e)),
        }
    }
    pub(super) fn ba_f64(&mut self, k: &str) -> Result<Vec<DVec3>, LoiNguon> {
        let v = self.f64(k)?;
        self.chia_ba(k, v.len())?;
        Ok(v.as_chunks::<3>().0.iter().map(|c| DVec3::from_array(*c)).collect())
    }
    /// Mảng (…, 3) f32 → `Vec<[f32; 3]>` (một lần chép).
    pub(super) fn bo_ba_f32(&mut self, k: &str) -> Result<Vec<[f32; 3]>, LoiNguon> {
        let m = self.mang(k)?;
        if m.hinh.last() != Some(&3) {
            let co = m.hinh.last().copied().unwrap_or(0);
            return Err(LoiNguon::SaiCo { vat: format!("{}: {}{k} (chiều cuối)", self.tep, self.tt), can: 3, co });
        }
        let v = match m.du_lieu {
            DuLieu::F32(v) => v,
            khac => MangNd { hinh: vec![khac.len()], du_lieu: khac }.f32().map_err(|e| self.boc(k, e))?,
        };
        self.chia_ba(k, v.len())?;
        Ok(v.as_chunks::<3>().0.to_vec())
    }
}
