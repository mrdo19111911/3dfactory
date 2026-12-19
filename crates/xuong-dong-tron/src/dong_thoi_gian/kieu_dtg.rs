//! Dựng, thêm clip, thời lượng, lưu/đọc JSON của `DongThoiGian`.
//!
//! JSON: `{"phien_ban": 1, "clip": [{ten, fps, so_khung, so_xuong, lap, xoay: [x,y,z,w,…], tinh_tien: [x,y,z,…],
//! hinh: [[tên, [..]], …], meta: {khoá: chuỗi}}], "ray": [...serde của Ray...]}`. Số f32 ghi qua f64 nên đọc lại
//! đúng từng bit.

use super::ray::ket_thuc;
use crate::kieu::{ChuyenDong, DongThoiGian, LoiDong, Ray};
use glam::{Quat, Vec3};
use serde_json::{json, Value};

fn sai(s: impl Into<String>) -> LoiDong {
    LoiDong::ThamSoSai(format!("doc_json: {}", s.into()))
}

fn clip_json(c: &ChuyenDong) -> Value {
    let xoay: Vec<f32> = c.xoay.iter().flat_map(|q| q.to_array()).collect();
    let tt: Vec<f32> = c.tinh_tien.iter().flat_map(|v| v.to_array()).collect();
    json!({ "ten": c.ten, "fps": c.fps, "so_khung": c.so_khung, "so_xuong": c.so_xuong, "lap": c.lap,
            "xoay": xoay, "tinh_tien": tt, "hinh": c.hinh, "meta": c.meta })
}

fn so_f32(v: &Value, k: &str) -> Result<Vec<f32>, LoiDong> {
    let a = v.get(k).and_then(Value::as_array).ok_or_else(|| sai(format!("thiếu mảng '{k}'")))?;
    a.iter().map(|x| x.as_f64().map(|f| f as f32).ok_or_else(|| sai(format!("'{k}' có phần tử không phải số")))).collect()
}

fn clip_tu_json(v: &Value) -> Result<ChuyenDong, LoiDong> {
    let so = |k: &str| v.get(k).and_then(Value::as_u64).map(|x| x as usize).ok_or_else(|| sai(format!("thiếu '{k}'")));
    let (f, b) = (so("so_khung")?, so("so_xuong")?);
    let xoay = so_f32(v, "xoay")?;
    let tt = so_f32(v, "tinh_tien")?;
    if xoay.len() != 4 * f * b || tt.len() != 3 * f * b {
        return Err(sai("độ dài xoay/tinh_tien khác so_khung × so_xuong"));
    }
    let hinh: Vec<(String, Vec<f32>)> =
        serde_json::from_value(v.get("hinh").cloned().unwrap_or(json!([]))).map_err(|e| sai(e.to_string()))?;
    if hinh.iter().any(|(_, x)| x.len() != f) {
        return Err(sai("kênh hinh dài khác so_khung"));
    }
    Ok(ChuyenDong {
        ten: v.get("ten").and_then(Value::as_str).unwrap_or("").to_string(),
        fps: v.get("fps").and_then(Value::as_f64).ok_or_else(|| sai("thiếu 'fps'"))? as f32,
        so_khung: f,
        so_xuong: b,
        xoay: xoay.chunks(4).map(|q| Quat::from_xyzw(q[0], q[1], q[2], q[3])).collect(),
        tinh_tien: tt.chunks(3).map(|t| Vec3::new(t[0], t[1], t[2])).collect(),
        hinh,
        lap: v.get("lap").and_then(Value::as_bool).unwrap_or(false),
        meta: serde_json::from_value(v.get("meta").cloned().unwrap_or(json!({}))).map_err(|e| sai(e.to_string()))?,
    })
}

impl DongThoiGian {
    /// Dòng thời gian rỗng.
    pub fn moi() -> Self {
        DongThoiGian::default()
    }

    /// Thêm clip vào kho, trả chỉ số (`DoanClip::nguon`).
    pub fn them_clip(&mut self, cd: ChuyenDong) -> usize {
        self.clip.push(cd);
        self.clip.len() - 1
    }

    /// Thời lượng (giây) = điểm kết thúc muộn nhất của mọi đoạn trên mọi ray (không có đoạn → 0).
    pub fn thoi_luong(&self) -> f64 {
        self.ray.iter().flat_map(|r| r.doan.iter()).map(ket_thuc).filter(|x| x.is_finite()).fold(0.0, f64::max)
    }

    /// Ghi ra chuỗi JSON (clip ghi đủ xoay/tinh_tien/hinh/meta; ray qua serde).
    pub fn luu_json(&self) -> String {
        let clip: Vec<Value> = self.clip.iter().map(clip_json).collect();
        json!({ "phien_ban": 1, "clip": clip, "ray": self.ray }).to_string()
    }

    /// Đọc lại từ chuỗi JSON của `luu_json`. Hỏng → `ThamSoSai` nêu lý do.
    pub fn doc_json(chu: &str) -> Result<DongThoiGian, LoiDong> {
        let v: Value = serde_json::from_str(chu).map_err(|e| sai(e.to_string()))?;
        let clip = v.get("clip").and_then(Value::as_array).ok_or_else(|| sai("thiếu 'clip'"))?;
        let clip = clip.iter().map(clip_tu_json).collect::<Result<Vec<_>, _>>()?;
        let ray: Vec<Ray> =
            serde_json::from_value(v.get("ray").cloned().ok_or_else(|| sai("thiếu 'ray'"))?).map_err(|e| sai(e.to_string()))?;
        Ok(DongThoiGian { clip, ray })
    }
}
