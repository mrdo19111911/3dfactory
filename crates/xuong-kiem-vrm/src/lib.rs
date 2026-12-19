//! Bộ kiểm VRM 1.0 tự viết theo đặc tả (VRMC_vrm-1.0, VRMC_springBone-1.0 trên glTF 2.0), độc lập bộ ghi.
//! Interface ở `kieu`; mỗi nhóm quy tắc một file `qt_*`; dữ liệu giả 7 mẫu ở `gia`; lệnh ở `chay`.

pub mod chay;
pub mod doc_acc;
pub mod gia;
pub mod gia_bin;
pub mod gia_json;
pub mod kieu;
pub mod ma_loi;
pub mod qt_bieu_cam;
pub mod qt_gltf;
pub mod qt_humanoid;
pub mod qt_lo_xo;
pub mod qt_meta;
pub mod tach_glb;
