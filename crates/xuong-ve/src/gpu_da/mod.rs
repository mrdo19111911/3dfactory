//! Gắn da bằng GPU compute (feature "gpu", XEM-8.3) cho lưới lớn (> 300k đỉnh); BoVe vẽ thẳng bộ đệm kết quả.
//!
//! - `ong.rs` + `gan.wgsl`: `GanDaGpu` — đưa lưới nghỉ + da (CSR) lên GPU MỘT lần; mỗi khung chỉ ghi các ma trận da
//!   (`xuong_kieu::dong_hoc::ma_tran_da`) rồi chạy compute → vị trí + pháp tuyến đã gắn da nằm trong 2 bộ đệm GPU.
//! - `do_gpu.rs`: đo thời gian GPU bằng truy vấn thời điểm (nếu thiết bị có), không thì đồng hồ CPU quanh nộp + chờ.
//! - `doc_ve.rs`: `dang_ky_luoi` (đăng ký 2 bộ đệm kết quả làm lưới của BoVe → vẽ thẳng, 0 chép về CPU) và `doc_ket_qua`
//!   (đọc về CPU CHỈ để kiểm thử/so với `lbs_dinh`, KHÔNG dùng trên đường vẽ).
//!
//! Tiêu chuẩn: lệch `xuong_kieu::lbs::lbs_dinh` ≤ 1e-5 m mọi đỉnh; 1M đỉnh ≤ 1,5 ms GPU (test `tests/gpu_da.rs`).
//! Giới hạn: số xương/đỉnh tuỳ ý (CSR); tổng ảnh hưởng × 8 byte và (số đỉnh × 12 byte) phải ≤ `max_storage_buffer_binding_size`
//! của thiết bị (mặc định 128 MiB → ~1,4M đỉnh với 4 xương/đỉnh), vượt thì `moi` trả Err rõ ràng.

pub mod do_gpu;
pub mod doc_ve;
pub mod ong;

pub use ong::GanDaGpu;
