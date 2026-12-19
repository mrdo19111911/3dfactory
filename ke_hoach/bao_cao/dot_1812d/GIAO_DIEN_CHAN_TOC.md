# Hợp đồng thanh "Chân tóc" (2026-12-18, cho bản 1812e)

Người dùng (xem bản 1812d): "tóc nó đang quá thấp, bạn không có cái điều chỉnh chân tóc à?"

## C-1 Dữ liệu
Dự án thêm MỘT số: `toc_nang_mm: f32`, mặc định 0. Tệp dự án cũ (không có trường này) mở được và cho 0.
Khoảng cho phép `TOC_NANG_KHOANG = -20.0..=40.0` (mm), bước 1 mm. Dương = tóc lên cao (chân tóc trán lùi lên), âm = xuống thấp.

## C-2 Lệnh
`Lenh::DatNangToc { cu: f32, moi: f32 }`, hoàn tác / làm lại được. Một lần kéo thanh = MỘT bước hoàn tác (theo lối `TheoDoiKeo` của thanh "Đậm nhạt").

## C-3 Bảng Tóc
Thanh tên "Chân tóc" (tên truy cập AccessKit đúng chữ này, để kịch bản `keo Chân tóc 20` chạy được), hiện số dạng "+12 mm".
Đặt trong bảng Tóc, dưới lưới kiểu tóc. Mờ khi dự án không có tóc. Có lối về 0 như các thanh khác dựng bằng `hang_thanh`.

## C-4 Nghĩa hình học (SỬA 18/12 sau số đo `do_chan_toc.txt`: KHÔNG tịnh tiến cứng cả mái)
Số đo: kiểu `white` có mép chân tóc trán thấp hơn đường chân tóc giải phẫu 23 mm, `ponytail` 39 mm, nhưng đỉnh tóc đã cao hơn đỉnh sọ
15–18 mm. Nâng cứng cả mái sẽ làm đỉnh tóc cao vọt. Vì vậy thanh "Chân tóc" chỉ kéo PHẦN TRƯỚC lên, đỉnh đầu và sau gáy đứng yên.

Dựng tóc Y NHƯ CŨ (căn lưới, chân, độ sâu, cụm sợi… tính ở vị trí gốc), sau đó dịch từng đỉnh tóc ở tư thế nghỉ theo trục "lên" û của xương đầu:
`d(p) = m · w_pv(φ) · w_cao(y) · û`, với `m = toc_nang_mm` (đổi ra đơn vị của lưới), và trong hệ đầu ở tư thế nghỉ:
- `φ` = phương vị của đỉnh quanh trục lên, 0° = chính diện, 180° = sau gáy (đúng quy ước của `sinh_dau`);
- `y_dinh` = độ cao đỉnh đầu; `y_ct(φ)` = đường chân tóc giải phẫu của đầu (bảng `CHAN_TOC` của `sinh_dau`, mở một hàm `pub` nhỏ để dùng chung, không chép bảng);
- `w_pv(φ)` = 1 khi |φ| ≤ 60°, giảm mượt (smoothstep) về 0 tại |φ| = 120°;
- `L = y_dinh − y_ct(φ)`; `w_cao(y) = clamp((y_dinh − y) / (L + max(m, 0)), 0, 1)`.
Hệ quả phải đúng (và là test): điểm phía trước nằm thấp hơn đường chân tóc đúng `m` sẽ lên đúng đường chân tóc; mọi điểm thấp hơn nữa
(mái, lọn rủ phía trước) lên đúng `m`; đỉnh đầu và phía sau (|φ| ≥ 120°) không nhúc nhích; ánh xạ theo độ cao đơn điệu (không gập lưới) với mọi `m` trong khoảng.
Mô phỏng lò xo, bộ đẩy khỏi thân, hình đang xem, tệp xuất GLB / VRM đều thấy cùng một vị trí đã dịch.
`toc_nang_mm == 0` ⇒ bỏ qua hẳn bước này: kết quả trùng từng bit với hiện tại (các bài từng bit không đổi mốc).
Hàm dịch đặt ở `xuong-toc` dưới dạng hàm thuần `nang_chan_toc(dinh, dau, m)` (một tệp nhỏ riêng, có test đơn vị) để sau này bước "tự khớp chân tóc" dùng lại.

## C-5 Tính lại
Đổi giá trị chỉ làm tầng Tóc tính lại. Trong lúc tính giữ tóc cũ trên hình (không được trọc khung nào).

## C-6 Test bắt buộc
(a) 0 ⇒ trùng bit với bản không có trường; (b) +20 ⇒ đỉnh phía trước dưới đường chân tóc dịch đúng 20 mm, đỉnh ở đỉnh đầu và sau gáy dịch 0, ánh xạ đơn điệu ở cả −20 và +40, tập chân tóc không đổi;
(c) hoàn tác / làm lại; (d) lưu rồi mở lại giữ giá trị, tệp cũ mở ra 0; (e) tệp xuất có tóc đã nâng; (f) kéo thanh tới hai biên cho đúng −20 và +40.
