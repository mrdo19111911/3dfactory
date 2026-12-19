# Kéo thanh vượt mức thường

Người dùng 16/12: "có cái mở rộng mức được không? ví dụ bị hạn chế trong khoảng 0-100, là không ổn".
Làm CÙNG đợt với nút Hoàn tác (chạm `xuong-bang` và `xuong-app`), sau khi App nặng và Bố cục lượt 2 xong.

## Số đo (`antonia_e.npz`, 709 thanh, mỗi thanh một mình, đếm tam giác bị lật so với dáng gốc)
- Khoảng hiện nay: ±2 (327 thanh), ±1 (264), ±3 (94), còn lại ±1,5 / ±3,5 / ±5. Mọi thanh tuyến tính, mặc định 0.
| Kéo tới | Thanh có tam giác lật | Lật > 20 | Lật > 200 |
|---|---|---|---|
| mức thường | 117 | 39 | 10 |
| 1,5 lần | 182 | 93 | 15 |
| 2 lần | 268 | 145 | 25 |
| 3 lần | 404 | 253 | 62 |
- Thanh chính ở 2 lần: Rộng vai, Eo hẹp, Hông rộng, dài đùi/cẳng/tay = 0 lật; Mũm mĩm 2, Gầy 18, Săn chắc 41, Ngực to 146. → Chốt mức tối đa **2 lần**.

## Cách làm (không thêm nút, không thêm chế độ)
1. `xuong-bang/src/thanh_keo.rs`: kéo chuột quá đầu thanh thì giá trị tăng tiếp, tối đa `muc_vuot` lần mức thường. Núm đứng ở đầu thanh, số đổi màu hổ phách. Độ mịn khi kéo trong mức thường giữ như cũ. Khoảng AccessKit giữ như cũ.
2. Một nguồn duy nhất: hàm `xuong_bang::ten_viet::muc_vuot(ten) -> f32` trả 2,0, hoặc 1,0 nếu tên nằm trong dòng `giu_muc`. KHÔNG thêm trường vào `ThanhXem`. Chỉ bảng tạo THÂN gọi hàm này; nút ARKit, xoay xương, tốc độ luôn 1,0. Thanh gộp lấy nhỏ nhất của các thành phần. `xuong-app` cũng gọi đúng hàm này để kẹp.
3. Số của thanh thân hiện theo phần trăm mức thường: 0 = dáng gốc, 100 = mức thường, tới 200; chiều ngược −100, −200. Chỉ đổi cách hiện, giá trị lưu không đổi.
4. Rê chuột lên tên thanh: thêm dòng "Kéo quá đầu thanh để vượt mức 100".
5. `xuong-app/src/ghep/mod.rs`: gọi `dat_kep(false)` cho máy thân (hàm có sẵn, đã đối chiếu Python). `ghep/than.rs::ap_thanh` kẹp vào `muc_vuot(ten)` × khoảng (tệp dự án có số quá lớn không làm hỏng người).
6. GIỮ mức cũ (`muc_vuot` = 1), khai bằng dòng `giu_muc` trong `ten_viet.tsv`: mọi thanh tuổi (`Old`, `Old body only`, `Old head only`, `Young`, `Young body only`, `Young head only`, `Face old`, `Face young`) và `Head big`. Lý do: chỉ dáng người lớn.

## Tiêu chí xong
- Giá trị trong mức thường: lưới trùng từng bit với trước khi sửa (nhiều bộ giá trị ngẫu nhiên).
- Kéo quá đầu: giá trị lên đúng 2 lần rồi dừng, cả hai chiều; thả chuột = một bước hoàn tác.
- 9 thanh `giu_muc`: không vượt được, kể cả qua tệp dự án.
- 10 thanh chính ở 2 lần: lưới và xương hữu hạn, dựng được nhân vật, mặc được 3 bộ áo không báo lỗi (áo xấu đi thì ghi số, không chỉnh ngưỡng).
- Lưu, mở lại, xuất GLB giữ đúng dáng vượt mức.
- Không sửa `kich_ban_buoc.rs` (bị hệ thống chặn): cần ảnh thì mở tệp dự án có sẵn giá trị vượt mức.

## Nút Hoàn tác (cùng đợt)
- `LenhXem` thêm `HoanTac`; nút "Hoàn tác" trên thanh trên cùng, ngay sau "Lưu". Mờ khi không còn bước nào để hoàn tác.
- `xuong-app` xử lý bằng `hoan_tac()` có sẵn (`ung_dung_lenh.rs:79`), đúng đường Ctrl+Z đang đi. Không thêm "Làm lại" nếu app chưa có.
- Test: bấm nút = Ctrl+Z; hết bước thì nút mờ và bấm không làm gì.

## Hai chỗ nhỏ còn lại của bố cục lượt 2
- Ô tìm và ô lọc có viền mảnh để không lẫn vào nền cột.
- Dấu gập/mở ở cây xương to và rõ như dấu ở các mục khác.
