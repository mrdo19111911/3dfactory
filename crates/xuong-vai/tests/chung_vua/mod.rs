//! Tiện ích test VAI-2.3 trên dữ liệu THẬT: thân A (antonia_e qua `xuong-nguon`, chỉ đọc — cùng nguồn với
//! `chung_vay` / `xuong-toc/tests/chung_than`), kho `quan_ao/` (chỉ đọc, danh sách bộ CHỈ qua `nap_kho`),
//! bộ đọc GLB tối giản (`glb`), ảnh 2 góc (`anh`).
#![allow(dead_code)]

pub mod anh;
pub mod glb;

use serde_json::Value;
use std::path::{Path, PathBuf};
use xuong_kieu::kieu::{NhanVat, TuyChonDung};
use xuong_vai::kieu::ThanMac;

/// Gốc dự án (`D:\single-person-v4`).
pub fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

/// Thư mục kho đồ `quan_ao/`.
pub fn thu_muc_kho() -> PathBuf {
    goc_du_an().join("quan_ao")
}

/// Thư mục ra `xuong/_thu/vua/` (tạo nếu thiếu).
pub fn thu_muc_ra() -> PathBuf {
    let d = goc_du_an().join("xuong").join("_thu").join("vua");
    std::fs::create_dir_all(&d).expect("tạo _thu/vua");
    d
}

/// Thân A thật (tư thế nghỉ); None khi thiếu tệp nguồn.
pub fn nap_than_a() -> Option<NhanVat> {
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&goc_du_an());
    if !p.exists() {
        println!("BỎ QUA: không có {}", p.display());
        return None;
    }
    let nv = xuong_nguon::doc_ncm::nap(&p).map_err(|e| println!("BỎ QUA: đọc lỗi {e}")).ok()?;
    let kq = xuong_nguon::dung::tu_newcharmorph(&nv, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default())
        .map_err(|e| println!("BỎ QUA: dựng lỗi {e}"))
        .ok()?;
    Some(kq.nv)
}

/// Thiếu thân A (hoặc đầu vào bắt buộc) là ĐỎ, không `return` xanh giả; bỏ qua có chủ ý: env `XUONG_CHO_THIEU_THAN_A=1`.
pub fn bat_buoc<T>(o: Option<T>, mo_ta: &str) -> Option<T> {
    if o.is_none() {
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "THIẾU DỮ LIỆU: {mo_ta}; test này không được bỏ qua êm (bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1)");
        println!("BỎ QUA: {mo_ta} (XUONG_CHO_THIEU_THAN_A=1)");
    }
    o
}

/// `nap_than_a` nhưng thiếu dữ liệu là ĐỎ (trừ khi `XUONG_CHO_THIEU_THAN_A=1`).
pub fn nap_than_a_bat_buoc() -> Option<NhanVat> {
    bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)")
}

/// Thân dạng `ThanMac` của `nv` (không mốc).
pub fn mac(nv: &NhanVat) -> ThanMac<'_> {
    ThanMac { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] }
}

/// `cao_nguoi_m` của các bộ có tên trong `ten` (danh sách đã qua `nap_kho`; mục khác của json không đọc),
/// cùng thứ tự; thiếu → None.
pub fn cao_nguon(json: &str, ten: &[String]) -> Vec<Option<f32>> {
    let g: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let ds = g["bo"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    ten.iter()
        .map(|t| {
            ds.iter()
                .find(|o| o["bo"].as_str() == Some(t.as_str()))
                .and_then(|o| o["cao_nguoi_m"].as_f64())
                .map(|x| x as f32)
        })
        .collect()
}
