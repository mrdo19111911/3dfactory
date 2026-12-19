# XEM gửi XUẤT: bốn lỗi của bộ đọc GLB cũ (`xuong-xem/src/doc`) — đừng lặp lại trong `xuong-glb`

Nguồn: đợt kiểm độc lập `ke_hoach/bao_cao/kiem_xuong_xem.md`; đã sửa ở mục XEM-0.4 (2026-12-10).
Mọi test dựng GLB bằng byte (hàm dựng chung: `crates/xuong-xem/tests/glb_tu_dung/mod.rs`) — có thể chép sang `xuong-glb`.

| # | Lỗi | Cách tái hiện | Luật sửa đã áp dụng | Test |
|---|---|---|---|---|
| 1 | Lưới KHÔNG skin nhưng là con/cháu của một joint (mắt, răng, phụ kiện) bị nướng biến đổi nghỉ rồi để hàng da rỗng → đứng yên khi xương động | joint "goc" → nút không-joint (dời + xoay) → nút lưới; quay "goc" 90° | Leo từ chính nút lên, gặp joint gần nhất x (thuộc skin dùng làm khung) thì gắn cứng trọng số 1. Đỉnh lưu q = (W_x(nghỉ)·IBM_x)⁻¹·W_nút·p (delta nút gạt nhân phần tuyến tính) → khi gắn da W_x·IBM_x·q = W_x(tư thế)·W_x(nghỉ)⁻¹·W_nút·p: đi theo xương, tư thế nghỉ trùng cảnh glTF cả khi IBM lệch. Ma trận suy biến hoặc không có tổ tiên joint → như cũ | `tests/doc_loi.rs::loi1_luoi_con_cua_xuong_di_theo_xuong` (IBM khớp và IBM lệch; lệch ≤ 1e-5 m) |
| 2 | Số khung hoạt ảnh không có trần → mốc lạc 1e6 s hoặc bước đều cực nhỏ cấp phát hàng chục triệu khung | (a) mốc [0, 1, 1e6]; (b) hai kênh bước 2 µs cách nhau 1 s | Kiểm TRƯỚC khi cấp phát: fps suy từ bước đều ≤ 1000, số khung ≤ 100 000; vượt → `Err` nêu số khung / fps | `tests/doc_loi.rs::loi2_hoat_anh_qua_nhieu_khung_tra_loi_nhanh` (Err < 1 s) |
| 3 | Accessor thưa (sparse) không được kiểm; count = 0 làm crate gltf trừ tràn (panic ở debug); accessor không view với count khổng lồ → cấp phát lớn | giá trị thưa tràn view; chỉ số thưa ≥ count; count thưa = 0; accessor không view count 4e9 | count ≥ 1; 1 ≤ count thưa ≤ count; chỉ số + giá trị thưa nằm trọn trong view; chỉ số < count và tăng dần; accessor không view: count ≤ 2^24. Accessor không view, không thưa = toàn 0 (hợp lệ theo chuẩn — crate gltf 1.4.1 chặt hơn chuẩn, nên đọc bằng `from_slice_without_validation` rồi tự chạy validate, bỏ đúng lỗi `accessors[i].bufferView: Missing`) | `tests/doc_loi_2.rs::loi3_thua_dung_doc_duoc`, `loi3_thua_hong_tra_loi_khong_panic`, `loi3_khong_view_khong_thua_la_0` |
| 4 | Nút gạt KHÔNG tên ở các mesh khác nhau đều thành `hinh_k` → gộp nhầm một thanh trượt | hai mesh, mỗi mesh một target không tên | Tên mặc định `<tên mesh nếu duy nhất, không thì luoi_<chỉ số>>_hinh_<k>`; nút gạt CÓ tên trùng nhau ở nhiều mesh vẫn gộp (chủ ý); một mesh dùng ở nhiều nút vẫn một thanh | `tests/doc_loi_2.rs::loi4_nut_gat_khong_ten_khong_gop_giua_cac_luoi`, `loi4_nut_gat_cung_ten_van_gop` |

Vòng 2 (kiểm độc lập tìm thêm, đã sửa; test `tests/doc_loi_3.rs`):
- **fps = 0 → NaN → panic** khi mốc cách đều > 50 s (`[0, 60, 120]`, file hợp lệ): chỉ làm tròn fps khi ≥ 1; fps luôn hữu hạn > 0 (không thì 30); thời điểm khung tính bằng f64 để rơi đúng mốc gốc; hàm kẹp chặn `tg` NaN và `b == 0`. Bước mốc trung bình ≤ 1 µs → Err (một hay nhiều kênh như nhau). Test `v2_moc_thua_fps_khong_ve_0_va_dung_tai_moc`, `v2_buoc_1us_tra_loi_nhat_quan`.
- **Trần tổng khung × kênh của cả file ≤ 2·10⁷** (kênh weights tính mỗi nút gạt một kênh), kiểm ở lượt đầu trước khi lấy mẫu bất kỳ hoạt ảnh nào. Tên mặc định nút gạt không được trùng tên thật của mesh khác (`luoi_1` thật ≠ mesh không tên số 1). Test `v2_tran_tong_khung_nhan_kenh`, `v2_ten_mesh_trung_ten_mac_dinh_khong_gop`.

## Bộ đọc cũ CHƯA đọc (bộ đọc trong `xuong-glb` cần tự quyết)
- UV (TEXCOORD_n), pháp tuyến/tiếp tuyến của file (tự tính lại pháp tuyến), màu đỉnh.
- Ảnh/texture, sampler, vật liệu (kể cả KHR_*): bỏ hết.
- Chỉ dùng skin ĐẦU TIÊN làm khung xương; joint của skin khác bị bỏ trọng số.
- Gộp mọi nút có lưới thành một lưới, không xét scene; primitive không phải TRIANGLES bị bỏ.
- Nút gạt: chỉ POSITION (bỏ delta pháp tuyến/tiếp tuyến); hoạt ảnh CUBICSPLINE chỉ lấy giá trị (bỏ tiếp tuyến), lấy mẫu lại đều.
- Kênh hoạt ảnh nhắm nút không phải joint (trừ weights) bị bỏ; camera, đèn, extras khác (ngoài `targetNames`) bỏ.
