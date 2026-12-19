//! Bộ đọc một file npz của `bo_xuong` (file con của `doc_bo_xuong`, gắn bằng `#[path]`): đọc khoá kiểu số/chuỗi/JSON,
//! báo lỗi kèm tên file; mảng chuỗi trong khoá JSON; bộ ba f32 → Vec3.

use crate::kieu::LoiNguon;
use serde_json::Value;
use std::path::Path;
use xuong_kieu::kieu::Vec3;
use xuong_npz::npz::Npz;

/// Bộ đọc một file npz (báo lỗi kèm tên file).
pub(super) struct Tep {
    z: Npz,
    pub(super) tep: String,
}

impl Tep {
    pub(super) fn mo(p: &Path) -> Result<Self, LoiNguon> {
        Ok(Tep { z: Npz::mo(p)?, tep: p.display().to_string() })
    }
    fn kiem_co(&self, k: &str) -> Result<(), LoiNguon> {
        if self.z.co(k) {
            Ok(())
        } else {
            Err(LoiNguon::ThieuKhoa { tep: self.tep.clone(), khoa: k.into() })
        }
    }
    pub(super) fn f64(&mut self, k: &str) -> Result<Vec<f64>, LoiNguon> {
        self.kiem_co(k)?;
        Ok(self.z.doc(k)?.f64()?)
    }
    pub(super) fn f32(&mut self, k: &str) -> Result<Vec<f32>, LoiNguon> {
        self.kiem_co(k)?;
        Ok(self.z.doc(k)?.f32()?)
    }
    pub(super) fn i64(&mut self, k: &str) -> Result<Vec<i64>, LoiNguon> {
        self.kiem_co(k)?;
        Ok(self.z.doc(k)?.i64()?)
    }
    pub(super) fn u32(&mut self, k: &str) -> Result<Vec<u32>, LoiNguon> {
        let v = self.i64(k)?;
        if let Some(x) = v.iter().find(|&&x| !(0..=u32::MAX as i64).contains(&x)) {
            return Err(LoiNguon::KhongHoTro(format!("{}: {k} có chỉ số {x} ngoài u32", self.tep)));
        }
        Ok(v.into_iter().map(|x| x as u32).collect())
    }
    pub(super) fn chuoi(&mut self, k: &str) -> Result<String, LoiNguon> {
        self.kiem_co(k)?;
        Ok(self.z.doc(k)?.mot_chuoi()?)
    }
    pub(super) fn json(&mut self, k: &str) -> Result<Value, LoiNguon> {
        let s = self.chuoi(k)?;
        serde_json::from_str(&s).map_err(|e| LoiNguon::Json(format!("{} [{k}]", self.tep), e.to_string()))
    }
    pub(super) fn so_co(&self, vat: &str, can: usize, co: usize) -> Result<(), LoiNguon> {
        if can == co {
            Ok(())
        } else {
            Err(LoiNguon::SaiCo { vat: format!("{}: {vat}", self.tep), can, co })
        }
    }
}

pub(super) fn ds_chuoi(j: &Value, k: &str, tep: &str) -> Result<Vec<String>, LoiNguon> {
    let loi = || LoiNguon::Json(tep.into(), format!("json.{k}: cần mảng chuỗi"));
    let a = j.get(k).and_then(Value::as_array).ok_or_else(loi)?;
    a.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(loi)).collect()
}

pub(super) fn vec3_f32(v: &[f32]) -> Vec<Vec3> {
    v.as_chunks::<3>().0.iter().map(|c| Vec3::from_array(*c)).collect()
}
