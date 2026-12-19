# Yêu cầu MAT -> XEM/XUẤT: nối độ nén nếp (`NenVung::do_dam`) vào đường xuất / shader nếp nhăn (2026-12-11)

Nguồn: MAT-9.2 (`xuong-mat-nep`). Mục này CHƯA nối: shader nếp nhăn của xem/xuất chưa nhận độ đậm theo vùng.

| # | yêu cầu | interface | đơn vị / giá trị | cách gọi |
|---|---|---|---|---|
| 1 | Mỗi khung, tính độ đậm nếp 8 vùng từ lưới đã biến dạng và đưa vào uniform/biến của shader nếp nhăn | `xuong_mat_nep::nen_vung::NenVung::moi(nghi: &[Vec3], tam: &[[u32;3]], uv: &[[f32;2]]) -> Result<NenVung, SaiSoDinh>` (dựng 1 lần từ lưới nghỉ + UV); `NenVung::do_dam(&mut self, bien: &[Vec3]) -> Result<DoDamNep, SaiSoDinh>` với `DoDamNep = [f32; 8]` (`SO_VUNG_NEP`, thứ tự `VungNep::TAT_CA`) | không thứ nguyên, 0..1: 0 = nghỉ hoặc giãn, 1 = nén >= 20 % (trung bình theo mặt nạ vùng); `bien` là toạ độ mét, cùng thứ tự đỉnh với `nghi` | dựng `NenVung` khi nạp nhân vật; mỗi khung sau khi trộn/skin lưới mặt gọi `do_dam(&luoi_bien_dang)`; kết quả 8 float đưa vào shader (không cấp phát mỗi khung) |
| 2 | Đường xuất ghi 8 hệ số này (nếu xuất hoạt ảnh nếp) | cùng `DoDamNep` | cùng trên | gọi `do_dam` cho từng khung xuất, ghi kênh 8 float |

Hiệu năng đo (MAT-9.2): p95 0,018 ms/khung (ngưỡng 0,3 ms), release; `do_dam` chỉ tính cạnh chạm đỉnh thuộc vùng nên tăng ít theo số đỉnh.
Lỗi `SaiSoDinh` = số đỉnh `bien` không khớp `nghi` (bỏ khung đó, giữ độ đậm khung trước).
Phía MAT giữ nguyên chữ ký; miền xem/xuất chỉ cần gọi, không cần sửa `xuong-mat-nep`.
