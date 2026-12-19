//! Phần dùng chung của `qt_meta`, `qt_bieu_cam`: lấy mã lỗi, đặt/xoá khoá theo con trỏ, sinh ngẫu nhiên tất định.
use serde_json::Value;
use std::collections::BTreeSet;
use xuong_kiem_vrm::kieu::{LoiVrm, MaLoi};

pub fn ma_cua(ds: &[LoiVrm]) -> BTreeSet<MaLoi> {
    ds.iter().map(|l| l.ma).collect()
}

pub fn dat(g: &mut Value, con_tro: &str, gia_tri: Option<Value>) {
    let (cha, khoa) = con_tro.rsplit_once('/').unwrap();
    let o = g.pointer_mut(cha).unwrap().as_object_mut().unwrap();
    match gia_tri {
        Some(v) => { o.insert(khoa.to_string(), v); }
        None => { o.remove(khoa); }
    }
}

/// Sinh số ngẫu nhiên tất định (xorshift64).
pub struct Ngau(pub u64);
impl Ngau {
    pub fn so(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Mọi con trỏ trong cây `v` (kể cả phần tử mảng).
pub fn cac_con_tro(v: &Value, dd: String, ra: &mut Vec<String>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, x)| cac_con_tro(x, format!("{dd}/{k}"), ra)),
        Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| cac_con_tro(x, format!("{dd}/{i}"), ra)),
        _ => {}
    }
    ra.push(dd);
}
