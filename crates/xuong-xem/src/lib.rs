//! xuong-xem: cửa sổ xem 3D, gắn da bằng CPU nên không giới hạn số xương mỗi đỉnh.
//! Mỗi module một việc, chỉ nói chuyện qua `kieu`:
//!   doc  — đọc GLB → NhanVat           gia  — nhân vật giả để thử
//!   da   — tư thế → lưới (CPU)         hoat — lấy mẫu hoạt ảnh
//!   ve   — cửa sổ, máy quay, wgpu      bang — bảng điều khiển egui
//!   ung_dung — ghép tất cả            khoi_chay — đọc dòng lệnh cho `main.rs`
//! Kiểu trùng nghĩa với lõi (`Trs`, `Da`, `Hinh`, `HoatAnh`, `KenhXuong`, `TuThe`) lấy từ `xuong-kieu`;
//! lấy mẫu hoạt ảnh dùng `xuong_kieu::doi_hoat`; gắn da giữ đường nhanh riêng (so với `xuong_kieu::lbs`).
//! `main.rs.cho` là bản cũ không còn dùng (giữ theo quyết định của người dùng).
pub mod bang;
pub mod da;
pub mod doc;
pub mod gia;
pub mod hoat;
pub mod khoi_chay;
pub mod kieu;
pub mod ung_dung;
pub mod ve;
