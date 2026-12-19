# Kịch bản demo app mới (2026-12-14)

Chỉ dùng nhân vật người lớn nguồn Antonia. Viết bằng cách ĐỌC code và biên bản; chưa mở app, chưa chạy lệnh nào.

## 0. Điều kiện trước khi demo
- `target\release\xuong-app.exe` hiện có là bản dựng 2026-12-12 07:37 (trước refactor). Sau refactor phải dựng lại; điều phối quyết định lúc nào (xem N1).
- Dựng lại đúng 2 crate, tuần tự: `cargo build --release -p xuong-cli --offline` rồi `cargo build --release -p xuong-app --offline` (N2).
- Không đụng `target\release\xuong-xem.exe` của người dùng (N2).
- Dữ liệu thật: tệp nguồn Antonia là `newcharmorph\du_lieu\antonia_e.npz` (ngoài thư mục `xuong`; nguồn mặc định theo kế hoạch, N8). Tệp có tồn tại trên máy, nhưng chưa xác minh tệp mở được trong app mới.
- Rủi ro đã biết: cửa sổ (nhất là chế độ ẩn) thỉnh thoảng treo ở lần chạy đầu, khoảng 1/6. Nếu treo, đóng và mở lại; có thể thêm biến `XUONG_XEM_KHONG_VSYNC=1` (N3). Chưa rõ nguyên nhân.
- Có cả ngoại lệ: xuất VRM in cảnh báo vì tên tác giả/giấy phép còn là chỗ giữ chỗ (N1).

## 1. Lệnh mở app
Mở bằng PowerShell, trong thư mục `D:\single-person-v4\xuong`:

Cách A, dữ liệu thật (Antonia):
```powershell
target\release\xuong-app.exe --nguon D:\single-person-v4\newcharmorph\du_lieu\antonia_e.npz
```
Cách B, người giả (không cần dữ liệu; dùng khi cách A lỗi):
```powershell
target\release\xuong-app.exe --gia
```
Tuỳ chọn khác: `--mo <tệp.xuong.json>` mở lại dự án đã lưu; `--thu-vien <thư mục>` thư viện mẫu (N4).
- Nếu `--nguon` lỗi nạp, app KHÔNG sập mà quay về nguồn giả và ghi lỗi vào bảng "Báo lỗi" (N5). Hãy nhìn bảng này trước.
- Không đưa tệp `.glb`/`.vrm` vào đối số: app thoát mã 2 ("chưa mở được .glb") (N4).
- Gõ `--help` chỉ in cách dùng; không cần thiết khi demo.

## 2. Các bước xem (bấm gì, sẽ thấy gì)
Cột trái có ba thẻ: Tạo, Chuyển động, Xương. Dưới có bảng Góc nhìn, Cài đặt & xuất, Thông tin, Báo lỗi (N1).

1. Nhân vật. Mở app (cách A). Thấy một người nữ trưởng thành đứng nghỉ; bảng Thông tin hiện số xương, số đỉnh. Kéo chuột trái để xoay, lăn để phóng, nút Trước/Bên/Sau/Vừa khung để đổi góc.
   Kỳ vọng: nguồn Antonia 36 030 đỉnh, 54 xương (N8). Chưa xác minh app mới hiện đúng con số này.
2. Thân. Thẻ Tạo → Tạo thân: kéo thanh (chiều cao, cân nặng...); hình đổi theo; có nút "Về mặc định". Ctrl+Z hoàn tác.
3. Da. Bảng Cài đặt & xuất → Cách gắn da: bấm LBS, DQS, CoR; hình đổi ngay khi người đang cử động (N1).
4. Mặt/biểu cảm. Thẻ Tạo → Tạo mặt: 52 núm ARKit, có ô lọc. Kéo núm thì mặt đổi hình nếu nhân vật có nút gạt cùng tên; nếu không có thì núm không đổi gì (không báo lỗi) (N6). Nút "Cận mặt" chỉ có ở `xuong-xem` bản dựng mới, chưa chắc có trong app (N3).
   Đừng hứa: "nhìn theo" và "chớp mắt" CHƯA nối (N6).
5. Tóc. Thẻ Tạo → Chọn tóc. Đổi kiểu tóc thì lưới tóc đổi. Nhưng đây là kho tóc GIẢ; tóc sợi chỉ là khối đều, chưa có lọn (N7, N9).
6. Quần áo. Thẻ Tạo → Chọn đồ. Ba bộ được phép: `vay_xanh_mu` (váy), `do_chien`, `bo_cong_so` (N10). Bật/tắt "Mô phỏng vải" ở Cài đặt & xuất.
   Lưu ý: app dùng kho vải giả; ba bộ thật mới chỉ chạy trong test của miền vải (N7, N10).
7. Đi bộ. Thẻ Chuyển động: chọn động tác (có `di_bo`; "Không clip" = đứng nghỉ), bấm Phát/Dừng, hoặc phím Space. Có ô Tốc độ và dòng thời gian ở dải dưới (N1).
   Chưa xác minh tên hiển thị động tác trong danh sách; đọc tên trong thẻ.
8. Xuất. Bảng Cài đặt & xuất: nút "Xuất GLB…" và "Xuất VRM…". App tự chọn nơi ghi (thư mục `.xuong\xuat` ở thư mục người dùng, hoặc cạnh dự án); xong thì bảng Thông tin hiện "đã xuất ..." kèm đường dẫn (N1).
   Tệp xuất có chuyển động của động tác đang chọn. Tóc/áo CHƯA vào tệp xuất (N7).
   Lệnh thay thế, không mở cửa sổ (đã chạy trên exe release, mã 0; N2):
```powershell
New-Item -ItemType Directory -Force ra_glb
target\release\xuong.exe xuat --dang glb --clip di_bo --k 8 D:\single-person-v4\newcharmorph\du_lieu\antonia_e.npz ra_glb\antonia.glb
target\release\xuong.exe xuat --dang vrm D:\single-person-v4\newcharmorph\du_lieu\antonia_e.npz ra_glb\antonia.vrm
```
   Lệnh không ghi đè: tệp có sẵn thì báo lỗi mã 2 (N1). Chưa xác minh lệnh với `antonia_e.npz` thật; biên bản chỉ kiểm với người giả (chữ `gia` thay cho tệp).
9. Lưu. Ctrl+S lưu dự án (`.xuong.json`); tự lưu mỗi 60 giây (N1, N4).

## 3. Bảng trạng thái
| Phần | Đang chạy thật | Chỉ giả / test | Chưa có |
|---|---|---|---|
| Cửa sổ, xoay/phóng, góc nhìn, hoàn tác, lưu/mở dự án | có (N2, N11) | | |
| Thân, da (LBS/DQS/CoR) | có trên tầng thật | số đo người thật chờ `antonia` thật (GD-2.3, GD-7.3) (N11) | khuỷu 120°, xương phụ nướng (N11) |
| Nguồn Antonia trong app | có đường `--nguon` (N4) | biên bản GD-7.1, 9.x đều ghi dữ liệu GIẢ (N11, N12) | chưa xác minh mở ≤ 3 s trên tệp thật |
| Mặt, 52 núm | danh mục núm thật (N6) | rig mặt thật chưa nối | nhìn theo, chớp, ảnh cười (N6, N11) |
| Tóc | | kho tóc GIẢ; tóc sợi = khối đều (N7, N9) | lọn tóc; tóc theo tư thế (N7) |
| Quần áo | | kho vải GIẢ trong app; 3 bộ thật chỉ chạy trong test (N7, N10) | áo theo tư thế; VAI-3.5/3.6 TRƯỢT (N10); áo xuyên 28,8 mm khi gập khuỷu (N11) |
| Đi bộ | có clip `di_bo` trong xuất (N1) | | |
| Xuất GLB/VRM bằng lệnh | có (exe release 12-12, người giả) (N2, N12) | | chưa chạy với Antonia thật |
| Nút Xuất trong app | có (N1) | | chưa có nút riêng cho bản web (N1) |
| Mở GLB trực tiếp trong app | | | CHƯA; dùng `xuong-xem` cũ (N4, N11) |
| `gpu` (gắn da GPU) | | | chưa bật trong `xuong-app` (N11) |
| Đo hiệu năng XEM-8.1 | đạt khi máy rảnh | trượt sát ngưỡng khi máy bận (N3) | |
| Xuất tóc/áo vào tệp | | | CHƯA (miền Xuất) (N11) |

## 4. Rủi ro khi demo
- Cửa sổ có thể treo lần đầu (~1/6); mở lại (N3).
- Nếu quên dựng lại exe sau refactor thì demo bản cũ 12-12; cần điều phối chốt.
- Khi bấm Xuất VRM sẽ có cảnh báo tác giả/giấy phép: đúng như thiết kế (N1).
- Cách gắn da/hình có thể chậm trên máy đang bận nhiều tiến trình cargo (N3).
- Ảnh chuẩn đã được người dùng duyệt ("Duyệt cả 13", 12-12) trên tầng giả (N3).

## 5. Việc chưa xác minh được
- Chưa xác minh app mới (sau refactor) chạy đúng; mọi thứ ở trên dựa vào mã và biên bản đến 12-14.
- Chưa xác minh `--nguon antonia_e.npz` mở được và nhìn thấy gì.
- Chưa xác minh tên nút/động tác chính xác trong giao diện.
- Tên 3 bộ: kế hoạch ghi hai bản (cũ gloria, tifa sườn xám, capheny kimono; cố định hiện tại `vay_xanh_mu`, `do_chien`, `bo_cong_so`). Chọn bản cố định vì cổng test chạy bản này; nên điều phối chốt.

## Nguồn
- N1: `D:\single-person-v4\xuong\HUONG_DAN.md` dòng 9-11, 16-46, 87-90, 91, 101, 116.
- N2: `ke_hoach\bao_cao\xem_gd.md` dòng 7-21 (mục "EXE GD BẢN CUỐI"; build 2 crate, exe 07:37, xác nhận mã thoát).
- N3: `ke_hoach\bao_cao\xem_gd.md` dòng 23-39 (XEM-7.3, cận mặt chỉ có bản debug), 42-56 (XEM-8.1), 58-76 (ảnh duyệt), 106 (treo ~1/6).
- N4: `crates\xuong-app\src\ung_dung_chay.rs` dòng 8-54 (`DoiSo`, `CACH_DUNG`, đối số .glb → lỗi), 82-98 (tầng giả/thật, tự lưu).
- N5: `crates\xuong-app\src\ung_dung_ghep.rs` dòng 24-34 (`moi_tu_nguon`, lỗi nạp → nguồn giả).
- N6: `crates\xuong-app\src\ghep\mat.rs` dòng 1-6 (52 núm ARKit thật; "CHƯA nối": rig mặt, nhìn theo, chớp).
- N7: `crates\xuong-app\src\ghep\toc_vai.rs` dòng 1-8 (tầng GIẢ cho tóc/vải; chưa theo tư thế).
- N8: `ke_hoach\01_loi_nguon.md` dòng 7, 177-178 (nguồn mặc định `antonia_e.npz`; `antonia_d` 36 030 đỉnh, 54 xương).
- N9: `kiem\bien_ban\GD-8.1.toml` dòng 8 (ghi chú: tóc sợi là khối đều, chưa có lọn).
- N10: `ke_hoach\05_toc_vai.md` dòng 216-217 (3 bộ; người dùng "Đồng ý 3 bộ"; test thật `vay_xanh_mu`, `do_chien`, `bo_cong_so`); `ke_hoach\bao_cao\toc_vai.md` dòng 14 (VAI-3.5/3.6 trượt).
- N11: `kiem\anh_moi\kiem_dot10\RA_SOAT.md` mục B1 (bảng chờ) và (d) lỗ hổng 8, 9.
- N12: `kiem\bien_ban\GD-7.1.toml`, `GD-8.1.toml`, `GD-9.1.toml`, `GD-9.2.toml` (đầu tệp; dữ liệu GIẢ).
