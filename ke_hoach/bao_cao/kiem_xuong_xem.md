# Kiểm độc lập `xuong-xem` + `xuong --cua-so` (2026-12-10)

Người kiểm không phải tác giả. Không sửa code sản phẩm; chỉ thêm `crates/xuong-xem/tests/kiem_doc_lap.rs` (7 test, 1 bỏ qua mặc định).
Nháp: `C:\Users\Ryzen\AppData\Local\Temp\claude\s\778102701058\scratchpad\kiem_xem\`.

## Kết luận từng lời khai

| Lời khai | Kết quả | Số đo |
|---|---|---|
| `cargo test -p xuong-xem` 40 qua + 1 bỏ qua | ĐÚNG | 14+6+9+4+7 = 40 qua, 1 bỏ qua (`da.rs`) |
| `cargo test -p xuong-cli` 33 qua | ĐÚNG | `test result: ok. 33 passed; 0 failed` |
| Gắn da ~0,9 ms/khung trên người thật | ĐÚNG | app 0,92 ms (183 lần); bảng 0,89 ms; bài đo riêng (release) 0,819 ms. Bài đo cũ `da.rs` là lưới giả 12 xương/đỉnh: 1,462 ms |
| Đường >8 xương/đỉnh đúng | ĐÚNG | so với LBS tự viết (Σ w·W·IBM·p, thế giới đệ quy, co giãn không đều), 12–20 xương/đỉnh, 3 hạt giống: lệch tối đa 2,6e-7 / 2,7e-7 / 3,6e-7 m |
| Pháp tuyến chuẩn hoá, hướng ra ngoài | ĐÚNG | cầu xoay 69°: cos nhỏ nhất 0,9997; ống: 0,9990; ‖n‖−1 < 1e-5 |
| Đọc GLB đúng | ĐÚNG | tư thế nghỉ lệch lưới gốc 3,6e-7 m; \|Σw−1\| tối đa 2,4e-7; 0 đỉnh không xương; không có chỉ số ngoài phạm vi |
| Hoạt ảnh nối kín | ĐÚNG | `di_bo` 32 khung @30 fps: bước giữa hai khung thường có trung vị 0,077 m (lớn nhất 0,123); khung cuối→khung 0 là 0,043 m; t = 32/30 s trùng khung 0 (< 1e-4) |
| File hỏng → Err, giữ nhân vật cũ, không panic | ĐÚNG | cắt 10/50/99 % → Err; 12 bản hỏng byte ngẫu nhiên → 12 Err, 0 panic; trong app: bản ghi dở 50 % → giữ nhân vật cũ, trạng thái "LỖI ĐỌC" |
| Nạp lại nóng khi file đổi | ĐÚNG (phía CPU) | nạp lại 6 lần liên tiếp, đường dẫn `thư mục có dấu\nhân vật thử.glb` (có dấu và dấu cách); file bị xoá → giữ bản cũ. Phía GPU chỉ đọc code: `Luoi::dung_lai` thay cả struct nên bộ đệm cũ được trả, không thấy rò |
| Bảng trái không che nhân vật | ĐÚNG | ảnh chụp: nhân vật nằm trọn bên phải bảng; vùng vẽ 3D = cửa sổ trừ phần bảng (`vung_3d`) |
| `xuong luong … --cua-so \| tail` không treo | KHÔNG KIỂM ĐƯỢC bằng cách chạy (lệnh sẽ mở thêm một cửa sổ) | đọc code: `cua_so.rs:73-104` tạm tắt cờ kế thừa của 3 handle chuẩn, dùng DETACHED_PROCESS; cách làm hợp lý |

## Lỗi tìm thấy (nặng → nhẹ)

1. **Vừa — lưới không có skin nhưng là con của một xương thì đứng yên.** `src/doc/luoi.rs:37-40` nướng biến đổi thế giới lúc nghỉ vào đỉnh và để hàng da rỗng, nên các bộ phận gắn cứng vào xương (mắt, răng, phụ kiện con của xương đầu) không đi theo khi xương chuyển động. `nguoi_khung` không bị (0 đỉnh không xương), nhưng file khác thì sẽ bị.
2. **Vừa — số khung không có trần.** `src/doc/hoat.rs:87`: `so = (cuoi−dau)·fps + 1`. Một mốc lạc ở thời điểm rất lớn (ví dụ 1e6 s), hoặc các bước đều nhưng cực nhỏ (fps tới 1e6), sẽ làm cấp phát hàng tỉ khung × số xương → hết RAM hoặc chương trình dừng hẳn (abort), không trả Err. Điều này trái với lời khai "file hỏng không panic". Nên đặt trần, ví dụ ≤ 100 000 khung.
3. **Nhẹ — accessor thưa (sparse) không được kiểm.** `src/doc/mod.rs:73-86` bỏ qua accessor không có view, và không kiểm `sparse.indices/values` có nằm trong bufferView không. Chưa chứng minh được là gây panic; nên thử bằng một file thưa hỏng.
4. **Nhẹ — gộp nút gạt nhầm.** `src/doc/luoi.rs:62-70`: nút gạt không có tên ở các mesh khác nhau đều được đặt tên `hinh_k`, nên bị gộp vào cùng một thanh trượt.
5. **Nhẹ — bảng rộng gần tối đa.** Theo ảnh chụp, bảng rộng khoảng 518 điểm (≈40 % cửa sổ), không phải mặc định 300 điểm. Lý do: thanh trượt "thời gian" đặt `slider_width = available − 110` (`bang/muc_chung.rs:65`) nên tự đẩy bảng ra tới cận 520. Bảng không che nhân vật nhưng tốn chỗ.
6. **Nhẹ, ghi để biết.** Khi chạy với `XUONG_XEM_THOAT_SAU`, thời gian được đếm từ `Vong::moi`, còn hoạt ảnh chỉ bắt đầu chạy từ khung đầu tiên. Vì vậy ảnh chụp ở giây 3,01 hiện `0,31 s`, tức hoạt ảnh trễ khoảng 0,57 s so với đồng hồ. Không phải lỗi.

Đã kiểm, không có vấn đề:
- Cửa sổ cỡ 0: `vong.rs:84-89` bỏ qua khung đó; `vung_px` kẹp ≥ 1.
- dt lớn (1e4 s, 3,7e7 s) và dt = 0: không sao vì có `rem_euclid`.
- Hoạt ảnh 1 khung: đúng.
- 0 xương, 0 tam giác, lưới rỗng: không panic; pháp tuyến = Y.
- Chỉ số trong `bang`: được `khop()` ép đúng cỡ.

## Cỡ file và hàm

- `src/` của `xuong-xem` và `xuong-cli/src/cua_so.rs`: không file nào vượt 200 dòng (lớn nhất là `ung_dung.rs` 196 dòng); không hàm nào vượt 100 dòng (lớn nhất là `doc_xuong` khoảng 65 dòng).
- Test: `tests/da.rs` 279, `tests/bang.rs` 247, `tests/doc.rs` 224 (trên 200, dưới trần 300). **File test của người kiểm `tests/kiem_doc_lap.rs` dài 367 dòng, vượt trần 300**; nên tách đôi nếu giữ lại.

## Chạy thật (một lần)

`XUONG_XEM_THOAT_SAU=3 XUONG_XEM_CHUP=…\kiem.bmp target/release/xuong-xem.exe luong/ra/nguoi_khung/nguoi_khung.glb`
→ RTX 4060 Ti (Vulkan), 183 khung / 3,01 s = 60,7 khung/giây (vsync), thoát mã 0.

Ảnh `…\kiem_xem\kiem.png` (2560×1600):
- Nhân vật nữ đứng thẳng, nhìn từ trước, nằm trọn bên phải bảng, có sàn lưới.
- Chữ Việt đủ dấu ("Thông tin", "Đỉnh", "Nút gạt", "Chuyển động", "Xương", "lọc theo tên", "gập hết").
- Số trên bảng: Đỉnh 36030, Tam giác 71980, Xương 110, Nút gạt 24, Hoạt ảnh 1, "Nhiều nhất 8 xương mỗi đỉnh", "Gắn da 0.89 ms", `di_bo` 0,31 s, tốc độ 1.00×.

## Lưu ý

Lúc kiểm không có tiến trình `xuong-xem` nào đang chạy. Lệnh `cargo test --release` (bước 6) đã **build lại `target/release/xuong-xem.exe`** (13:30 → 14:03, cỡ 9 490 944 → 9 488 896 byte). Cỡ file khác đi nghĩa là mã nguồn đã đổi sau bản build 13:30 (do agent khác).
