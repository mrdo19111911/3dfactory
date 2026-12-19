# Yêu cầu MAT → LOI (từ mục MAT-0.1/0.2, 2026-12-10)

Kiểu tạm hiện ở `xuong/crates/xuong-mat/src/tam.rs` (xuất lại qua `xuong_mat::kieu`). Khi lõi có, `tam.rs` chỉ còn
`pub use` sang lõi — chữ ký công khai của MAT không đổi.

| # | yêu cầu | chữ ký đề nghị | lý do | MAT làm tạm |
|---|---|---|---|---|
| 1 | Nhóm trọng số đỉnh theo TÊN (CSR theo nhóm) | `pub struct NhomTrongSo { pub ten: Vec<String>, pub con_tro: Vec<u32>, pub dinh: Vec<u32>, pub trong_so: Vec<f32> }` + `rong()`, `them(&mut self, ten: &str, dinh: &[u32], trong_so: &[f32])`, `so_nhom()`, `nhom(&self, ten) -> Option<(&[u32], &[f32])>`; bất biến: `con_tro.len() = số nhóm + 1`, đỉnh mỗi nhóm tăng dần | `VaoVung.nhom`; NGUON phải cấp 93 nhóm vùng đầu KHÔNG gộp vào `head` (cũng dùng cho tách răng/lưỡi MAT-3.1) | `xuong_mat::tam::NhomTrongSo` |
| 2 | Khớp rigify dạng tổ hợp đỉnh theo tên | `pub struct KhopRigify { pub ten: Vec<String>, pub khop: Vec<KhopDinh> }` + `them(&mut self, ten, KhopDinh)`, `tim(&self, ten) -> Option<&KhopDinh>`; tên kiểu Python `joint_<xương>_head`/`_tail` | `VaoVung.khop`, MAT-4.1 dựng 83 xương rigify | `xuong_mat::tam::KhopRigify` |
| 3 | (tuỳ chọn) `HoatAnh` có kênh trọng số hình theo tên (52 ARKit) | — | DONG/GD phát TrongNut theo thời gian | chưa cần ở khung |

Đã có ở lõi, MAT đã chuyển sang dùng: `KhopDinh`, `Hinh` thưa, `Da` CSR không giới hạn (`cat_k`), `ke_dinh`,
`lbs::phap_tuyen` (bọc trong `xuong_mat::tam::phap_tuyen_tam` và `xuong_mat_hinh::khung_dinh::phap_tuyen`).
Ghi chú: 04_mat.md gọi lưới là `Luoi`; MAT dùng `NhanVat` (tên chuẩn của lõi) cho `VaoVung.luoi`.
