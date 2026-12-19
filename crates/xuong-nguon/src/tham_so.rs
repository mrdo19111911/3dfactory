//! NGUON-2.3 — JSON `newcharmorph.tham_so` v1 ↔ `ThamSo`.
//!
//! Đáp án Python: `newcharmorph/tham_so.py` (`luu_tham_so`, `nap_tham_so`).
//! Dạng file: `{"dinh_dang": "newcharmorph.tham_so", "phien_ban": 1, "gia_tri": {tên: số}, "meta": {tên: số},
//! "kieu": "", "ti_le": 1.0, "tinh_tien": [x,y,z], "tu_the": {xương: [x,y,z]}}`; utf-8 thật (ensure_ascii=False),
//! indent 1. Thiếu khoá = mặc định (`ThamSo::default`). Sai dinh_dang / phien_ban / không phải object → lỗi.
//! `tu_the`/`tinh_tien` phải đúng 3 số. Không ghi đè khi `ghi_de = false` (`LoiNguon::DaCo`).
//! Kiểm: đọc cả 9 file `newcharmorph/du_lieu/tham_so_*.json`, số thanh trùng Python (385/709/198/208);
//! ghi → đọc khứ hồi bằng tuyệt đối.
//!
//! Khác Python: thứ tự khoá trong `gia_tri`/`meta`/`tu_the` theo tên (BTreeMap); số viết kiểu ryu (`1e-5` thay
//! `1e-05`) — đọc lại ra đúng cùng f64. Đọc số cần serde_json tính năng `float_roundtrip` (bật trong Cargo.toml của
//! crate): bộ đọc mặc định lệch 1 ULP ở ~11 % số so với Python `float()`; golden `vang/nguon/tham_so.npz` kiểm lệch 0. Giá trị phải là số JSON (Python `float()` nhận cả chuỗi số); số không hữu
//! hạn không ghi được (Python ghi `NaN` — không phải JSON chuẩn) → `LoiNguon::KhongHoTro`.

use crate::kieu::{LoiNguon, ThamSo};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// Giá trị khoá "dinh_dang".
pub const DINH_DANG: &str = "newcharmorph.tham_so";
/// Phiên bản đọc/ghi.
pub const PHIEN_BAN: i64 = 1;

/// Đọc file JSON.
pub fn nap(p: &Path) -> Result<ThamSo, LoiNguon> {
    let s = std::fs::read_to_string(p).map_err(|e| LoiNguon::Io(p.display().to_string(), e))?;
    tu_json(&s, &p.display().to_string())
}

/// Ghi file JSON; `ghi_de = false` và file đã có → `LoiNguon::DaCo`.
/// Không ghi đè thì mở bằng `create_new` (nguyên tử): file xuất hiện giữa lúc kiểm và lúc ghi vẫn ra `DaCo`.
pub fn ghi(p: &Path, ts: &ThamSo, ghi_de: bool) -> Result<(), LoiNguon> {
    let da_co = || LoiNguon::DaCo(p.display().to_string());
    // Kiểm sớm để giữ thứ tự lỗi cũ (file đã có báo DaCo trước lỗi số không hữu hạn).
    if !ghi_de && p.exists() {
        return Err(da_co());
    }
    let s = sang_json(ts)?;
    let io = |e: std::io::Error| LoiNguon::Io(p.display().to_string(), e);
    if ghi_de {
        return std::fs::write(p, s).map_err(io);
    }
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => da_co(),
        _ => io(e),
    })?;
    std::io::Write::write_all(&mut f, s.as_bytes()).map_err(io)
}

/// Phân tích chuỗi JSON. `tep` chỉ để ghi vào thông báo lỗi.
pub fn tu_json(s: &str, tep: &str) -> Result<ThamSo, LoiNguon> {
    let goc: Value = serde_json::from_str(s).map_err(|e| LoiNguon::Json(tep.into(), e.to_string()))?;
    let Value::Object(d) = goc else {
        return Err(LoiNguon::DinhDang { tep: tep.into(), co: "(không phải object JSON)".into() });
    };
    match d.get("dinh_dang") {
        Some(Value::String(x)) if x == DINH_DANG => {}
        khac => return Err(LoiNguon::DinhDang { tep: tep.into(), co: khac.map_or(String::new(), chuoi_cua) }),
    }
    let pb = d.get("phien_ban").and_then(Value::as_f64);
    if pb != Some(PHIEN_BAN as f64) {
        return Err(LoiNguon::PhienBan { tep: tep.into(), co: pb.map(|x| x as i64), can: PHIEN_BAN });
    }
    let loi = |m: String| LoiNguon::Json(tep.into(), m);
    let mut p = ThamSo {
        gia_tri: bang(&d, "gia_tri", so).map_err(loi)?,
        meta: bang(&d, "meta", so).map_err(loi)?,
        tu_the: bang(&d, "tu_the", |v, k| bo_ba(v, &format!("tu_the['{k}']"), tep)).map_err(loi)?,
        ..ThamSo::default()
    };
    match d.get("kieu") {
        None => {}
        Some(Value::String(x)) => p.kieu = x.clone(),
        Some(x) => return Err(loi(format!("kieu phải là chuỗi, nhận {x}"))),
    }
    if let Some(v) = d.get("ti_le") {
        p.ti_le = so(v, "ti_le").map_err(loi)?;
    }
    if let Some(v) = d.get("tinh_tien") {
        p.tinh_tien = bo_ba(v, "tinh_tien", tep).map_err(loi)?;
    }
    Ok(p)
}

fn chuoi_cua(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        x => x.to_string(),
    }
}

fn so(v: &Value, ten: &str) -> Result<f64, String> {
    v.as_f64().ok_or_else(|| format!("'{ten}': cần số, nhận {v}"))
}

fn bo_ba(v: &Value, ten: &str, tep: &str) -> Result<[f64; 3], String> {
    let a = v.as_array().ok_or_else(|| format!("{ten}: cần mảng 3 số, nhận {v}"))?;
    if a.len() != 3 {
        return Err(LoiNguon::SaiCo { vat: format!("{tep}: {ten}"), can: 3, co: a.len() }.to_string());
    }
    Ok([so(&a[0], ten)?, so(&a[1], ten)?, so(&a[2], ten)?])
}

/// Đọc khoá object `khoa` (thiếu = rỗng) thành bảng tên → T.
fn bang<T>(
    d: &Map<String, Value>,
    khoa: &str,
    f: impl Fn(&Value, &str) -> Result<T, String>,
) -> Result<BTreeMap<String, T>, String> {
    match d.get(khoa) {
        None => Ok(BTreeMap::new()),
        Some(Value::Object(m)) => m.iter().map(|(k, v)| Ok((k.clone(), f(v, k)?))).collect(),
        Some(x) => Err(format!("{khoa} phải là object, nhận {x}")),
    }
}

/// Số JSON (ryu, ngắn nhất mà đọc lại đúng f64); không hữu hạn → lỗi.
fn viet_so(x: f64, ten: &str) -> Result<String, LoiNguon> {
    serde_json::Number::from_f64(x)
        .map(|n| n.to_string())
        .ok_or_else(|| LoiNguon::KhongHoTro(format!("tham số '{ten}' = {x} không hữu hạn, JSON không ghi được")))
}

fn viet_chuoi(s: &str) -> String {
    Value::String(s.to_string()).to_string()
}

/// Mảng 3 số, indent 1 như `json.dump(indent=1)` ở độ sâu `sau`.
fn viet_ba(v: &[f64; 3], ten: &str, sau: usize) -> Result<String, LoiNguon> {
    let (le, le_dong) = (" ".repeat(sau + 1), " ".repeat(sau));
    let so: Vec<String> = v.iter().map(|&x| viet_so(x, ten).map(|s| format!("{le}{s}"))).collect::<Result<_, _>>()?;
    Ok(format!("[\n{}\n{le_dong}]", so.join(",\n")))
}

/// Object ở độ sâu 1 (giá trị đã viết sẵn); rỗng → `{}`.
fn viet_object(muc: Vec<(String, String)>) -> String {
    if muc.is_empty() {
        return "{}".into();
    }
    let dong: Vec<String> = muc.into_iter().map(|(k, v)| format!("  {}: {v}", viet_chuoi(&k))).collect();
    format!("{{\n{}\n }}", dong.join(",\n"))
}

/// Chuỗi JSON (indent 1, utf-8 thật) như `luu_tham_so`.
pub fn sang_json(ts: &ThamSo) -> Result<String, LoiNguon> {
    let so_bang = |m: &BTreeMap<String, f64>| -> Result<String, LoiNguon> {
        let muc = m.iter().map(|(k, &v)| Ok((k.clone(), viet_so(v, k)?))).collect::<Result<_, LoiNguon>>()?;
        Ok(viet_object(muc))
    };
    let tu_the = ts.tu_the.iter().map(|(k, v)| Ok((k.clone(), viet_ba(v, k, 2)?))).collect::<Result<_, LoiNguon>>()?;
    let mut s = String::from("{\n");
    let _ = writeln!(s, " \"dinh_dang\": {},", viet_chuoi(DINH_DANG));
    let _ = writeln!(s, " \"phien_ban\": {PHIEN_BAN},");
    let _ = writeln!(s, " \"gia_tri\": {},", so_bang(&ts.gia_tri)?);
    let _ = writeln!(s, " \"meta\": {},", so_bang(&ts.meta)?);
    let _ = writeln!(s, " \"kieu\": {},", viet_chuoi(&ts.kieu));
    let _ = writeln!(s, " \"ti_le\": {},", viet_so(ts.ti_le, "ti_le")?);
    let _ = writeln!(s, " \"tinh_tien\": {},", viet_ba(&ts.tinh_tien, "tinh_tien", 1)?);
    let _ = write!(s, " \"tu_the\": {}\n}}", viet_object(tu_the));
    Ok(s)
}

#[cfg(test)]
#[path = "tham_so_thu.rs"]
mod thu;
