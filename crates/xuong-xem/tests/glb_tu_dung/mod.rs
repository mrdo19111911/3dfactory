//! Dựng GLB bằng byte cho các test đọc file (dùng chung giữa `doc_loi.rs` và `doc_loi_2.rs`).
#![allow(dead_code)]
use glam::Mat4;
use std::path::Path;
use xuong_xem::doc::doc_glb;
use xuong_xem::kieu::NhanVat;

/// Gom bộ đệm nhị phân + bufferView + accessor (JSON thô).
#[derive(Default)]
pub struct Dung {
    pub bin: Vec<u8>,
    pub view: Vec<String>,
    pub acc: Vec<String>,
}

impl Dung {
    /// Thêm byte (căn 4) và một bufferView trọn đoạn đó; trả chỉ số view.
    pub fn view(&mut self, du_lieu: &[u8]) -> usize {
        let dau = self.bin.len();
        self.bin.extend_from_slice(du_lieu);
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        self.view.push(format!(r#"{{"buffer":0,"byteOffset":{dau},"byteLength":{}}}"#, du_lieu.len()));
        self.view.len() - 1
    }

    /// Thêm accessor viết sẵn JSON; trả chỉ số.
    pub fn acc_tho(&mut self, json: String) -> usize {
        self.acc.push(json);
        self.acc.len() - 1
    }

    /// Accessor f32 có view riêng.
    pub fn f32(&mut self, v: &[f32], thanh_phan: usize, kieu: &str, them: &str) -> usize {
        let v_id = self.view(&byte_f32(v));
        let so = v.len() / thanh_phan;
        self.acc_tho(format!(r#"{{"bufferView":{v_id},"componentType":5126,"count":{so},"type":"{kieu}"{them}}}"#))
    }

    /// Accessor VEC3 vị trí, tự điền min/max (glTF bắt buộc cho POSITION).
    pub fn vi_tri(&mut self, v: &[f32]) -> usize {
        let them = min_max(v);
        self.f32(v, 3, "VEC3", &them)
    }

    /// Accessor chỉ số u16 (SCALAR).
    pub fn u16(&mut self, v: &[u16]) -> usize {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        let v_id = self.view(&b);
        self.acc_tho(format!(r#"{{"bufferView":{v_id},"componentType":5123,"count":{},"type":"SCALAR"}}"#, v.len()))
    }

    pub fn mat4(&mut self, m: &[Mat4]) -> usize {
        let v: Vec<f32> = m.iter().flat_map(|x| x.to_cols_array()).collect();
        self.f32(&v, 16, "MAT4", "")
    }

    /// Ghép phần thân JSON (không có asset/buffers/bufferViews/accessors) thành tệp GLB.
    pub fn glb(&self, than: &str) -> Vec<u8> {
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},{than},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,
            self.bin.len(),
            self.view.join(","),
            self.acc.join(",")
        );
        let mut json = json.into_bytes();
        while json.len() % 4 != 0 {
            json.push(b' ');
        }
        let tong = 12 + 8 + json.len() + 8 + self.bin.len();
        let mut ra = Vec::with_capacity(tong);
        ra.extend_from_slice(b"glTF");
        ra.extend_from_slice(&2u32.to_le_bytes());
        ra.extend_from_slice(&(tong as u32).to_le_bytes());
        ra.extend_from_slice(&(json.len() as u32).to_le_bytes());
        ra.extend_from_slice(b"JSON");
        ra.extend_from_slice(&json);
        ra.extend_from_slice(&(self.bin.len() as u32).to_le_bytes());
        ra.extend_from_slice(b"BIN\0");
        ra.extend_from_slice(&self.bin);
        ra
    }
}

pub fn byte_f32(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Chuỗi `,"min":[..],"max":[..]` cho dữ liệu VEC3.
pub fn min_max(v: &[f32]) -> String {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for c in v.chunks_exact(3) {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    format!(r#","min":[{},{},{}],"max":[{},{},{}]"#, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2])
}

/// Ghi GLB ra tệp tạm riêng cho tên test, đọc bằng `doc_glb`, rồi dọn tệp tạm vừa ghi.
pub fn doc_byte(ten: &str, du_lieu: &[u8]) -> Result<NhanVat, String> {
    let tep = std::env::temp_dir().join(format!("xuong_xem_{ten}_{}.glb", std::process::id()));
    std::fs::write(&tep, du_lieu).unwrap();
    let kq = doc_glb(Path::new(&tep));
    let _ = std::fs::remove_file(&tep);
    kq
}

/// Như `doc_byte` nhưng bắt panic: Err("PANIC") nếu bộ đọc panic.
pub fn doc_khong_panic(ten: &str, du_lieu: &[u8]) -> Result<Result<NhanVat, String>, String> {
    std::panic::catch_unwind(|| doc_byte(ten, du_lieu)).map_err(|_| "PANIC".to_string())
}
